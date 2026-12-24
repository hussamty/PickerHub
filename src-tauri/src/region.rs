//! "Capture text region": a still picture of the screen on every display, a rectangle drawn on it,
//! and only that rectangle's pixels handed on to Font Finder. The stills live in memory while the
//! windows that show them are open, and nowhere else.
//!
//! X11 and Windows read the desktop directly. On Wayland a screen-sharing session the person already
//! opened for the live lens is used as it is, and otherwise the desktop portal is asked for one
//! picture; no session is ever started or stopped here. macOS shows its own region picker.
use crate::images::Picture;
use crate::state::AppError;
use pickerhub_capture::{Backend, CaptureError};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// The labels of the full-screen windows, one for each display. They are named one by one in the
/// capabilities and in the window-state plugin's list of windows not to remember.
pub const LABELS: [&str; 8] = [
    "region-0", "region-1", "region-2", "region-3", "region-4", "region-5", "region-6", "region-7",
];

pub struct Still {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
/// A rectangle on one display, as fractions of its width and height.
type Marked = Option<(usize, [f64; 4])>;

#[derive(Default)]
pub struct Regions {
    stills: Mutex<Vec<Still>>,
    waiting: Mutex<Option<tokio::sync::oneshot::Sender<Marked>>>,
    busy: std::sync::atomic::AtomicBool,
}
impl Regions {
    /// A region is being chosen: the eyedropper waits its turn.
    pub fn active(&self) -> bool {
        self.busy.load(std::sync::atomic::Ordering::Acquire)
    }
}
/// Marks the capture as over however it ends.
struct Turn<'a>(&'a Regions);
impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.stills.lock().unwrap().clear();
        *self.0.waiting.lock().unwrap() = None;
        self.0
            .busy
            .store(false, std::sync::atomic::Ordering::Release);
    }
}

fn failed(e: impl std::fmt::Display) -> CaptureError {
    CaptureError::new("region", "تعذّر التقاط الشاشة.").with(e)
}

#[cfg(any(test, not(target_os = "macos")))]
/// The pixels under a rectangle of fractions, at least one of them, and never outside.
fn cut(still: &Still, [x, y, w, h]: [f64; 4]) -> Option<image::RgbaImage> {
    let edge = |from: f64, by: f64, side: u32| {
        let at = |v: f64| (v.clamp(0., 1.) * f64::from(side)).round() as u32;
        let (a, b) = (at(from), at(from + by));
        let a = a.min(side.saturating_sub(1));
        (a, b.clamp(a + 1, side))
    };
    if ![x, y, w, h].iter().all(|v| v.is_finite()) || still.width == 0 || still.height == 0 {
        return None;
    }
    let (left, right) = edge(x, w, still.width);
    let (top, bottom) = edge(y, h, still.height);
    let mut out = Vec::with_capacity(((right - left) * (bottom - top) * 4) as usize);
    for row in top..bottom {
        let at = |x: u32| (row as usize * still.width as usize + x as usize) * 4;
        out.extend_from_slice(still.rgba.get(at(left)..at(right))?);
    }
    image::RgbaImage::from_raw(right - left, bottom - top, out)
}

/// Takes a region of the screen. `None` when the person gives up.
pub async fn take(app: &AppHandle) -> Result<Option<Picture>, AppError> {
    let regions = app.state::<Regions>();
    let picking = ["lens", "overlay-0"]
        .iter()
        .any(|l| app.get_webview_window(l).is_some());
    if picking || regions.busy.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return Err(AppError::new("region_busy", "هناك التقاط جارٍ الآن."));
    }
    let _turn = Turn(&regions);
    // The workbench leaves the screen, so that the text behind it can be chosen.
    let was = app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    if was {
        crate::system::conceal(app);
        tokio::time::sleep(std::time::Duration::from_millis(220)).await;
    }
    let started = crate::support::start();
    let outcome = choose(app).await;
    for label in LABELS {
        if let Some(w) = app.get_webview_window(label) {
            let _ = w.close();
        }
    }
    if was {
        crate::system::show(app);
    }
    match &outcome {
        Err(e) => crate::support::failed("capture-region", e.code),
        Ok(Some(_)) => crate::support::measured("capture-region", started),
        Ok(None) => {}
    }
    outcome.map_err(crate::capture::refused)
}

#[cfg(target_os = "macos")]
async fn choose(_app: &AppHandle) -> Result<Option<Picture>, CaptureError> {
    debug_assert_eq!(pickerhub_capture::backend(), Backend::MacOs);
    tauri::async_runtime::spawn_blocking(pickerhub_capture::region::macos)
        .await
        .map_err(failed)?
        .map(|p| p.map(Picture::Encoded))
}

/// Where a display is, in the desktop's own pixels, and its number in the system's order.
#[cfg(not(target_os = "macos"))]
struct Display {
    #[cfg(target_os = "linux")]
    index: usize,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}
#[cfg(not(target_os = "macos"))]
async fn displays(app: &AppHandle) -> Result<Vec<Display>, CaptureError> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(handle.available_monitors());
    })
    .map_err(failed)?;
    let list = rx.await.map_err(failed)?.map_err(failed)?;
    let displays: Vec<Display> = list
        .iter()
        .zip(0..)
        .map(|(m, _index)| Display {
            #[cfg(target_os = "linux")]
            index: _index,
            x: m.position().x,
            y: m.position().y,
            width: m.size().width,
            height: m.size().height,
        })
        .take(LABELS.len())
        .collect();
    if displays.is_empty() {
        return Err(failed("no display"));
    }
    Ok(displays)
}

#[cfg(not(target_os = "macos"))]
async fn choose(app: &AppHandle) -> Result<Option<Picture>, CaptureError> {
    let displays = displays(app).await?;
    let stills: Vec<(Still, Display)> = match pickerhub_capture::backend() {
        #[cfg(target_os = "linux")]
        Backend::Portal => match portal(app, displays).await? {
            Desktop::Displays(found) => found,
            Desktop::Chosen(picture) => return Ok(Some(picture)),
            Desktop::Cancelled => return Ok(None),
        },
        #[cfg(any(target_os = "linux", windows))]
        Backend::X11 | Backend::Windows => {
            #[cfg(windows)]
            use pickerhub_capture::region::windows as grab;
            #[cfg(target_os = "linux")]
            use pickerhub_capture::region::x11 as grab;
            tauri::async_runtime::spawn_blocking(move || {
                displays
                    .into_iter()
                    .map(|d| {
                        let s = grab(d.x, d.y, d.width, d.height)?;
                        let still = Still {
                            width: s.width,
                            height: s.height,
                            rgba: s.rgba,
                        };
                        Ok((still, d))
                    })
                    .collect::<Result<Vec<_>, CaptureError>>()
            })
            .await
            .map_err(failed)??
        }
        _ => {
            let _ = displays;
            return Err(CaptureError::new(
                "unsupported",
                "التقاط الشاشة غير متاح على هذا النظام.",
            ));
        }
    };
    if stills.is_empty() {
        return Err(failed("no picture"));
    }
    mark(app, stills).await
}

#[cfg(target_os = "linux")]
enum Desktop {
    Displays(Vec<(Still, Display)>),
    Chosen(Picture),
    Cancelled,
}
/// Wayland: the shared streams when sharing is on, else one picture from the desktop portal, divided
/// between the displays by their place in the compositor's logical space.
#[cfg(target_os = "linux")]
async fn portal(app: &AppHandle, displays: Vec<Display>) -> Result<Desktop, CaptureError> {
    let logical = crate::lens::gdk_monitors(app).await;
    if let Some(frames) = crate::lens::frozen_streams(app).await? {
        let found = frames
            .into_iter()
            .enumerate()
            .filter_map(|(n, f)| {
                let near = |m: &(i32, i32, i32, i32)| {
                    (m.0 - f.position.0).abs() <= 2 && (m.1 - f.position.1).abs() <= 2
                };
                let index = logical.iter().position(near).unwrap_or(n);
                let display = displays.iter().find(|d| d.index == index)?;
                let still = Still {
                    width: f.width,
                    height: f.height,
                    rgba: f.rgba,
                };
                Some((still, Display { index, ..*display }))
            })
            .take(LABELS.len())
            .collect::<Vec<_>>();
        if !found.is_empty() {
            return Ok(Desktop::Displays(found));
        }
    }
    let Some(shot) = pickerhub_capture::region::portal().await? else {
        return Ok(Desktop::Cancelled);
    };
    if shot.chosen {
        return Ok(Desktop::Chosen(Picture::Encoded(shot.encoded)));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let desktop = crate::images::decode(&shot.encoded).map_err(|e| failed(e.code))?;
        let whole = Still {
            width: desktop.width(),
            height: desktop.height(),
            rgba: desktop.into_raw(),
        };
        let found = divide(&logical)
            .into_iter()
            .zip(displays)
            .filter_map(|(part, display)| {
                let part = cut(&whole, part)?;
                let still = Still {
                    width: part.width(),
                    height: part.height(),
                    rgba: part.into_raw(),
                };
                Some((still, display))
            })
            .collect();
        Ok(Desktop::Displays(found))
    })
    .await
    .map_err(failed)?
}
/// Each display's share of a picture of them all, as fractions of it.
#[cfg(target_os = "linux")]
fn divide(displays: &[(i32, i32, i32, i32)]) -> Vec<[f64; 4]> {
    let left = displays.iter().map(|d| d.0).min().unwrap_or(0);
    let top = displays.iter().map(|d| d.1).min().unwrap_or(0);
    let right = displays.iter().map(|d| d.0 + d.2).max().unwrap_or(1);
    let bottom = displays.iter().map(|d| d.1 + d.3).max().unwrap_or(1);
    let (w, h) = (
        f64::from((right - left).max(1)),
        f64::from((bottom - top).max(1)),
    );
    displays
        .iter()
        .map(|d| {
            [
                f64::from(d.0 - left) / w,
                f64::from(d.1 - top) / h,
                f64::from(d.2) / w,
                f64::from(d.3) / h,
            ]
        })
        .collect()
}

/// Shows every still over its own display and waits for a rectangle or Escape.
#[cfg(not(target_os = "macos"))]
async fn mark(
    app: &AppHandle,
    stills: Vec<(Still, Display)>,
) -> Result<Option<Picture>, CaptureError> {
    use tauri::{PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};
    let regions = app.state::<Regions>();
    let (tx, rx) = tokio::sync::oneshot::channel();
    let (stills, displays): (Vec<Still>, Vec<Display>) = stills.into_iter().unzip();
    *regions.stills.lock().unwrap() = stills;
    *regions.waiting.lock().unwrap() = Some(tx);
    // The display under the pointer gets the keyboard, where the system says which it is.
    let pointer = app.cursor_position().ok();
    let under = displays.iter().position(|d| {
        pointer.is_some_and(|p| {
            let within = |v: f64, from: i32, side: u32| {
                v >= f64::from(from) && v < f64::from(from) + f64::from(side)
            };
            within(p.x, d.x, d.width) && within(p.y, d.y, d.height)
        })
    });
    // The page speaks the interface's language; it is told which in its address.
    let english = app.state::<crate::state::AppState>().workspace().language == "en";
    let page = format!("lens.html#region-{}", if english { "en" } else { "ar" });
    for (n, d) in displays.iter().enumerate() {
        let window =
            WebviewWindowBuilder::new(app, LABELS[n], WebviewUrl::App(page.as_str().into()))
                .title("PickerHub")
                .decorations(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .resizable(false)
                .shadow(false)
                .focused(n == under.unwrap_or(0))
                .visible(false)
                .build()
                .map_err(failed)?;
        // The place first, so that the size is worked out at that display's own scale.
        let _ = window.set_position(PhysicalPosition::new(d.x, d.y));
        let _ = window.set_size(PhysicalSize::new(d.width, d.height));
        let _ = window.show();
        #[cfg(target_os = "linux")]
        {
            let (target, index) = (window.clone(), d.index as i32);
            let _ = app.run_on_main_thread(move || {
                use gtk::prelude::GtkWindowExt;
                if let Ok(gw) = target.gtk_window() {
                    match GtkWindowExt::screen(&gw) {
                        Some(screen) => gw.fullscreen_on_monitor(&screen, index),
                        None => gw.fullscreen(),
                    }
                }
            });
        }
        #[cfg(windows)]
        let _ = window.set_fullscreen(true);
        if n == under.unwrap_or(0) {
            let _ = window.set_focus();
        }
        // A window closed by the system counts as giving up, never as a wait without an end.
        let handle = app.clone();
        window.on_window_event(move |e| {
            if matches!(e, tauri::WindowEvent::Destroyed) {
                finish(&handle, None);
            }
        });
    }
    let Some((display, rect)) = rx.await.unwrap_or(None) else {
        return Ok(None);
    };
    let stills = regions.stills.lock().unwrap();
    let region = stills.get(display).and_then(|s| cut(s, rect));
    Ok(region.map(Picture::Pixels))
}

fn finish(app: &AppHandle, marked: Marked) {
    if let Some(tx) = app.state::<Regions>().waiting.lock().unwrap().take() {
        let _ = tx.send(marked);
    }
}
fn number(window: &tauri::WebviewWindow) -> Option<usize> {
    LABELS.iter().position(|l| *l == window.label())
}

/// The still a full-screen window shows: its width, its height and its pixels.
#[tauri::command]
pub fn region_still(app: AppHandle, window: tauri::WebviewWindow) -> tauri::ipc::Response {
    let regions = app.state::<Regions>();
    let stills = regions.stills.lock().unwrap();
    let mut data = Vec::new();
    if let Some(s) = number(&window).and_then(|n| stills.get(n)) {
        data.reserve_exact(8 + s.rgba.len());
        data.extend(s.width.to_le_bytes());
        data.extend(s.height.to_le_bytes());
        data.extend_from_slice(&s.rgba);
    }
    tauri::ipc::Response::new(data)
}
/// The rectangle drawn on this window's display, as fractions of it, or nothing to give up.
#[tauri::command]
pub fn region_done(app: AppHandle, window: tauri::WebviewWindow, rect: Option<[f64; 4]>) {
    if let Some(display) = number(&window) {
        finish(&app, rect.map(|r| (display, r)));
    }
}

/// Tab gives the keyboard to the next display's window, where the system lets a window take it.
#[tauri::command]
pub fn region_next(app: AppHandle, window: tauri::WebviewWindow, back: bool) {
    let open: Vec<_> = LABELS
        .iter()
        .filter_map(|l| app.get_webview_window(l))
        .collect();
    let here = open.iter().position(|w| w.label() == window.label());
    if let Some(here) = here {
        let step = if back { open.len() - 1 } else { 1 };
        let _ = open[(here + step) % open.len()].set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn still(width: u32, height: u32) -> Still {
        let rgba = (0..width * height)
            .flat_map(|i| [(i % width) as u8, (i / width) as u8, 0, 255])
            .collect();
        Still {
            width,
            height,
            rgba,
        }
    }
    #[test]
    fn a_rectangle_is_cut_in_the_displays_own_pixels() {
        let s = still(200, 100);
        let region = cut(&s, [0.25, 0.5, 0.1, 0.2]).unwrap();
        assert_eq!(region.dimensions(), (20, 20));
        assert_eq!(region.get_pixel(0, 0).0, [50, 50, 0, 255]);
        assert_eq!(region.get_pixel(19, 19).0, [69, 69, 0, 255]);
        // Past the edges, or no size at all: what is left of it, at least a pixel.
        assert_eq!(cut(&s, [0.9, 0.9, 5., 5.]).unwrap().dimensions(), (20, 10));
        assert_eq!(cut(&s, [1., 1., 0., 0.]).unwrap().dimensions(), (1, 1));
        assert!(cut(&s, [f64::NAN, 0., 1., 1.]).is_none());
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn displays_share_one_picture_by_their_logical_places() {
        // One to the left of the main display and higher than it, at another size.
        let parts = divide(&[(0, 0, 1920, 1080), (-1280, -200, 1280, 720)]);
        assert_eq!(parts[0][0], 0.4);
        assert_eq!(parts[0][2], 0.6);
        assert_eq!(parts[1], [0., 0., 0.4, 720. / 1280.]);
        assert_eq!(parts[0][1], 200. / 1280.);
        assert_eq!(divide(&[(0, 0, 800, 600)]), [[0., 0., 1., 1.]]);
    }
}
