//! Pictures for moodboards. A picture is read by `crates/images`, made small enough to live with (its longer
//! side at most 1600 px), written again without the place and camera data photos carry, and kept beside the
//! library (`pickerhub_store::boards`).
use crate::images::{self, Picture};
use crate::state::{AppError, AppState};
use image::{ExtendedColorType, ImageEncoder, RgbaImage, codecs, imageops};
use pickerhub_store::boards::{MAX_FOLDER, Pictures};
use serde_json::{Value, json};
use std::collections::HashSet;
use tauri::ipc::Response;
use tauri::{AppHandle, State};

const SIDE: u32 = 1600;
const QUALITY: u8 = 88;

pub fn full(e: std::io::Error) -> AppError {
    if e.kind() == std::io::ErrorKind::StorageFull {
        return AppError::new(
            "pictures_full",
            "امتلأ مجلد صور لوحات الإلهام. احذف الصور غير المستخدمة من الإعدادات.",
        );
    }
    AppError::new("save_failed", "تعذّر حفظ الملف").with_detail(e)
}
/// Every picture a board shows, now or in the steps undo can go back to.
fn shown(state: &AppState) -> HashSet<String> {
    let mut out: HashSet<String> = HashSet::new();
    // The names are found in the text: parsing forty libraries to ask each for its boards would take longer.
    state.every_library(|text| {
        out.extend(
            text.split('"')
                .filter(|s| pickerhub_store::boards::is_file(s))
                .map(str::to_string),
        );
    });
    out
}
/// Smaller when it is large, and encoded again: JPEG, or PNG when it is see-through.
fn encoded(rgba: RgbaImage) -> Result<(Vec<u8>, &'static str, u32, u32), AppError> {
    let (w, h) = rgba.dimensions();
    let long = w.max(h);
    let rgba = if long > SIDE {
        let to = |v: u32| (u64::from(v) * u64::from(SIDE) / u64::from(long)).max(1) as u32;
        imageops::resize(&rgba, to(w), to(h), imageops::FilterType::CatmullRom)
    } else {
        rgba
    };
    let (w, h) = rgba.dimensions();
    let clear = rgba.pixels().any(|p| p.0[3] < 250);
    let mut out = Vec::new();
    let done = if clear {
        codecs::png::PngEncoder::new(&mut out).write_image(&rgba, w, h, ExtendedColorType::Rgba8)
    } else {
        let rgb = image::DynamicImage::ImageRgba8(rgba).into_rgb8();
        codecs::jpeg::JpegEncoder::new_with_quality(&mut out, QUALITY).write_image(
            &rgb,
            w,
            h,
            ExtendedColorType::Rgb8,
        )
    };
    done.map_err(|_| images::unreadable())?;
    Ok((out, if clear { "png" } else { "jpg" }, w, h))
}
fn keep(state: &AppState, picture: Picture) -> Result<Value, AppError> {
    let rgba = match picture {
        Picture::Encoded(bytes) => images::decode(&bytes)?,
        Picture::Pixels(rgba) => rgba,
    };
    let (bytes, ext, width, height) = encoded(rgba)?;
    let found = pickerhub_images::analyze("board", &bytes, 6, &|| true)
        .map_err(|_| images::unreadable())?;
    let colors: Vec<Value> = found.metadata["colors"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| json!({"hex": c["hex"], "percent": c["percent"]}))
        .collect();
    let file = Pictures::new(state.folder())
        .add(&bytes, ext)
        .map_err(full)?;
    Ok(json!({"file": file, "width": width, "height": height, "colors": colors}))
}

/// Keeps a picture (the request's bytes) and says what a board needs to show it.
#[tauri::command]
pub async fn board_picture_add(
    state: State<'_, AppState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Value, AppError> {
    let bytes = crate::body::bytes(&request)?;
    images::check(&bytes)?;
    // One at a time: a dozen photos dropped together would each need the memory of a full picture.
    static ONE: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
    let _turn = ONE.acquire().await.map_err(|_| images::unreadable())?;
    let picture = Picture::Encoded(bytes.into_owned());
    tokio::task::block_in_place(|| keep(&state, picture))
}
/// The clipboard's picture, kept the same way, or handed back when only the web view can read it.
#[tauri::command]
pub async fn board_picture_paste(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Response, AppError> {
    let (name, picture) = tokio::task::block_in_place(|| images::clipboard(&app))?;
    if let Picture::Encoded(bytes) = &picture
        && let Some(reply) = images::foreign(&name, bytes)
    {
        return Ok(reply);
    }
    let kept = tokio::task::block_in_place(|| keep(&state, picture))?;
    Ok(images::respond(&kept, &[]))
}
#[tauri::command]
pub async fn board_picture(state: State<'_, AppState>, file: String) -> Result<Response, AppError> {
    Pictures::new(state.folder())
        .read(&file)
        .map(Response::new)
        .map_err(|e| {
            AppError::new("picture_missing", "الصورة غير موجودة على هذا الجهاز.").with_detail(e)
        })
}
/// What the pictures take, what they may, and what no board shows any more.
#[tauri::command]
pub fn board_usage(state: State<'_, AppState>) -> Value {
    let all = Pictures::new(state.folder());
    json!({"used": all.used(), "limit": MAX_FOLDER, "unused": all.unused(&shown(&state))})
}
/// Deletes the pictures no board shows, at the user's request. Returns the bytes freed.
#[tauri::command]
pub fn board_tidy(state: State<'_, AppState>) -> u64 {
    Pictures::new(state.folder()).tidy(&shown(&state), true)
}
/// At the start: marks what nobody shows, and deletes what was marked a month ago.
pub fn tidy(state: &AppState) {
    Pictures::new(state.folder()).tidy(&shown(state), false);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pictures_are_made_smaller_and_lose_their_data() {
        let large = RgbaImage::from_pixel(4000, 1000, image::Rgba([40, 86, 180, 255]));
        let (bytes, ext, w, h) = encoded(large).unwrap();
        assert_eq!((ext, w, h), ("jpg", 1600, 400));
        assert!(!bytes.windows(4).any(|w| w == b"Exif"));
        let clear = RgbaImage::from_pixel(20, 10, image::Rgba([40, 86, 180, 90]));
        let (_, ext, w, h) = encoded(clear).unwrap();
        assert_eq!((ext, w, h), ("png", 20, 10));
    }
}
