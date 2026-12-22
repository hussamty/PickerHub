//! Still pictures of the screen, for choosing a region of it. X11 and Windows read a rectangle of
//! the desktop directly; on Wayland the desktop portal takes the picture, after asking; macOS runs the
//! system's own `screencapture`, whose region picker the person already knows.
use crate::CaptureError;

/// Opaque RGBA, row by row, at the place it was read from.
pub struct Still {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
#[cfg(any(target_os = "linux", windows))]
/// More than any real desktop: a wrong size must not reserve memory for itself.
const MAX_PIXELS: u64 = 150_000_000;

fn failed() -> CaptureError {
    CaptureError::new("region", "تعذّر التقاط الشاشة.")
}
#[cfg(any(target_os = "linux", windows))]
fn sized(width: u32, height: u32) -> Result<usize, CaptureError> {
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 || pixels > MAX_PIXELS {
        return Err(failed());
    }
    Ok(pixels as usize * 4)
}

/// A rectangle of the X11 root window, in its pixels. What falls outside the screen stays black.
#[cfg(target_os = "linux")]
pub fn x11(x: i32, y: i32, width: u32, height: u32) -> Result<Still, CaptureError> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder};
    let mut rgba = vec![0u8; sized(width, height)?];
    let err = |e: &dyn std::fmt::Display| failed().with(e);
    let (conn, screen) = x11rb::connect(None).map_err(|e| err(&e))?;
    let setup = conn.setup();
    let screen = &setup.roots[screen];
    let (sw, sh) = (
        i32::from(screen.width_in_pixels),
        i32::from(screen.height_in_pixels),
    );
    let (x0, y0) = (x.clamp(0, sw), y.clamp(0, sh));
    let (x1, y1) = (
        x.saturating_add_unsigned(width).clamp(0, sw),
        y.saturating_add_unsigned(height).clamp(0, sh),
    );
    if x1 <= x0 || y1 <= y0 {
        return Err(failed());
    }
    let lsb = setup.image_byte_order == ImageOrder::LSB_FIRST;
    // In bands, so that no single reply is larger than the server allows.
    const BAND: i32 = 256;
    let mut top = y0;
    while top < y1 {
        let rows = (y1 - top).min(BAND);
        let image = conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                screen.root,
                x0 as i16,
                top as i16,
                (x1 - x0) as u16,
                rows as u16,
                !0,
            )
            .map_err(|e| err(&e))?
            .reply()
            .map_err(|e| err(&e))?;
        let bytes = setup
            .pixmap_formats
            .iter()
            .find(|f| f.depth == image.depth)
            .map_or(0, |f| usize::from(f.bits_per_pixel) / 8);
        let stride = image.data.len() / rows as usize;
        if !(3..=4).contains(&bytes) || stride < (x1 - x0) as usize * bytes {
            return Err(failed().with("unsupported visual"));
        }
        for (row, line) in image.data.chunks_exact(stride).enumerate() {
            let at = ((top - y) as usize + row) * width as usize + (x0 - x) as usize;
            let out = &mut rgba[at * 4..][..(x1 - x0) as usize * 4];
            for (p, d) in line.chunks_exact(bytes).zip(out.as_chunks_mut::<4>().0) {
                // TrueColor masks 0xff0000, 0xff00, 0xff, in the server's byte order.
                let (r, g, b) = match (lsb, bytes) {
                    (true, _) => (p[2], p[1], p[0]),
                    (false, 4) => (p[1], p[2], p[3]),
                    (false, _) => (p[0], p[1], p[2]),
                };
                d.copy_from_slice(&[r, g, b, 255]);
            }
        }
        top += rows;
    }
    Ok(Still {
        width,
        height,
        rgba,
    })
}

/// A rectangle of the Windows virtual desktop, in physical pixels: it may start left of or above the
/// primary display, at negative coordinates.
#[cfg(windows)]
pub fn windows(x: i32, y: i32, width: u32, height: u32) -> Result<Still, CaptureError> {
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC,
        CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, ReleaseDC, SRCCOPY,
        SelectObject,
    };
    let length = sized(width, height)?;
    // SAFETY: GDI objects are created, used and released on this thread within the call, and the
    // pixels are copied out before their bitmap is deleted.
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let memory = CreateCompatibleDC(screen);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32), // top-down rows
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(
            memory,
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        let mut rgba = None;
        if !dib.is_null() && !bits.is_null() {
            let old = SelectObject(memory, dib);
            let (w, h) = (width as i32, height as i32);
            if BitBlt(memory, 0, 0, w, h, screen, x, y, SRCCOPY | CAPTUREBLT) != 0 {
                let mut out = std::slice::from_raw_parts(bits as *const u8, length).to_vec();
                for p in out.as_chunks_mut::<4>().0 {
                    p.swap(0, 2);
                    p[3] = 255;
                }
                rgba = Some(out);
            }
            SelectObject(memory, old);
        }
        if !dib.is_null() {
            DeleteObject(dib);
        }
        DeleteDC(memory);
        ReleaseDC(std::ptr::null_mut(), screen);
        rgba.map(|rgba| Still {
            width,
            height,
            rgba,
        })
        .ok_or_else(failed)
    }
}

/// What the desktop portal gave: the encoded picture, and whether the person already chose a region
/// in the system's own picker.
#[cfg(target_os = "linux")]
pub struct Portal {
    pub encoded: Vec<u8>,
    pub chosen: bool,
}
/// Asks the desktop portal for a picture of the whole desktop. Where that is not allowed without the
/// system's own picker, that picker opens instead. `None` when the person cancels.
#[cfg(target_os = "linux")]
pub async fn portal() -> Result<Option<Portal>, CaptureError> {
    use ashpd::Error::Response;
    use ashpd::desktop::ResponseError::Cancelled;
    use ashpd::desktop::screenshot::Screenshot;
    use std::time::{Duration, SystemTime};
    for interactive in [false, true] {
        let started = SystemTime::now();
        let ask = async {
            Screenshot::request()
                .interactive(interactive)
                .modal(true)
                .send()
                .await?
                .response()
        };
        let reply = tokio::time::timeout(Duration::from_secs(180), ask)
            .await
            .map_err(|_| {
                CaptureError::new("portal_timeout", "انتهت مهلة التقاط الشاشة. أعد المحاولة.")
            })?;
        match reply {
            Ok(shot) => {
                return taken(shot.uri().as_str(), started).map(|encoded| {
                    Some(Portal {
                        encoded,
                        chosen: interactive,
                    })
                });
            }
            Err(Response(Cancelled)) => return Ok(None),
            Err(_) if !interactive => {}
            Err(e) => {
                return Err(CaptureError::new(
                    "region_denied",
                    "لم يسمح النظام بالتقاط الشاشة. اسمح به لتطبيق PickerHub في إعدادات الخصوصية، أو الصق لقطة شاشة.",
                )
                .with(e));
            }
        }
    }
    Ok(None)
}
/// Reads the picture the portal saved, then removes it: it was made for this one request, and a copy
/// of the screen should not stay behind. Only a file written after the request is removed.
#[cfg(target_os = "linux")]
fn taken(uri: &str, asked: std::time::SystemTime) -> Result<Vec<u8>, CaptureError> {
    use std::io::Read;
    let path = local(uri).ok_or_else(|| failed().with("not a file"))?;
    let fail = |e: std::io::Error| failed().with(e.kind());
    let mut file = std::fs::File::open(&path).map_err(fail)?;
    let about = file.metadata().map_err(fail)?;
    if !about.is_file() || about.len() > 256 << 20 {
        return Err(failed());
    }
    let mut encoded = Vec::with_capacity(about.len() as usize);
    file.read_to_end(&mut encoded).map_err(fail)?;
    let fresh = about
        .modified()
        .is_ok_and(|m| m + std::time::Duration::from_secs(2) >= asked);
    let plain = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file());
    if fresh && plain {
        let _ = std::fs::remove_file(&path);
    }
    Ok(encoded)
}
/// The path of a `file://` URI on this machine.
#[cfg(target_os = "linux")]
fn local(uri: &str) -> Option<std::path::PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let mut out = Vec::new();
    let mut bytes = rest.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let (hi, lo) = (bytes.next()?, bytes.next()?);
            let digit = |b: u8| (b as char).to_digit(16);
            out.push((digit(hi)? * 16 + digit(lo)?) as u8);
        } else {
            out.push(b);
        }
    }
    Some(std::ffi::OsString::from_vec(out).into())
}

/// Runs the system's region picker and gives the encoded picture, or `None` on Escape. The picture
/// passes through a private temporary folder that is removed at once.
#[cfg(target_os = "macos")]
pub fn macos() -> Result<Option<Vec<u8>>, CaptureError> {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
    }
    // Without this permission the system gives the wallpaper alone, which would look like a result.
    // SAFETY: both take nothing and only read or ask for this app's own permission.
    if !unsafe { CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() } {
        return Err(CaptureError::new(
            "region_denied",
            "لم يسمح النظام بالتقاط الشاشة. اسمح به لتطبيق PickerHub في إعدادات الخصوصية، أو الصق لقطة شاشة.",
        ));
    }
    use std::os::unix::fs::DirBuilderExt;
    let fail = |e: std::io::Error| failed().with(e.kind());
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let folder =
        std::env::temp_dir().join(format!("pickerhub-region-{}-{unique}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .map_err(fail)?;
    let file = folder.join("region.png");
    let done = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-i", "-x", "-t", "png"])
        .arg(&file)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let picture = std::fs::read(&file).ok().filter(|b| !b.is_empty());
    let _ = std::fs::remove_dir_all(&folder);
    done.map_err(fail)?;
    // No file: the person pressed Escape.
    Ok(picture)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn only_local_files_are_read() {
        let path = |uri: &str| local(uri).map(|p| p.to_string_lossy().into_owned());
        assert_eq!(
            path("file:///tmp/a%20b.png").as_deref(),
            Some("/tmp/a b.png")
        );
        assert_eq!(
            path("file://localhost/tmp/%D8%A3.png").as_deref(),
            Some("/tmp/أ.png")
        );
        for bad in [
            "https://example.com/a.png",
            "file://server/a.png",
            "/tmp/a.png",
            "file:///tmp/%2",
            "file:///tmp/%zz",
        ] {
            assert_eq!(path(bad), None, "{bad}");
        }
    }
    #[test]
    fn a_portal_picture_is_removed_and_an_older_file_is_not() {
        let folder = std::env::temp_dir().join(format!("pickerhub-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("shot.png");
        let uri = format!("file://{}", file.display());
        std::fs::write(&file, b"png").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        assert_eq!(taken(&uri, later).unwrap(), b"png");
        assert!(file.exists(), "it was there before the request");
        assert_eq!(taken(&uri, std::time::SystemTime::now()).unwrap(), b"png");
        assert!(!file.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }
    #[test]
    fn absurd_sizes_are_refused() {
        assert!(sized(0, 10).is_err());
        assert!(sized(u32::MAX, u32::MAX).is_err());
        assert_eq!(sized(2, 3).unwrap(), 24);
    }
}
