//! The tray menu and the global shortcut: picking from anywhere, without opening the window first,
//! and the tray as the window's home when "Close to tray" is on.
//!
//! Where the workbench window is has one source of truth, `Presence`. It changes only through
//! `show`, `hide` and `conceal` (what the app does to the window) and `observe` (what the person
//! does to it: minimizing, restoring, switching back), and every change relabels the tray's
//! Show/Hide item. The platform is never asked right after a request: on Linux a hide is queued to
//! GTK and `is_visible()` keeps answering true until it lands, so a window just closed to the tray
//! still offered "Hide PickerHub".
use crate::capture::pick_once;
use crate::state::{AppError, AppState};
use serde::Deserialize;
use std::sync::{Mutex, OnceLock};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow, WindowEvent, Wry};

/// The tray's words; the interface sends them in its language (`tray_labels`).
#[derive(Deserialize, Clone)]
pub struct TrayLabels {
    pick: String,
    show: String,
    hide: String,
    settings: String,
    quit: String,
}
impl Default for TrayLabels {
    fn default() -> Self {
        Self {
            pick: "التقاط لون".into(),
            show: "إظهار PickerHub".into(),
            hide: "إخفاء PickerHub".into(),
            settings: "الإعدادات".into(),
            quit: "إنهاء PickerHub".into(),
        }
    }
}

/// Where the workbench window is, as the person sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Presence {
    /// On screen, possibly behind other windows. The tray offers Hide.
    Shown,
    /// In the taskbar or the dock. The tray offers Show.
    Minimized,
    /// Off screen: in the tray, during a pick, or before the first frame. The tray offers Show.
    #[default]
    Hidden,
}

struct TrayItems {
    pick: MenuItem<Wry>,
    toggle: MenuItem<Wry>,
    settings: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

#[derive(Default)]
pub struct System {
    // Installed once, only after the tray was created successfully.
    items: OnceLock<TrayItems>,
    labels: Mutex<TrayLabels>,
    presence: Mutex<Presence>,
    shortcut: Mutex<Option<Registered>>,
}

enum Registered {
    Plugin(String),
    #[cfg(target_os = "linux")]
    Portal(tauri::async_runtime::JoinHandle<()>),
}

/// Runs a pick for the tray or the shortcut and tells the interface what happened.
pub fn run_pick(app: &AppHandle, quick: bool, copy: bool, event: &'static str) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match pick_once(&app, quick, copy).await {
            Ok(Some(p)) => {
                let _ = app.emit(event, p);
            }
            Ok(None) => {
                let _ = app.emit("pick-cancelled", ());
            }
            Err(e) => {
                let _ = app.emit("pick-failed", e);
            }
        }
    });
}

/// The tray's own image, drawn for its size (scripts/icons.py): the 32 px icon on Windows and Linux,
/// and on macOS the P alone in black, a template image the menu bar tints to match itself.
#[cfg(target_os = "macos")]
const TRAY_ICON: &[u8] = include_bytes!("../icons/tray-template.png");
#[cfg(not(target_os = "macos"))]
const TRAY_ICON: &[u8] = include_bytes!("../icons/tray.png");

/// The tray: one pick, the window (show or hide, settings) and quit. On Windows a double click
/// opens the window and the menu is on the right button; macOS keeps its click-to-open menu, and
/// Linux trays (AppIndicator) send no clicks, so there the menu's Show item reopens the window.
pub fn tray(app: &AppHandle) -> tauri::Result<()> {
    let labels = app.state::<System>().labels.lock().unwrap().clone();
    let items = TrayItems {
        pick: MenuItem::with_id(app, "pick", &labels.pick, true, None::<&str>)?,
        toggle: MenuItem::with_id(app, "toggle", &labels.show, true, None::<&str>)?,
        settings: MenuItem::with_id(app, "settings", &labels.settings, true, None::<&str>)?,
        quit: MenuItem::with_id(app, "quit", &labels.quit, true, None::<&str>)?,
    };
    let (a, b) = (
        PredefinedMenuItem::separator(app)?,
        PredefinedMenuItem::separator(app)?,
    );
    let menu = Menu::with_items(
        app,
        &[
            &items.pick,
            &a,
            &items.toggle,
            &items.settings,
            &b,
            &items.quit,
        ],
    )?;
    TrayIconBuilder::with_id("main")
        .icon(tauri::image::Image::from_bytes(TRAY_ICON)?)
        .icon_as_template(cfg!(target_os = "macos"))
        .tooltip("PickerHub")
        .menu(&menu)
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "pick" => run_pick(app, false, true, "picked"),
            // The item acts on the state it names, not on what the platform reports right now.
            "toggle" => {
                if offers_hide(presence(app)) {
                    hide(app)
                } else {
                    show(app)
                }
            }
            "settings" => {
                show(app);
                let _ = app.emit("open-settings", ());
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        })
        .build(app)?;
    let system = app.state::<System>();
    system
        .items
        .set(items)
        .map_err(|_| std::io::Error::other("tray already initialized"))?;
    relabel(app);
    Ok(())
}

fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

/// Where the window is now.
pub fn presence(app: &AppHandle) -> Presence {
    *app.state::<System>().presence.lock().unwrap()
}

/// Records where the window is, and relabels the tray when that changed.
fn settle(app: &AppHandle, next: Presence) {
    let previous = std::mem::replace(&mut *app.state::<System>().presence.lock().unwrap(), next);
    if previous != next {
        relabel(app);
    }
}

/// The Show/Hide item names the action that applies now. The label is chosen and set on the UI
/// thread, from the state as it is when the task runs: a relabel posted from a pick's thread can
/// never write an older state over a newer one, and no caller waits for a UI thread that may itself
/// be inside a window callback.
fn relabel(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let system = handle.state::<System>();
        let Some(items) = system.items.get() else {
            return;
        };
        let shown = offers_hide(*system.presence.lock().unwrap());
        let text = {
            let labels = system.labels.lock().unwrap();
            if shown {
                labels.hide.clone()
            } else {
                labels.show.clone()
            }
        };
        let _ = items.toggle.set_text(text);
    });
}

/// Brings the window back: the first frame, the tray, a second launch or the end of a pick.
pub fn show(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
    settle(app, Presence::Shown);
}

/// Puts the window away in the tray; the app keeps running. Its place and size are saved first.
pub fn hide(app: &AppHandle) {
    save_window(app);
    conceal(app);
}

/// Takes the window off the screen without saving its place: a pick looks through it for a moment.
pub fn conceal(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        let _ = w.hide();
    }
    settle(app, Presence::Hidden);
}

/// Follows what the person does to the window itself: minimizing or restoring it from the title
/// bar, the taskbar or the dock, and coming back to it. Only `show` brings a hidden window back, so
/// a focus event still queued from before a hide cannot mark the window shown again.
pub fn observe(window: &tauri::Window, event: &WindowEvent) {
    let app = window.app_handle();
    match event {
        WindowEvent::Focused(true) => settle(app, observed(presence(app), false)),
        WindowEvent::Resized(_) => reconcile(app),
        WindowEvent::Focused(false) => {
            reconcile(app);
            // macOS reports nothing when a window is minimized, and some window managers report it
            // only after the focus has moved on: look again once the animation is over.
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(450)).await;
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || reconcile(&handle));
            });
        }
        _ => {}
    }
}

/// Shown or minimized, from the window's own minimized state. A hidden window stays hidden.
fn reconcile(app: &AppHandle) {
    let current = presence(app);
    if current == Presence::Hidden {
        return;
    }
    let minimized = main_window(app).is_some_and(|w| w.is_minimized().unwrap_or(false));
    settle(app, observed(current, minimized));
}

/// Where the window's own events leave it: in the tray it stays there, since only `show` brings it
/// back; otherwise it is minimized or on screen, as the window reports.
fn observed(current: Presence, minimized: bool) -> Presence {
    match current {
        Presence::Hidden => Presence::Hidden,
        _ if minimized => Presence::Minimized,
        _ => Presence::Shown,
    }
}

/// The tray's item offers Hide only for a window on screen; minimized or in the tray, it offers Show.
fn offers_hide(presence: Presence) -> bool {
    presence == Presence::Shown
}

/// Saves and quits for good: the tray's Quit, or closing with the tray option off.
pub fn quit(app: &AppHandle) {
    if let Err(error) = app.state::<crate::state::AppState>().ensure_saved() {
        show(app);
        let _ = app.emit("save-failed", error);
        return;
    }
    save_window(app);
    app.exit(0);
}

fn save_window(app: &AppHandle) {
    use tauri_plugin_window_state::AppHandleExt;
    let _ = app.save_window_state(crate::WINDOW_STATE);
}

/// Whether closing the window should hide it in the tray: the setting is on and a tray exists to
/// bring it back from. Without a tray, closing still quits, so the app can never become unreachable.
pub fn closes_to_tray(app: &AppHandle) -> bool {
    app.state::<System>().items.get().is_some()
        && app.try_state::<AppState>().is_some_and(|s| {
            s.workspace()
                .extra
                .get("minimizeToTray")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
}

/// The interface shows the window once its first frame is laid out, so it never flashes white.
#[tauri::command]
pub fn show_window(app: AppHandle) {
    show(&app);
}

/// The interface sends its canvas color, and the window paints it wherever the page has not drawn
/// yet: before the first frame and in the strip a resize uncovers, which would otherwise be white.
#[tauri::command]
pub fn window_canvas(app: AppHandle, color: String) {
    let (Some(w), Some(c)) = (main_window(&app), pickerhub_store::model::parse_hex(&color)) else {
        return;
    };
    let _ = w.set_background_color(Some(tauri::window::Color(c.0, c.1, c.2, 255)));
}

/// The interface sends the tray's words in its language whenever the language changes.
#[tauri::command]
pub fn tray_labels(app: AppHandle, labels: TrayLabels) {
    let system = app.state::<System>();
    if let Some(items) = system.items.get() {
        let _ = items.pick.set_text(&labels.pick);
        let _ = items.settings.set_text(&labels.settings);
        let _ = items.quit.set_text(&labels.quit);
    }
    *system.labels.lock().unwrap() = labels;
    relabel(&app);
}

/// Whether this desktop has a tray icon, so the interface offers the close-to-tray setting.
#[tauri::command]
pub fn tray_available(app: AppHandle) -> bool {
    app.state::<System>().items.get().is_some()
}

fn plugin_accelerator(shortcut: &str) -> String {
    shortcut.replace("Ctrl", "CommandOrControl")
}

/// Registers (or releases) the global shortcut. Off by default; F8 stays local to the window.
/// Wayland has no global keys for clients, so there the desktop portal binds it with the user's consent.
#[tauri::command]
pub async fn apply_shortcut(
    app: AppHandle,
    enabled: bool,
    shortcut: String,
    quick: bool,
) -> Result<(), AppError> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    if !pickerhub_store::model::SHORTCUTS.contains(&shortcut.as_str()) {
        return Err(AppError::new("invalid", "طلب غير صالح."));
    }
    let system = app.state::<System>();
    match system.shortcut.lock().unwrap().take() {
        Some(Registered::Plugin(acc)) => {
            let _ = app.global_shortcut().unregister(acc.as_str());
        }
        #[cfg(target_os = "linux")]
        Some(Registered::Portal(task)) => task.abort(),
        None => {}
    }
    if !enabled {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    if pickerhub_capture::backend() == pickerhub_capture::Backend::Portal {
        let task = portal::bind(app.clone(), shortcut, quick).await?;
        *system.shortcut.lock().unwrap() = Some(Registered::Portal(task));
        return Ok(());
    }
    let acc = plugin_accelerator(&shortcut);
    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(acc.as_str(), move |_app, _shortcut, event| {
            if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                run_pick(&handle, quick, true, "picked");
            }
        })
        .map_err(|e| {
            AppError::new(
                "shortcut_taken",
                "الاختصار مستخدم أو غير متاح. اختر اختصاراً مختلفاً.",
            )
            .with_detail(e)
        })?;
    *system.shortcut.lock().unwrap() = Some(Registered::Plugin(acc));
    Ok(())
}

#[cfg(target_os = "linux")]
mod portal {
    use super::run_pick;
    use crate::state::AppError;
    use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
    use futures_util::StreamExt;
    use tauri::AppHandle;

    pub async fn bind(
        app: AppHandle,
        shortcut: String,
        quick: bool,
    ) -> Result<tauri::async_runtime::JoinHandle<()>, AppError> {
        let fail = |e: ashpd::Error| {
            AppError::new(
                "shortcut_portal",
                "لم يُسمح بتفعيل الاختصار العام. يمكنك إعادة المحاولة من الإعدادات.",
            )
            .with_detail(e)
        };
        let proxy = GlobalShortcuts::new().await.map_err(fail)?;
        let session = proxy
            .create_session(Default::default())
            .await
            .map_err(fail)?;
        let trigger = shortcut
            .replace("Ctrl", "CTRL")
            .replace("Shift", "SHIFT")
            .replace("Alt", "ALT");
        let wanted = NewShortcut::new("pick", "PickerHub: التقاط ونسخ اللون")
            .preferred_trigger(Some(trigger.as_str()));
        // The portal can activate the shortcut as soon as it acknowledges the binding.
        let mut activated = proxy.receive_activated().await.map_err(fail)?;
        proxy
            .bind_shortcuts(&session, &[wanted], None, Default::default())
            .await
            .map_err(fail)?
            .response()
            .map_err(fail)?;
        Ok(tauri::async_runtime::spawn(async move {
            let _keep = (proxy, session); // the binding lives as long as its session
            while let Some(a) = activated.next().await {
                if a.shortcut_id() == "pick" {
                    run_pick(&app, quick, true, "picked");
                }
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Presence, observed, offers_hide};

    #[test]
    fn only_show_takes_the_window_out_of_the_tray() {
        // A focus or resize event still queued from before a hide cannot bring the window back.
        assert_eq!(observed(Presence::Hidden, false), Presence::Hidden);
        assert_eq!(observed(Presence::Hidden, true), Presence::Hidden);
    }

    #[test]
    fn minimizing_and_restoring_follow_the_window() {
        assert_eq!(observed(Presence::Shown, true), Presence::Minimized);
        assert_eq!(observed(Presence::Minimized, false), Presence::Shown);
        assert_eq!(observed(Presence::Minimized, true), Presence::Minimized);
        assert_eq!(observed(Presence::Shown, false), Presence::Shown);
    }

    #[test]
    fn the_tray_offers_hide_only_for_a_window_on_screen() {
        assert!(offers_hide(Presence::Shown));
        assert!(!offers_hide(Presence::Minimized));
        assert!(!offers_hide(Presence::Hidden));
        assert_eq!(Presence::default(), Presence::Hidden);
    }
}
