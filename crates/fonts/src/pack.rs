//! Font packs: a zip of font files, their license texts and a manifest. A pack is untrusted input.
//! Its manifest only has to be consistent; what a file really is, and under which license, is
//! decided later by its digest.
use crate::catalog::{Family, sha256};
use crate::face::MAX_FILE;
use crate::index;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

pub const EXTENSION: &str = "phfonts";
const MAX_ENTRIES: usize = 4000;
const MAX_TOTAL: u64 = 600 * 1024 * 1024;
const MAX_TEXT: u64 = 2 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub format: u32,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub revision: String,
    pub families: Vec<Family>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Not a pack, or a version this app does not know.
    Format,
    /// Names, sizes or counts outside the limits.
    Limits,
    /// A file differs from what the manifest says, or is no font.
    Damaged,
    Disk,
    Stopped,
}

/// Plain names only: no folders beyond the two known ones, no drive letters, no tricks.
fn plain(name: &str, folder: &str) -> bool {
    name.strip_prefix(folder).is_some_and(|rest| {
        !rest.is_empty()
            && rest.len() <= 160
            && !rest.starts_with('.')
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.,+[]() ".contains(c))
    })
}
fn font_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    plain(name, "files/")
        && [".ttf", ".otf", ".ttc", ".otc"]
            .iter()
            .any(|e| lower.ends_with(e))
}
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !id.starts_with('-')
}

fn take(entry: impl Read, limit: u64) -> Result<Vec<u8>, Problem> {
    let mut out = Vec::new();
    // Reads past the declared size too: what an archive says about itself is not to be believed.
    entry
        .take(limit + 1)
        .read_to_end(&mut out)
        .map_err(|_| Problem::Damaged)?;
    if out.len() as u64 > limit {
        return Err(Problem::Limits);
    }
    Ok(out)
}

/// Unpacks into `packs/<id>` beside a possible older copy, which stays until the new one is whole.
pub fn import<R: Read + Seek>(
    reader: R,
    packs: &Path,
    stopped: &dyn Fn() -> bool,
    progress: &dyn Fn(usize, usize),
) -> Result<(Manifest, PathBuf), Problem> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|_| Problem::Format)?;
    if archive.len() > MAX_ENTRIES {
        return Err(Problem::Limits);
    }
    let mut names = HashSet::new();
    let mut total = 0u64;
    for i in 0..archive.len() {
        let entry = archive.by_index_raw(i).map_err(|_| Problem::Damaged)?;
        let name = entry.name().map_err(|_| Problem::Limits)?;
        let name = name.as_ref();
        let known = name == "manifest.json"
            || (plain(name, "licenses/") && name.ends_with(".txt"))
            || font_name(name);
        if !known
            || entry.is_dir()
            || entry.is_symlink()
            || !names.insert(name.to_ascii_lowercase())
        {
            return Err(Problem::Limits);
        }
        total = total.saturating_add(entry.size());
        if entry.size() > MAX_FILE || total > MAX_TOTAL {
            return Err(Problem::Limits);
        }
    }
    let manifest = {
        let entry = archive
            .by_name("manifest.json")
            .map_err(|_| Problem::Format)?;
        take(entry, MAX_TEXT)?
    };
    let parsed: Manifest = serde_json::from_slice(&manifest).map_err(|_| Problem::Format)?;
    if parsed.format != 1
        || !valid_id(&parsed.id)
        || parsed.title.chars().count() > 120
        || parsed.families.is_empty()
    {
        return Err(Problem::Format);
    }
    let work = packs.join(format!(".new-{}-{}", parsed.id, std::process::id()));
    let clean = Cleanup(work.clone());
    let _ = std::fs::remove_dir_all(&work);
    for folder in ["files", "licenses"] {
        std::fs::create_dir_all(work.join(folder)).map_err(|_| Problem::Disk)?;
    }
    let count: usize = parsed.families.iter().map(|f| f.files.len()).sum();
    let (mut done, mut unpacked) = (0, 0u64);
    for family in &parsed.families {
        if !plain(&family.license_file, "licenses/") {
            return Err(Problem::Format);
        }
        let text = take(
            archive
                .by_name(&family.license_file)
                .map_err(|_| Problem::Damaged)?,
            MAX_TEXT,
        )?;
        if sha256(&text) != family.license_sha256 {
            return Err(Problem::Damaged);
        }
        std::fs::write(work.join(&family.license_file), &text).map_err(|_| Problem::Disk)?;
        for asset in &family.files {
            if stopped() {
                return Err(Problem::Stopped);
            }
            if !font_name(&asset.file) {
                return Err(Problem::Format);
            }
            let data = take(
                archive.by_name(&asset.file).map_err(|_| Problem::Damaged)?,
                MAX_FILE,
            )?;
            unpacked += data.len() as u64;
            if unpacked > MAX_TOTAL {
                return Err(Problem::Limits);
            }
            if data.len() as u64 != asset.bytes
                || sha256(&data) != asset.sha256
                || index::faces(&data).is_empty()
            {
                return Err(Problem::Damaged);
            }
            std::fs::write(work.join(&asset.file), &data).map_err(|_| Problem::Disk)?;
            done += 1;
            progress(done, count);
        }
    }
    std::fs::write(work.join("manifest.json"), &manifest).map_err(|_| Problem::Disk)?;
    let home = packs.join(&parsed.id);
    let old = packs.join(format!(".old-{}-{}", parsed.id, std::process::id()));
    let _ = std::fs::remove_dir_all(&old);
    let had = home.exists();
    if had {
        std::fs::rename(&home, &old).map_err(|_| Problem::Disk)?;
    }
    if std::fs::rename(&work, &home).is_err() {
        if had {
            let _ = std::fs::rename(&old, &home);
        }
        return Err(Problem::Disk);
    }
    let _ = std::fs::remove_dir_all(&old);
    drop(clean);
    Ok((parsed, home))
}

/// A font and its license in one plain zip, the same bytes for the same files.
pub fn bundle(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, Problem> {
    use std::io::Write;
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, data) in files {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default())
            .map_err(|_| Problem::Disk)?;
        zip.write_all(data).map_err(|_| Problem::Disk)?;
    }
    zip.finish().map_err(|_| Problem::Disk)?;
    Ok(out.into_inner())
}

struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Removes what an interrupted import left behind.
pub fn sweep(packs: &Path) {
    for entry in std::fs::read_dir(packs).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(".new-") || name.starts_with(".old-") {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}
