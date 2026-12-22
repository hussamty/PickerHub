//! Image analysis: decode within limits, scale to a 768 px preview, and ask the core for the colors
//! and where each one lives in the picture.
use crate::fonts::sources::{Owner, Sources};
use crate::state::AppError;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::ipc::Response;
static WORKER: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
static GENERATION: AtomicU64 = AtomicU64::new(0);
use image::{ImageReader, imageops::FilterType};
use serde_json::{Value, json};
use std::io::Cursor;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

pub const MAX_BYTES: usize = 32 << 20;
pub const MAX_PIXELS: u64 = 40_000_000;
/// The most a compressed original may take while it is kept: every pixel, poorly compressed.
pub const KEPT_BYTES: usize = 4 * MAX_PIXELS as usize;
const PREVIEW: u32 = 768;

pub fn too_large() -> AppError {
    AppError::new(
        "image_too_large",
        "PNG أو JPG أو WEBP بحجم يصل إلى 32 ميغابايت.",
    )
}

pub fn unreadable() -> AppError {
    AppError::new("image_unreadable", "تعذّر قراءة الصورة.")
}

struct Analysis {
    metadata: Value,
    png: Vec<u8>,
}
impl Analysis {
    fn response(self) -> Response {
        respond(&self.metadata, &self.png)
    }
    /// Leaves the original with the owner that asked, so Font Finder can read its real pixels:
    /// this preview has too few. The reply names it; the picture itself never leaves Rust.
    fn kept(mut self, app: &AppHandle, keep: Option<Owner>, picture: Picture) -> Response {
        if let Some(owner) = keep {
            let name = self.metadata["name"]
                .as_str()
                .unwrap_or("image")
                .to_string();
            self.metadata["source"] = json!(app.state::<Sources>().park(owner, name, picture));
        }
        self.response()
    }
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
        return Err(AppError::new("superseded", "أُلغي التحليل"));
    }
    Ok((slot, ticket))
}
fn active(ticket: u64) -> Result<(), AppError> {
    if ticket != GENERATION.load(Ordering::SeqCst) {
        return Err(AppError::new("superseded", "أُلغي التحليل"));
    }
    Ok(())
}
/// A decoder for an encoded picture whose size is within the limits; nothing is decoded yet.
fn decoder(bytes: &[u8], limit: usize) -> Result<impl image::ImageDecoder + '_, AppError> {
    if bytes.len() > limit {
        return Err(too_large());
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| unreadable())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_PIXELS * 4 + (64 << 20));
    reader.limits(limits);
    use image::ImageDecoder;
    let decoder = reader
        .into_decoder()
        .map_err(|e| unreadable().with_detail(e))?;
    let (w, h) = decoder.dimensions();
    if w as u64 * h as u64 > MAX_PIXELS {
        return Err(too_large());
    }
    Ok(decoder)
}
/// The picture as it is meant to be seen: its first frame, turned the way its EXIF data says.
pub fn decode(bytes: &[u8]) -> Result<image::RgbaImage, AppError> {
    use image::ImageDecoder;
    // Pasted pixels, compressed by the app itself, may take more room than a file may.
    let mut decoder = decoder(bytes, KEPT_BYTES)?;
    let turn = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut image =
        image::DynamicImage::from_decoder(decoder).map_err(|e| unreadable().with_detail(e))?;
    image.apply_orientation(turn);
    Ok(image.into_rgba8())
}
/// Checks the format and size from the header alone.
pub fn check(bytes: &[u8]) -> Result<(), AppError> {
    decoder(bytes, MAX_BYTES).map(|_| ())
}

fn analyze(name: &str, bytes: &[u8], count: usize, ticket: u64) -> Result<Analysis, AppError> {
    let decoder = decoder(bytes, MAX_BYTES)?;
    active(ticket)?;
    let img =
        image::DynamicImage::from_decoder(decoder).map_err(|e| unreadable().with_detail(e))?;
    analyze_pixels(name, img, count, ticket)
}

fn analyze_pixels(
    name: &str,
    img: image::DynamicImage,
    count: usize,
    ticket: u64,
) -> Result<Analysis, AppError> {
    active(ticket)?;
    let (w, h) = (img.width(), img.height());
    let preview = if w.max(h) > PREVIEW {
        img.resize(PREVIEW, PREVIEW, FilterType::Triangle)
    } else {
        img
    };
    let rgba = preview.to_rgba8();
    let (pw, ph) = rgba.dimensions();
    active(ticket)?;
    let colors = pickerhub::locate_sensitive(
        rgba.as_raw(),
        pw as usize,
        ph as usize,
        count.clamp(3, 16),
        if count >= 12 { 0.55 } else { 1.0 },
    );
    active(ticket)?;
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        Cursor::new(&mut png),
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Sub,
    );
    rgba.write_with_encoder(encoder)
        .map_err(|e| unreadable().with_detail(e))?;
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    Ok(Analysis {
        png,
        metadata: json!({
            "name": if stem.trim().is_empty() { "image" } else { stem },
            "width": w, "height": h,
            "previewWidth": pw, "previewHeight": ph,
            "fingerprint": fingerprint(rgba.as_raw()),
            "colors": colors,
        }),
    })
}

/// A short, stable fingerprint of the analyzed pixels (FNV-1a, 64 bits), so a theme can tell
/// whether two images were the same picture without keeping either one.
fn fingerprint(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Bytes sent as the raw request body (pasted or dropped images); the name rides in a header.
#[tauri::command]
pub async fn analyze_image(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<Response, AppError> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err(AppError::new("invalid", "طلب غير صالح."));
    };
    // Header values are ASCII, so the interface percent-encodes the file name.
    let name = request
        .headers()
        .get("x-name")
        .and_then(|v| v.to_str().ok())
        .map(percent_decode)
        .unwrap_or_else(|| "image".into());
    if bytes.len() > MAX_BYTES {
        return Err(too_large());
    }
    let header = |name: &str| request.headers().get(name)?.to_str().ok();
    let count = header("x-count").and_then(|s| s.parse().ok()).unwrap_or(16);
    let keep = header("x-keep").and_then(Owner::parse);
    let (_slot, ticket) = permit().await?;
    let bytes = bytes.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let analysis = analyze(&name, &bytes, count, ticket)?;
        Ok(analysis.kept(&app, keep, Picture::Encoded(bytes)))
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
        let analysis = analyze(&name, &bytes, count.unwrap_or(16), ticket)?;
        Ok(analysis.kept(&app, keep, Picture::Encoded(bytes)))
    })
    .await
    .map_err(|_| unreadable())?
}

/// Asks for one picture in the system dialog.
pub fn pick_file(app: &AppHandle) -> Result<Option<std::path::PathBuf>, AppError> {
    app.dialog()
        .file()
        .add_filter("PNG / JPG / WEBP", &["png", "jpg", "jpeg", "webp"])
        .blocking_pick_file()
        .map(|path| path.into_path().map_err(|_| unreadable()))
        .transpose()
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
        let count = count.unwrap_or(16);
        let (name, picture) = clipboard(&app)?;
        let analysis = match &picture {
            Picture::Encoded(bytes) => analyze(&name, bytes, count, ticket)?,
            Picture::Pixels(rgba) => {
                let image = image::DynamicImage::ImageRgba8(rgba.clone());
                analyze_pixels(&name, image, count, ticket)?
            }
        };
        Ok(analysis.kept(&app, keep, picture))
    })
    .await
    .map_err(|_| unreadable())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_two_color_picture_gives_both_colors_with_marks() {
        let mut img = image::RgbaImage::new(1600, 900);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = if x < 1200 {
                image::Rgba([135, 206, 235, 255])
            } else {
                image::Rgba([200, 85, 61, 255])
            };
        }
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let v = analyze("meadow.png", &png, 16, 0).unwrap().metadata;
        assert_eq!(v["name"], "meadow");
        assert_eq!(v["previewWidth"], 768);
        let colors = v["colors"].as_array().unwrap();
        assert_eq!(colors[0]["hex"], "#87CEEB");
        assert!((colors[0]["percent"].as_f64().unwrap() - 75.0).abs() < 1.0);
        assert!(colors.iter().all(|c| c["x"].is_f64()));
        assert!(analyze("x.png", b"not an image", 16, 0).is_err());
        assert_eq!(percent_decode("%D8%B5%D9%88%D8%B1%D8%A9.png"), "صورة.png");
        assert_eq!(percent_decode("bad%2"), "bad%2");
    }
    /// A photo a phone stored sideways is read the way it is seen, at its full size.
    #[test]
    fn decoding_turns_the_picture_as_its_exif_data_says() {
        let mut img = image::RgbImage::new(40, 20);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = image::Rgb(if x < 20 { [250, 0, 0] } else { [0, 0, 250] });
        }
        let mut jpeg = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
            .unwrap();
        // Orientation 6 (turn a quarter clockwise), as the first segment after the start marker.
        let mut exif =
            b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0".to_vec();
        let mut turned = jpeg[..2].to_vec();
        turned.extend([0xff, 0xe1]);
        turned.extend((exif.len() as u16 + 2).to_be_bytes());
        turned.append(&mut exif);
        turned.extend_from_slice(&jpeg[2..]);
        assert_eq!(decode(&jpeg).unwrap().dimensions(), (40, 20));
        let image = decode(&turned).unwrap();
        assert_eq!(image.dimensions(), (20, 40));
        assert!(image.get_pixel(10, 5).0[0] > 200 && image.get_pixel(10, 35).0[2] > 200);
        // The color analysis keeps its own reading of the file.
        assert_eq!(
            analyze("x.jpg", &turned, 16, 0).unwrap().metadata["width"],
            40
        );
        assert!(check(&turned[..60]).is_err());
        assert_eq!(
            check(&vec![0; MAX_BYTES + 1]).unwrap_err().code,
            "image_too_large"
        );
    }
}
