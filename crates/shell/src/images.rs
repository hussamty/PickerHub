//! Image analysis for the interface: where a picture comes from (dropped, chosen, pasted), one read at
//! a time, and the answer as a binary reply. Reading the picture itself is `crates/images`.
use crate::files;
use crate::sources::{Owner, Sources};
use crate::state::AppError;
use pickerhub_images::{Analysis, PictureError};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::ipc::Response;
use tauri::{AppHandle, Manager};

pub use pickerhub_images::{KEPT_BYTES, MAX_BYTES, MAX_PIXELS};

static WORKER: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn too_large() -> AppError {
    AppError::new(
        "image_too_large",
        "PNG أو JPG أو WEBP بحجم يصل إلى 32 ميغابايت.",
    )
}

pub fn unreadable() -> AppError {
    AppError::new("image_unreadable", "تعذّر قراءة الصورة.")
}

fn refused(e: PictureError) -> AppError {
    match e {
        PictureError::TooLarge => too_large(),
        PictureError::Unreadable(detail) => unreadable().with_detail(detail),
        PictureError::Stopped => AppError::new("superseded", "أُلغيت قراءة الصورة"),
    }
}
/// The picture in sRGB, turned the way it was taken.
pub fn decode(bytes: &[u8]) -> Result<image::RgbaImage, AppError> {
    pickerhub_images::decode(bytes).map_err(refused)
}
/// Checks the format and size from the header alone.
pub fn check(bytes: &[u8]) -> Result<(), AppError> {
    pickerhub_images::check(bytes).map_err(refused)
}

/// The reply for an analyzed picture. With `keep`, the original stays with the owner that asked, so
/// Font Finder can read its real pixels: the preview has too few. The reply names it; the picture
/// itself never leaves Rust.
fn kept(mut found: Analysis, app: &AppHandle, keep: Option<Owner>, picture: Picture) -> Response {
    if let Some(owner) = keep {
        let name = found.metadata["name"]
            .as_str()
            .unwrap_or("image")
            .to_string();
        found.metadata["source"] = json!(app.state::<Sources>().park(owner, name, picture));
    }
    respond(&found.metadata, &found.png)
}
/// Formats the web view may know and this app doesn't decode: patents or licenses stand in the way of some,
/// and the web view has them already (ui/src/lib/pictures.ts).
const DRAWN: [&str; 5] = ["svg", "gif", "bmp", "heic", "heif"];
/// The file as it is, for the web view to draw, when only it may be able to read it.
pub fn foreign(name: &str, bytes: &[u8]) -> Option<Response> {
    let ext = name.rsplit('.').next()?.to_ascii_lowercase();
    (bytes.len() <= MAX_BYTES
        && DRAWN.contains(&ext.as_str())
        && !pickerhub_images::readable(bytes))
    .then(|| respond(&json!({"foreign": true, "name": name}), bytes))
}
/// A binary reply: the length of a JSON header, the header, then the bytes.
pub fn respond(header: &Value, body: &[u8]) -> Response {
    let header = serde_json::to_vec(header).expect("reply header serializes");
    let mut bytes = Vec::with_capacity(4 + header.len() + body.len());
    bytes.extend((header.len() as u32).to_le_bytes());
    bytes.extend(header);
    bytes.extend_from_slice(body);
    Response::new(bytes)
}
#[tauri::command]
pub fn cancel_image() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
}
async fn permit() -> Result<(tokio::sync::SemaphorePermit<'static>, u64), AppError> {
    let ticket = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let slot = WORKER.acquire().await.expect("image worker stays open");
    if GENERATION.load(Ordering::SeqCst) != ticket {
        return Err(AppError::new("superseded", "أُلغيت قراءة الصورة"));
    }
    Ok((slot, ticket))
}
/// Reads a picture for as long as nobody has asked for a newer one.
fn analyze(name: &str, picture: &Picture, count: usize, ticket: u64) -> Result<Analysis, AppError> {
    let wanted = || ticket == GENERATION.load(Ordering::SeqCst);
    match picture {
        Picture::Encoded(bytes) => pickerhub_images::analyze(name, bytes, count, &wanted),
        Picture::Pixels(rgba) => {
            pickerhub_images::analyze_pixels(name, rgba.clone(), count, &wanted)
        }
    }
    .map_err(refused)
}

/// A pasted or dropped picture: its bytes, with its name in a header beside them.
#[tauri::command]
pub async fn analyze_image(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<Response, AppError> {
    let bytes = crate::body::bytes(&request)?;
    let header = |name: &str| crate::body::header(&request, name);
    let name = header("x-name").unwrap_or_else(|| "image".into());
    if bytes.len() > MAX_BYTES {
        return Err(too_large());
    }
    let count = header("x-count").and_then(|s| s.parse().ok()).unwrap_or(16);
    let keep = header("x-keep").as_deref().and_then(Owner::parse);
    let (_slot, ticket) = permit().await?;
    let picture = Picture::Encoded(bytes.into_owned());
    tauri::async_runtime::spawn_blocking(move || {
        let found = analyze(&name, &picture, count, ticket)?;
        Ok(kept(found, &app, keep, picture))
    })
    .await
    .map_err(|_| AppError::new("invalid", "طلب غير صالح."))?
}

/// The file picker path: the user chooses an image in the system dialog.
#[tauri::command]
pub async fn analyze_image_file(
    app: AppHandle,
    count: Option<usize>,
    keep: Option<String>,
) -> Result<Response, AppError> {
    let Some(path) = pick_file(&app)? else {
        return Ok(Response::new(Vec::new()));
    };
    let keep = keep.as_deref().and_then(Owner::parse);
    let (_slot, ticket) = permit().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let (name, bytes) = read_file(&path)?;
        if let Some(reply) = foreign(&name, &bytes) {
            return Ok(reply);
        }
        let picture = Picture::Encoded(bytes);
        let found = analyze(&name, &picture, count.unwrap_or(16), ticket)?;
        Ok(kept(found, &app, keep, picture))
    })
    .await
    .map_err(|_| unreadable())?
}

/// Asks for one picture in the system dialog.
pub fn pick_file(app: &AppHandle) -> Result<Option<std::path::PathBuf>, AppError> {
    let kinds = [&["png", "jpg", "jpeg", "webp", "avif"][..], &DRAWN[..]].concat();
    files::ask_which(app, "", "PNG / JPG / WEBP / AVIF / SVG / HEIC", &kinds)
}

/// The name and contents of a picture file, never more than the limit.
pub fn read_file(path: &std::path::Path) -> Result<(String, Vec<u8>), AppError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes))
        .map_err(|e| unreadable().with_detail(e))?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("image");
    Ok((name.to_string(), bytes))
}

/// The last original a pixel was asked of, decoded, so that moving over it doesn't decode it each time.
#[derive(Default, Clone)]
pub struct Pixels(Arc<Mutex<Option<Decoded>>>);
struct Decoded {
    source: String,
    image: Arc<image::RgbaImage>,
    used: Instant,
}
const PIXELS_KEPT: Duration = Duration::from_secs(30);
impl Pixels {
    fn get(&self, id: &str) -> Option<Arc<image::RgbaImage>> {
        let mut slot = self.0.lock().unwrap();
        let kept = slot.as_mut().filter(|k| k.source == id)?;
        kept.used = Instant::now();
        Some(kept.image.clone())
    }
    fn put(&self, id: &str, image: Arc<image::RgbaImage>) {
        *self.0.lock().unwrap() = Some(Decoded {
            source: id.to_string(),
            image,
            used: Instant::now(),
        });
        let all = self.clone();
        // A large photo is tens of megabytes: it goes once it is no longer being picked from.
        tauri::async_runtime::spawn(async move {
            loop {
                let left = {
                    let mut slot = all.0.lock().unwrap();
                    let Some(kept) = slot.as_ref() else { return };
                    let left = PIXELS_KEPT.saturating_sub(kept.used.elapsed());
                    if left.is_zero() {
                        *slot = None;
                        return;
                    }
                    left
                };
                tokio::time::sleep(left).await;
            }
        });
    }
}
/// The pixel of a kept original at `x`, `y`, both from 0 to 1 across the picture. The page shows a smaller
/// copy, whose pixels each stand for many.
#[tauri::command]
pub async fn image_pixel(
    sources: tauri::State<'_, Sources>,
    pixels: tauri::State<'_, Pixels>,
    source: String,
    x: f64,
    y: f64,
) -> Result<Value, AppError> {
    let image = match pixels.get(&source) {
        Some(image) => image,
        None => {
            let bytes = sources.bytes(&source).await?;
            let image = tauri::async_runtime::spawn_blocking(move || decode(&bytes))
                .await
                .map_err(|_| unreadable())??;
            let image = Arc::new(image);
            pixels.put(&source, image.clone());
            image
        }
    };
    let at = |v: f64, size: u32| ((v.clamp(0., 1.) * f64::from(size)) as u32).min(size - 1);
    let (x, y) = (at(x, image.width()), at(y, image.height()));
    let [r, g, b, a] = image.get_pixel(x, y).0;
    let hex = pickerhub::color::Color(r, g, b).hex();
    Ok(
        json!({"hex": hex, "alpha": f64::from(a) / 255., "x": x, "y": y, "width": image.width(), "height": image.height()}),
    )
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(
                std::str::from_utf8(&b[i + 1..(i + 3).min(b.len())]).unwrap_or(""),
                16,
            )
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).chars().take(100).collect()
}

/// A picture as it arrived: a file's bytes, or bare pixels from the clipboard or the screen.
pub enum Picture {
    Encoded(Vec<u8>),
    Pixels(image::RgbaImage),
}

/// Accept a bitmap, a native file list, or a local file URI from the clipboard.
pub fn clipboard(app: &AppHandle) -> Result<(String, Picture), AppError> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let empty = || {
        AppError::new(
            "no_image",
            "لا توجد صورة في الحافظة. انسخ صورة أو ملف صورة أولاً.",
        )
    };
    let file = |path: &std::path::Path| {
        read_file(path).map(|(name, bytes)| (name, Picture::Encoded(bytes)))
    };
    if let Ok(bitmap) = app.clipboard().read_image() {
        let (w, h) = (bitmap.width(), bitmap.height());
        if u64::from(w) * u64::from(h) > MAX_PIXELS {
            return Err(too_large());
        }
        let rgba = image::RgbaImage::from_raw(w, h, bitmap.rgba().to_vec()).ok_or_else(empty)?;
        return Ok(("صورة ملصقة".into(), Picture::Pixels(rgba)));
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Ok(mut clipboard) = arboard::Clipboard::new()
        && let Ok(files) = clipboard.get().file_list()
        && let Some(path) = files.first()
    {
        return file(path);
    }
    let text = app.clipboard().read_text().map_err(|_| empty())?;
    let line = text
        .lines()
        .find(|line| line.starts_with("file:") || std::path::Path::new(line).is_absolute())
        .ok_or_else(empty)?;
    let path = if line.starts_with("file:") {
        tauri::Url::parse(line)
            .ok()
            .and_then(|u| u.to_file_path().ok())
            .ok_or_else(empty)?
    } else {
        line.into()
    };
    if !path.is_file() {
        return Err(empty());
    }
    file(&path)
}

#[tauri::command]
pub async fn paste_image(
    app: AppHandle,
    count: Option<usize>,
    keep: Option<String>,
) -> Result<Response, AppError> {
    let keep = keep.as_deref().and_then(Owner::parse);
    let (_slot, ticket) = permit().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let (name, picture) = clipboard(&app)?;
        if let Picture::Encoded(bytes) = &picture
            && let Some(reply) = foreign(&name, bytes)
        {
            return Ok(reply);
        }
        let found = analyze(&name, &picture, count.unwrap_or(16), ticket)?;
        Ok(kept(found, &app, keep, picture))
    })
    .await
    .map_err(|_| unreadable())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_refusals_reach_the_interface() {
        assert_eq!(percent_decode("%D8%B5%D9%88%D8%B1%D8%A9.png"), "صورة.png");
        assert_eq!(percent_decode("bad%2"), "bad%2");
        assert_eq!(
            decode(b"not an image").unwrap_err().code,
            "image_unreadable"
        );
        assert_eq!(
            check(&vec![0; MAX_BYTES + 1]).unwrap_err().code,
            "image_too_large"
        );
        let picture = Picture::Pixels(image::RgbaImage::new(4, 4));
        let old = GENERATION.load(Ordering::SeqCst).wrapping_sub(1);
        assert_eq!(
            analyze("x", &picture, 16, old).unwrap_err().code,
            "superseded"
        );
    }
}
