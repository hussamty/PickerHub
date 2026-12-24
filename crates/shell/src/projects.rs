//! Whole projects and whole libraries as files (`pickerhub_store::package`): out to a place the user chooses,
//! and in from one.
use crate::files::{self, ask_where, ask_which, last_part, unopened, unsaved};
use crate::images;
use crate::state::{AppError, AppState, Snapshot};
use pickerhub_store::boards::Pictures;
use pickerhub_store::package::{self, plain_name};
use pickerhub_store::{Backup, StoreError, atomic_write_with, projects};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, Write};
use std::path::Path;
use tauri::{AppHandle, State};

/// What went wrong with a file is not the library's trouble: the interface treats `io` as a library that could
/// not be saved.
fn of_file(e: StoreError, io: impl Fn(std::io::Error) -> AppError) -> AppError {
    match e {
        StoreError::Io(e) => io(e),
        e => e.into(),
    }
}
/// Some bytes as a picture this app can keep: the ending for its name, once it was really read.
fn picture(bytes: &[u8]) -> Option<&'static str> {
    let ext = match bytes {
        [0xff, 0xd8, ..] => "jpg",
        [0x89, b'P', b'N', b'G', ..] => "png",
        _ => return None,
    };
    images::check(bytes).ok()?;
    images::decode(bytes).ok()?;
    Some(ext)
}
fn write_zip(
    path: &Path,
    fill: impl FnOnce(&mut BufWriter<&mut File>) -> Result<(), StoreError>,
) -> Result<(), AppError> {
    atomic_write_with(path, |file| {
        let mut out = BufWriter::new(file);
        fill(&mut out)?;
        Ok(out.flush()?)
    })
    .map_err(|e| of_file(e, unsaved))
}

/// Saves a project as a ZIP. `pages` are files the interface wrote for it, as (path, text), and `places` says
/// where each moodboard picture goes, as (path, its name here).
#[tauri::command]
pub async fn project_export(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    pages: Vec<(String, String)>,
    places: Vec<(String, String)>,
) -> Result<Option<Value>, AppError> {
    let Some(path) = ask_where(&app, &format!("{}.zip", plain_name(&name)))? else {
        return Ok(None);
    };
    let w = state.workspace().clone();
    let pictures = Pictures::new(state.folder());
    let mut missing = 0;
    tokio::task::block_in_place(|| {
        write_zip(&path, |out| {
            missing = package::write_project(&w, &name, &pages, &places, &pictures, out)?;
            Ok(())
        })
    })?;
    Ok(Some(json!({"file": last_part(&path), "missing": missing})))
}

/// Adds a project from a file the user picks, and answers with the name it has here.
#[tauri::command]
pub async fn project_open(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Value>, AppError> {
    let title = if state.workspace().language == "ar" {
        "فتح مشروع"
    } else {
        "Open project"
    };
    let Some(path) = ask_which(&app, title, "", &["zip"])? else {
        return Ok(None);
    };
    let file = BufReader::new(File::open(path).map_err(unopened)?);
    tokio::task::block_in_place(|| {
        let mut project = package::open_project(file).map_err(|e| of_file(e, unopened))?;
        let folder = Pictures::new(state.folder());
        let missing = project.take_pictures(|bytes| {
            let Some(ext) = picture(&bytes) else {
                return Ok(None);
            };
            folder
                .add(&bytes, ext)
                .map(Some)
                .map_err(crate::boards::full)
        })?;
        let mut name = project.name;
        let snapshot = state.edit(Some("openProject"), |w| {
            name = projects::add(w, &name, project.contents)?;
            crate::edit::settle(w);
            Ok(())
        })?;
        Ok(Some(
            json!({"name": name, "missing": missing, "snapshot": snapshot}),
        ))
    })
}

/// The whole library: the JSON file backups always were or, when moodboards have pictures, a ZIP with both.
#[tauri::command]
pub async fn backup_export(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let text = state.export_backup()?;
    if package::pictures_in(&text).is_empty() {
        return files::save(&app, "PickerHub-backup.json", &text);
    }
    let Some(path) = ask_where(&app, "PickerHub-backup.zip")? else {
        return Ok(None);
    };
    let pictures = Pictures::new(state.folder());
    tokio::task::block_in_place(|| {
        write_zip(&path, |out| package::write_backup(&text, &pictures, out))
    })?;
    Ok(last_part(&path))
}
#[tauri::command]
pub async fn backup_restore(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Snapshot>, AppError> {
    let Some(path) = ask_which(&app, "نسخة PickerHub", "", &["json", "zip"])? else {
        return Ok(None);
    };
    let mut file = BufReader::new(File::open(path).map_err(unopened)?);
    let snapshot = tokio::task::block_in_place(|| -> Result<Snapshot, AppError> {
        let mut start = [0; 4];
        let zipped = file.read_exact(&mut start).is_ok() && start == *b"PK\x03\x04";
        file.rewind().map_err(unopened)?;
        if zipped {
            let mut backup = package::open_backup(file).map_err(|e| of_file(e, unopened))?;
            let parsed = Backup::parse(&backup.text)?;
            // The pictures first: a library that shows them only after they are here has none missing.
            backup.take_pictures(&Pictures::new(state.folder()), |b| picture(b).is_some());
            return state.restore(&parsed);
        }
        let mut text = String::new();
        file.take(package::MAX_JSON + 1)
            .read_to_string(&mut text)
            .map_err(|_| AppError::from(StoreError::invalid_backup()))?;
        if text.len() as u64 > package::MAX_JSON {
            return Err(AppError::new("too_large", "الملف أكبر من الحد المسموح."));
        }
        state.restore(&Backup::parse(&text)?)
    })?;
    crate::support::follow(snapshot.workspace.diagnostics_enabled, state.folder());
    Ok(Some(snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_real_pictures_are_kept() {
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(4, 4, image::Rgba([40, 86, 180, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        assert_eq!(picture(&png), Some("png"));
        assert_eq!(picture(&png[..png.len() / 2]), None, "cut short");
        assert_eq!(picture(b"\xff\xd8 not really"), None);
        assert_eq!(picture(b"<svg onload='x'/>"), None);
        assert_eq!(picture(b""), None);
    }
}
