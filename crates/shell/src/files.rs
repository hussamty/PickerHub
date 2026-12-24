//! Files. On a desktop every read and write goes through a system dialog the user answers. On a phone the
//! interface has a file picker of its own and hands what was picked over here, and what is written goes to a
//! folder from which it is shared with another app.
use crate::state::AppError;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// QA builds take what a system dialog would return from the environment, since a script cannot
/// work one: `PICKERHUB_CHOOSE` names a file or folder, `PICKERHUB_SAVES` a folder to save into.
#[cfg(feature = "qa")]
fn preset(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(Into::into)
}
#[cfg(not(feature = "qa"))]
fn preset(_name: &str) -> Option<PathBuf> {
    None
}
/// The file named in the file `PICKERHUB_CHOOSE` points to, so that a test can change its mind.
pub fn chosen() -> Option<PathBuf> {
    let list = std::fs::read_to_string(preset("PICKERHUB_CHOOSE")?).ok()?;
    Some(list.trim().into())
}
pub fn saves() -> Option<PathBuf> {
    preset("PICKERHUB_SAVES")
}
/// Whether a QA test is running, which must not open the tester's browser.
pub fn testing() -> bool {
    preset("PICKERHUB_SAVES").is_some()
}

/// What only the phone companion manages: its files on their way in and out, in the app's cache.
pub struct Phone {
    folder: PathBuf,
    offered: Mutex<Option<PathBuf>>,
}
impl Phone {
    /// Starts empty: what an earlier run left behind was shared or opened then.
    pub fn new(cache: &Path) -> Self {
        let folder = cache.join("files");
        let _ = std::fs::remove_dir_all(&folder);
        Self {
            folder,
            offered: Mutex::default(),
        }
    }
    /// Where a file of this name is written before it is shared. Each kind of file replaces the last one.
    pub fn out(&self, name: &str) -> std::io::Result<PathBuf> {
        let folder = self.folder.join("out");
        std::fs::create_dir_all(&folder)?;
        Ok(folder.join(pickerhub_store::package::plain_name(name)))
    }
    /// Keeps a file the user picked for the command that will read it.
    pub fn offer(&self, name: &str, bytes: &[u8]) -> std::io::Result<()> {
        let folder = self.folder.join("in");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder)?;
        let path = folder.join(pickerhub_store::package::plain_name(name));
        std::fs::write(&path, bytes)?;
        *self.offered.lock().unwrap() = Some(path);
        Ok(())
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod dialogs {
    use super::*;
    use tauri_plugin_dialog::{DialogExt, FilePath};

    fn path(
        answer: Option<FilePath>,
        code: &str,
        message: &str,
    ) -> Result<Option<PathBuf>, AppError> {
        answer
            .map(|p| p.into_path().map_err(|_| AppError::new(code, message)))
            .transpose()
    }
    pub fn save(app: &AppHandle, name: &str) -> Result<Option<PathBuf>, AppError> {
        let ext = name.rsplit('.').next().unwrap_or("txt");
        let answer = app
            .dialog()
            .file()
            .set_file_name(name)
            .add_filter(ext.to_uppercase(), &[ext])
            .blocking_save_file();
        path(answer, "save_failed", "تعذّر حفظ الملف")
    }
    pub fn open(
        app: &AppHandle,
        title: &str,
        kinds: &str,
        exts: &[&str],
    ) -> Result<Option<PathBuf>, AppError> {
        let mut dialog = app.dialog().file().add_filter(kinds, exts);
        if !title.is_empty() {
            dialog = dialog.set_title(title);
        }
        path(dialog.blocking_pick_file(), "open_failed", "تعذّر فتح الملف")
    }
}
/// A phone always manages `Phone`, so nothing is ever asked here.
#[cfg(any(target_os = "android", target_os = "ios"))]
mod dialogs {
    use super::*;
    pub fn save(_: &AppHandle, _: &str) -> Result<Option<PathBuf>, AppError> {
        Ok(None)
    }
    pub fn open(_: &AppHandle, _: &str, _: &str, _: &[&str]) -> Result<Option<PathBuf>, AppError> {
        Ok(None)
    }
}

/// Where to save a file of this name: the user's answer, or nothing when they changed their mind.
pub fn ask_where(app: &AppHandle, name: &str) -> Result<Option<PathBuf>, AppError> {
    if let Some(folder) = saves() {
        return Ok(Some(folder.join(name)));
    }
    if let Some(phone) = app.try_state::<Phone>() {
        return phone.out(name).map(Some).map_err(unsaved);
    }
    dialogs::save(app, name)
}
/// The file the user picks, of one of these kinds, which `kinds` names for people.
pub fn ask_which(
    app: &AppHandle,
    title: &str,
    kinds: &str,
    exts: &[&str],
) -> Result<Option<PathBuf>, AppError> {
    if let Some(path) = chosen() {
        return Ok(Some(path));
    }
    if let Some(phone) = app.try_state::<Phone>() {
        return Ok(phone.offered.lock().unwrap().take());
    }
    dialogs::open(app, title, kinds, exts)
}

pub fn unsaved(e: impl std::fmt::Display) -> AppError {
    AppError::new("save_failed", "تعذّر حفظ الملف").with_detail(e)
}
pub fn unopened(e: impl std::fmt::Display) -> AppError {
    AppError::new("open_failed", "تعذّر فتح الملف").with_detail(e)
}
pub fn last_part(path: &Path) -> Option<String> {
    path.file_name().map(|n| n.to_string_lossy().into_owned())
}
/// Asks where, and writes the file there.
pub fn save(
    app: &AppHandle,
    name: &str,
    bytes: impl AsRef<[u8]>,
) -> Result<Option<String>, AppError> {
    let Some(path) = ask_where(app, name)? else {
        return Ok(None);
    };
    pickerhub_store::atomic_write(&path, bytes.as_ref()).map_err(unsaved)?;
    Ok(last_part(&path))
}
/// Asks which, and reads that file unless it is larger than `max`.
pub fn open(
    app: &AppHandle,
    title: &str,
    exts: &[&str],
    max: u64,
) -> Result<Option<(String, Vec<u8>)>, AppError> {
    let Some(path) = ask_which(app, title, "", exts)? else {
        return Ok(None);
    };
    let size = std::fs::metadata(&path)
        .map(|m| m.len())
        .unwrap_or(u64::MAX);
    if size > max {
        return Err(AppError::new("too_large", "الملف أكبر من الحد المسموح."));
    }
    let bytes = std::fs::read(&path).map_err(unopened)?;
    Ok(Some((last_part(&path).unwrap_or_default(), bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_phones_files_stay_in_its_folder_and_are_read_once() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Phone::new(dir.path());
        phone.offer("../../لوحة: يوم.json", b"{}").unwrap();
        let path = phone.offered.lock().unwrap().take().unwrap();
        assert!(path.starts_with(dir.path().join("files/in")), "{path:?}");
        assert_eq!(std::fs::read(&path).unwrap(), b"{}");
        assert!(phone.offered.lock().unwrap().is_none());
        assert!(phone.out("/etc/x").unwrap().starts_with(dir.path()));
        phone.offer("b.png", b"x").unwrap();
        assert!(!path.exists(), "the one before is gone");
        Phone::new(dir.path());
        assert!(!dir.path().join("files").exists());
    }
}
