//! The faces on this device: scanned on request, remembered in one small file, and never more
//! than a hint. Every record is checked against the file's size and date before it is reused.
use crate::catalog::sha256;
use crate::face::{self, Face, MAX_FACES, MAX_FILE};
use crate::shape::Font;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

/// Raised whenever the records or how they are read change; an older index is rebuilt.
const VERSION: u32 = 2;
const MAX_FILES: usize = 20_000;
const MAX_DEPTH: usize = 12;

/// Where a file was found, the most dependable first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    Bundled,
    Pack,
    Imported,
    System,
}

/// A place to look: a folder, or one file.
#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    pub origin: Origin,
    pub path: PathBuf,
    /// The imported source it belongs to, empty for the bundled and system fonts.
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct File {
    pub path: PathBuf,
    pub origin: Origin,
    pub source: String,
    pub bytes: u64,
    /// Milliseconds since 1970.
    pub modified: u64,
    pub sha256: String,
    /// Empty when the file holds nothing usable: it is not read again until it changes.
    pub faces: Vec<Face>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Index {
    version: u32,
    pub files: Vec<File>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub read: usize,
    pub kept: usize,
    pub gone: usize,
}

fn is_font(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["ttf", "otf", "ttc", "otc"].contains(&e.to_ascii_lowercase().as_str()))
}

/// Font files under a root. System folders may use links, as distributions do; a folder someone
/// imports may not lead anywhere else.
fn walk(root: &Root, stop: &AtomicBool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let links = root.origin == Origin::System;
    let mut seen = HashSet::new();
    let mut pending = vec![(root.path.clone(), 0)];
    while let Some((path, depth)) = pending.pop() {
        if out.len() >= MAX_FILES || stop.load(Ordering::Relaxed) {
            break;
        }
        let Ok(info) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        let info = if info.is_symlink() {
            if !links {
                continue;
            }
            match std::fs::metadata(&path) {
                Ok(info) => info,
                Err(_) => continue,
            }
        } else {
            info
        };
        if info.is_file() {
            if is_font(&path) {
                out.push(path);
            }
        } else if info.is_dir() && depth < MAX_DEPTH {
            // A link back up would otherwise go round for ever.
            if links && !std::fs::canonicalize(&path).is_ok_and(|real| seen.insert(real)) {
                continue;
            }
            if let Ok(entries) = std::fs::read_dir(&path) {
                pending.extend(
                    entries
                        .flatten()
                        .take(MAX_FILES)
                        .map(|e| (e.path(), depth + 1)),
                );
            }
        }
    }
    out.sort();
    out
}

/// What a journal left behind by a crash says was open at the time.
fn suspects(journal: &Path) -> HashSet<String> {
    let text = std::fs::read(journal).unwrap_or_default();
    let mut open = HashSet::new();
    for line in String::from_utf8_lossy(&text).lines() {
        if let Some(path) = line.strip_prefix('+') {
            open.insert(path.to_string());
        } else if let Some(path) = line.strip_prefix('-') {
            open.remove(path);
        }
    }
    open
}

/// Size and modification time, for files small enough to read.
fn stamp(path: &Path) -> Option<(u64, u64)> {
    let info = std::fs::metadata(path).ok()?;
    let modified = info.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    (info.is_file() && info.len() <= MAX_FILE && info.len() > 64)
        .then_some((info.len(), modified.as_millis() as u64))
}

/// The usable faces of a font file.
pub fn faces(data: &[u8]) -> Vec<Face> {
    let count = face::count(data).unwrap_or(0).min(MAX_FACES);
    if count == 0 {
        return Vec::new();
    }
    let shared: std::sync::Arc<[u8]> = data.into();
    (0..count)
        .filter_map(|i| face::read(&Font::new(Shared(shared.clone()).blob(), i)?, i))
        .collect()
}

/// One copy of a file's bytes behind every face made from it.
pub struct Shared(pub std::sync::Arc<[u8]>);
impl AsRef<[u8]> for Shared {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
impl Shared {
    pub fn blob(self) -> skrifa::raw::model::Blob {
        skrifa::raw::model::Blob::Shared(std::sync::Arc::new(self))
    }
}

impl Index {
    /// The last good index, or an empty one when it is missing, damaged or from another version.
    pub fn load(path: &Path) -> Index {
        std::fs::read(path)
            .ok()
            .and_then(|data| serde_json::from_slice::<Index>(&data).ok())
            .filter(|i| i.version == VERSION)
            .unwrap_or_default()
    }
    /// Replaces the file in one step, so an interruption leaves the previous index.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let next = path.with_extension("new");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&next, serde_json::to_vec(self)?)?;
        std::fs::rename(&next, path)
    }
    /// Brings the records up to date with `roots`. Unchanged files are not opened.
    pub fn refresh(
        &mut self,
        roots: &[Root],
        journal: Option<&Path>,
        workers: usize,
        stop: &AtomicBool,
        progress: &(dyn Fn(usize, usize) + Sync),
    ) -> Option<Change> {
        let known: HashMap<&Path, &File> =
            self.files.iter().map(|f| (f.path.as_path(), f)).collect();
        let mut jobs: Vec<(PathBuf, &Root)> = Vec::new();
        let mut taken = HashSet::new();
        for root in roots {
            for path in walk(root, stop) {
                if taken.insert(path.clone()) {
                    jobs.push((path, root));
                }
            }
        }
        // Files being read when a previous run died are noted as unusable, not tried for ever.
        let suspects = journal.map(suspects).unwrap_or_default();
        let journal = journal.and_then(|p| {
            std::fs::create_dir_all(p.parent()?).ok()?;
            std::fs::File::create(p).ok().map(Mutex::new)
        });
        let note = |sign: char, path: &Path| {
            if let Some(file) = &journal {
                use std::io::Write;
                let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
                let _ = writeln!(file, "{sign}{}", path.display());
            }
        };
        let next = AtomicUsize::new(0);
        let done = AtomicUsize::new(0);
        let read = AtomicUsize::new(0);
        let out: Mutex<Vec<File>> = Mutex::new(Vec::with_capacity(jobs.len()));
        std::thread::scope(|scope| {
            for _ in 0..workers.clamp(1, 8) {
                scope.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((path, root)) = jobs.get(i) else {
                            break;
                        };
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        if let Some((bytes, modified)) = stamp(path) {
                            let same = known
                                .get(path.as_path())
                                .filter(|f| f.bytes == bytes && f.modified == modified);
                            let record = match same {
                                Some(f) => Some(File {
                                    origin: root.origin,
                                    source: root.source.clone(),
                                    ..(*f).clone()
                                }),
                                None => std::fs::read(path).ok().map(|data| {
                                    read.fetch_add(1, Ordering::Relaxed);
                                    let faces = if suspects.contains(&path.display().to_string()) {
                                        Vec::new()
                                    } else {
                                        note('+', path);
                                        let faces = faces(&data);
                                        note('-', path);
                                        faces
                                    };
                                    File {
                                        path: path.clone(),
                                        origin: root.origin,
                                        source: root.source.clone(),
                                        bytes,
                                        modified,
                                        sha256: sha256(&data),
                                        faces,
                                    }
                                }),
                            };
                            if let Some(record) = record {
                                out.lock().unwrap_or_else(|e| e.into_inner()).push(record);
                            }
                        }
                        progress(done.fetch_add(1, Ordering::Relaxed) + 1, jobs.len());
                    }
                });
            }
        });
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let mut files = out.into_inner().unwrap_or_else(|e| e.into_inner());
        files.sort_by(|a, b| (a.origin, &a.path).cmp(&(b.origin, &b.path)));
        let read = read.into_inner();
        let kept = files.len() - read;
        let now: HashSet<&Path> = files.iter().map(|f| f.path.as_path()).collect();
        let gone = known.keys().filter(|p| !now.contains(*p)).count();
        self.version = VERSION;
        self.files = files;
        Some(Change { read, kept, gone })
    }
}

/// Where the operating system keeps fonts, its own and the user's.
pub fn system_roots() -> Vec<Root> {
    let mut paths: Vec<PathBuf> = Vec::new();
    let home =
        std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    if cfg!(windows) {
        let windows = std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        paths.push(windows.join("Fonts"));
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            paths.push(PathBuf::from(local).join(r"Microsoft\Windows\Fonts"));
        }
    } else if cfg!(target_os = "macos") {
        paths.extend(["/System/Library/Fonts", "/Library/Fonts"].map(PathBuf::from));
        paths.extend(home.map(|h| h.join("Library/Fonts")));
    } else {
        let data = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
        let data = if data.is_empty() {
            "/usr/local/share:/usr/share".into()
        } else {
            data
        };
        paths.extend(
            data.split(':')
                .filter(|p| p.starts_with('/'))
                .map(|p| Path::new(p).join("fonts")),
        );
        // A Flatpak or Snap session may list only its own folders.
        paths.push("/usr/share/fonts".into());
        paths.push("/usr/local/share/fonts".into());
        let user = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        paths.extend(
            user.or_else(|| home.as_ref().map(|h| h.join(".local/share")))
                .map(|p| p.join("fonts")),
        );
        paths.extend(home.map(|h| h.join(".fonts")));
    }
    let mut seen = HashSet::new();
    paths
        .into_iter()
        .filter(|p| {
            p.is_dir() && seen.insert(std::fs::canonicalize(p).unwrap_or_else(|_| p.clone()))
        })
        .map(|path| Root {
            origin: Origin::System,
            path,
            source: String::new(),
        })
        .collect()
}
