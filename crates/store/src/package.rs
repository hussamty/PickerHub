//! Projects and full backups as ZIP files.
//!
//! A project's ZIP has two readers. People and their programs find everything in formats they know, and an
//! `index.html` to look through it with. PickerHub finds `project.json` and makes the project again from it.
//! A backup's ZIP is the file backups always were, `backup.json`, with the moodboards' pictures beside it.
//!
//! What comes in may come from anyone: names and sizes in the archive are not believed, only the entries that
//! are asked for are read, and the contents pass the same checks as a library.
use crate::StoreError;
use crate::boards::{MAX_FOLDER, MAX_PICTURE, Pictures, is_file};
use crate::model::{SCHEMA_MANY_THEMES, Workspace, new_id};
use crate::projects::{self, Contents};
use crate::{export, theme_export};
use pickerhub::forge::MODES;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Seek, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const PROJECT: &str = "project.json";
const BACKUP: &str = "backup.json";
const MAX_ENTRIES: usize = 20_000;
/// A library of a few thousand colors is well under one megabyte; this leaves room and still ends.
pub const MAX_JSON: u64 = 64 << 20;
/// The palette formats in a project: the web, Adobe, GIMP and Inkscape, and anything that opens a picture.
const PALETTE: [&str; 4] = ["css", "ase", "gpl", "svg"];

fn not_a_project() -> StoreError {
    StoreError::invalid(
        "invalid_project",
        "ملف المشروع غير صالح. اختر ملف ZIP صدّرته من PickerHub.",
    )
}
fn newer_project() -> StoreError {
    StoreError::invalid(
        "newer_project",
        "ملف المشروع من إصدار أحدث من PickerHub. حدّث التطبيق أولاً.",
    )
}
fn io(e: zip::result::ZipError) -> StoreError {
    StoreError::Io(e.into())
}

/// A name every file system takes. The interface makes the same ones (ui/src/lib/ipc.ts, `fileName`).
pub fn plain_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .take(80)
        .collect();
    let name = name.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if name.is_empty() {
        "PickerHub".into()
    } else {
        name.into()
    }
}
/// A path that stays inside the folder the ZIP is opened in, with names every file system takes.
fn inside(path: &str) -> bool {
    path.len() <= 400
        && path.split('/').count() <= 4
        && path.split('/').all(|part| {
            let edge = |c: char| c == '.' || c.is_whitespace();
            !part.is_empty()
                && !part.starts_with(edge)
                && !part.ends_with(edge)
                && !part
                    .chars()
                    .any(|c| c.is_control() || "\\:*?\"<>|".contains(c))
        })
}

struct Writer<W: Write + Seek> {
    zip: ZipWriter<W>,
    /// Paths and names taken so far, in lower case: two that differ only in case are one file on Windows.
    taken: HashSet<String>,
}
impl<W: Write + Seek> Writer<W> {
    fn new(out: W) -> Self {
        Self {
            zip: ZipWriter::new(out),
            taken: HashSet::new(),
        }
    }
    fn put(&mut self, path: &str, bytes: &[u8]) -> Result<(), StoreError> {
        if !inside(path) || !self.taken.insert(path.to_lowercase()) {
            return Err(StoreError::invalid_library());
        }
        // Pictures are packed already.
        let picture = path.ends_with(".jpg") || path.ends_with(".png");
        let method = if picture {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        let options = SimpleFileOptions::default().compression_method(method);
        self.zip.start_file(path, options).map_err(io)?;
        self.zip.write_all(bytes)?;
        Ok(())
    }
    /// A name nothing in the folder has yet: "Brand", then "Brand 2".
    fn free(&mut self, folder: &str, name: &str) -> String {
        let name = plain_name(name);
        std::iter::once(name.clone())
            .chain((2..).map(|n| format!("{name} {n}")))
            .map(|n| format!("{folder}/{n}"))
            .find(|n| self.taken.insert(n.to_lowercase()))
            .expect("the numbers don't end")
    }
    fn done(self) -> Result<(), StoreError> {
        self.zip.finish().map_err(io)?.flush()?;
        Ok(())
    }
}

/// Writes a project. `pages` are files the interface made, as (path, text); `places` says where each picture
/// goes, as (path, the name it is kept under here). Returns how many pictures this device doesn't have.
pub fn write_project(
    w: &Workspace,
    name: &str,
    pages: &[(String, String)],
    places: &[(String, String)],
    pictures: &Pictures,
    out: impl Write + Seek,
) -> Result<usize, StoreError> {
    let c = projects::contents(w, name);
    if c.is_empty() {
        return Err(StoreError::invalid_library());
    }
    let mut zip = Writer::new(out);
    for (path, text) in pages {
        zip.put(path, text.as_bytes())?;
    }
    for p in c.palettes.iter().filter(|p| !p.colors.is_empty()) {
        let p = &export::in_language(p, &w.language);
        let path = zip.free("palettes", &p.name);
        for format in PALETTE {
            zip.put(
                &format!("{path}.{format}"),
                &export::palette_bytes(p, format)?,
            )?;
        }
    }
    let modes = MODES.map(String::from);
    for t in &c.themes {
        let path = zip.free("themes", &t.name);
        let fonts: &[_] = if t.typography.is_empty() {
            &[]
        } else {
            &[("flutter", "dart"), ("pubspec", "pubspec.yaml")]
        };
        let colors = [
            ("css", "css"),
            ("tailwind", "tailwind.css"),
            ("tokens", "tokens.json"),
        ];
        for (format, ext) in colors.iter().chain(fonts) {
            zip.put(
                &format!("{path}.{ext}"),
                theme_export::render(t, format, &modes)?.as_bytes(),
            )?;
        }
    }
    let shown: HashSet<&str> = c.boards.iter().flat_map(|b| b.files()).collect();
    let mut kept: BTreeMap<&str, &str> = BTreeMap::new();
    let mut missing = 0;
    for (path, file) in places {
        if !shown.contains(file.as_str()) || kept.contains_key(file.as_str()) {
            continue;
        }
        match pictures.read(file) {
            Ok(bytes) => {
                zip.put(path, &bytes)?;
                kept.insert(file, path);
            }
            Err(_) => missing += 1,
        }
    }
    let project = json!({
        "pickerhub": "project",
        "version": 1,
        "name": name,
        "palettes": c.palettes,
        "themes": c.themes,
        "gradients": c.gradients,
        "boards": c.boards,
        "pictures": kept,
    });
    let text = serde_json::to_string_pretty(&project).expect("a project serializes");
    zip.put(PROJECT, text.as_bytes())?;
    zip.done()?;
    Ok(missing)
}

fn read_entry<R: Read + Seek>(zip: &mut ZipArchive<R>, path: &str, limit: u64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    // What the archive says about an entry's size is not to be believed, so the reading itself stops.
    zip.by_name(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut out)
        .ok()?;
    (out.len() as u64 <= limit).then_some(out)
}
/// The archive, and the folder its file is in: a ZIP that was unpacked and packed again may have one more.
fn open_zip<R: Read + Seek>(
    file: R,
    main: &str,
    refused: impl Fn() -> StoreError,
) -> Result<(ZipArchive<R>, String), StoreError> {
    let zip = ZipArchive::new(file).map_err(|_| refused())?;
    if zip.len() > MAX_ENTRIES {
        return Err(refused());
    }
    let base = zip
        .file_names()
        .filter_map(|n| Some(n.ok()?.strip_suffix(main)?.to_string()))
        .filter(|b| b.is_empty() || (b.ends_with('/') && b.matches('/').count() == 1))
        .min_by_key(String::len)
        .ok_or_else(&refused)?;
    Ok((zip, base))
}

/// A project read from a file, before anything of it is in the library.
pub struct ProjectFile<R> {
    pub name: String,
    pub contents: Contents,
    zip: ZipArchive<R>,
    base: String,
    pictures: BTreeMap<String, String>,
}
pub fn open_project<R: Read + Seek>(file: R) -> Result<ProjectFile<R>, StoreError> {
    let (mut zip, base) = open_zip(file, PROJECT, not_a_project)?;
    let text =
        read_entry(&mut zip, &format!("{base}{PROJECT}"), MAX_JSON).ok_or_else(not_a_project)?;
    let root: Value = serde_json::from_slice(&text).map_err(|_| not_a_project())?;
    if root["pickerhub"] != "project" {
        return Err(not_a_project());
    }
    if root["version"].as_u64().is_none_or(|v| v > 1) {
        return Err(newer_project());
    }
    // The parts are read as a library's own, so they pass the same checks and are brought up to date the same way.
    let bare = root["palettes"].as_array().is_none_or(Vec::is_empty);
    let mut library = serde_json::to_value(Workspace::default()).expect("a library serializes");
    library["version"] = SCHEMA_MANY_THEMES.into();
    for part in ["palettes", "themes", "gradients", "boards"] {
        if !(bare && part == "palettes") {
            library[part] = root.get(part).cloned().unwrap_or_else(|| json!([]));
        }
    }
    let w = Workspace::parse(&library.to_string()).map_err(|e| match e {
        StoreError::NewerVersion => newer_project(),
        _ => not_a_project(),
    })?;
    let contents = Contents {
        palettes: if bare { Vec::new() } else { w.palettes },
        themes: w.themes,
        gradients: w.gradients,
        boards: w.boards,
    };
    if contents.is_empty() {
        return Err(not_a_project());
    }
    Ok(ProjectFile {
        name: root["name"].as_str().unwrap_or_default().to_string(),
        contents,
        zip,
        base,
        pictures: serde_json::from_value(root["pictures"].clone()).unwrap_or_default(),
    })
}
impl<R: Read + Seek> ProjectFile<R> {
    /// Gives each picture to `keep`, which stores it and answers with its name here, or with nothing for one
    /// that is no picture. Returns how many of those shown didn't make it.
    pub fn take_pictures<E>(
        &mut self,
        mut keep: impl FnMut(Vec<u8>) -> Result<Option<String>, E>,
    ) -> Result<usize, E> {
        let mut here: BTreeMap<String, Option<String>> = BTreeMap::new();
        for board in &mut self.contents.boards {
            for picture in board.items.iter_mut().filter_map(|i| i.picture.as_mut()) {
                let known = match here.get(&picture.file) {
                    Some(known) => known.clone(),
                    None => {
                        let bytes = self.pictures.get(&picture.file).and_then(|path| {
                            read_entry(
                                &mut self.zip,
                                &format!("{}{path}", self.base),
                                MAX_PICTURE as u64,
                            )
                        });
                        let name = match bytes {
                            Some(bytes) => keep(bytes)?,
                            None => None,
                        };
                        here.insert(picture.file.clone(), name.clone());
                        name
                    }
                };
                // One that is lost gets a name of its own too, or it could show another picture kept here.
                picture.file = known.unwrap_or_else(|| format!("{}.jpg", new_id()));
            }
        }
        Ok(here.values().filter(|name| name.is_none()).count())
    }
}

/// The pictures a library or a backup names, found in its text.
pub fn pictures_in(json: &str) -> HashSet<&str> {
    json.split('"').filter(|s| is_file(s)).collect()
}
/// A backup with its pictures. Those this device doesn't have are left out; the boards say so themselves.
pub fn write_backup(
    json: &str,
    pictures: &Pictures,
    out: impl Write + Seek,
) -> Result<(), StoreError> {
    let mut zip = Writer::new(out);
    zip.put(BACKUP, json.as_bytes())?;
    let mut files: Vec<&str> = pictures_in(json).into_iter().collect();
    files.sort_unstable();
    for file in files {
        if let Ok(bytes) = pictures.read(file) {
            zip.put(&format!("pictures/{file}"), &bytes)?;
        }
    }
    zip.done()
}
/// Reads a backup's ZIP: its text, and a way to bring its pictures here once the text was accepted.
pub struct BackupFile<R> {
    pub text: String,
    zip: ZipArchive<R>,
    base: String,
}
pub fn open_backup<R: Read + Seek>(file: R) -> Result<BackupFile<R>, StoreError> {
    let (mut zip, base) = open_zip(file, BACKUP, StoreError::invalid_backup)?;
    let bytes = read_entry(&mut zip, &format!("{base}{BACKUP}"), MAX_JSON)
        .ok_or_else(StoreError::invalid_backup)?;
    let text = String::from_utf8(bytes).map_err(|_| StoreError::invalid_backup())?;
    Ok(BackupFile { text, zip, base })
}
impl<R: Read + Seek> BackupFile<R> {
    /// Keeps the pictures the backup's boards show, under the names they are shown by. `good` says whether
    /// some bytes are a picture.
    pub fn take_pictures(&mut self, pictures: &Pictures, good: impl Fn(&[u8]) -> bool) {
        let mut room = MAX_FOLDER.saturating_sub(pictures.used());
        for file in pictures_in(&self.text) {
            if pictures.read(file).is_ok() {
                continue;
            }
            let path = format!("{}pictures/{file}", self.base);
            let Some(bytes) = read_entry(&mut self.zip, &path, MAX_PICTURE as u64) else {
                continue;
            };
            if bytes.len() as u64 <= room && good(&bytes) && pictures.put(file, &bytes).is_ok() {
                room -= bytes.len() as u64;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Gradient, Palette, Swatch};
    use crate::roles;
    use std::io::Cursor;
    const NOW: &str = "2027-01-02T03:04:05Z";

    /// One of everything in the project "Shop", with two pictures of which one is lost.
    fn library(pictures: &Pictures) -> (Workspace, String) {
        let mut w = Workspace::default();
        let palette = |name: &str| Palette {
            name: name.into(),
            colors: ["#1C63C7", "#E7B93F", "#F5F8FC"]
                .map(Swatch::from_hex)
                .into(),
            collection: "Shop".into(),
            ..Palette::default()
        };
        w.palettes.push(palette("Brand: day/night"));
        w.palettes.push(palette("brand: DAY/night"));
        let id = w.palettes[1].id.clone();
        roles::link(&mut w, &id, "t1", NOW).unwrap();
        roles::mirror(&mut w);
        w.gradients.push(Gradient {
            id: "g1".into(),
            ..Gradient::default()
        });
        projects::set(&mut w, "gradient", "g1", "Shop").unwrap();
        let file = pictures.add(b"\xff\xd8 waves", "jpg").unwrap();
        w.boards.push(
            serde_json::from_value(json!({
                "id": "b1", "name": "Ideas", "collection": "Shop",
                "items": [
                    {"id": "a", "kind": "picture", "size": "large", "picture": {"file": file, "width": 8, "height": 6}},
                    {"id": "b", "kind": "picture", "size": "small", "picture": {"file": file, "width": 8, "height": 6}},
                    {"id": "c", "kind": "picture", "size": "small", "picture": {"file": "0123456789abcdef0123456789abcdef.png", "width": 8, "height": 6}}
                ]
            }))
            .unwrap(),
        );
        w.validate().unwrap();
        (w, file)
    }
    fn names(bytes: &[u8]) -> Vec<String> {
        let zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
        names.sort();
        names
    }

    #[test]
    fn a_project_goes_out_whole_and_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let pictures = Pictures::new(dir.path());
        let (w, file) = library(&pictures);
        let mut out = Cursor::new(Vec::new());
        let pages = [("index.html".to_string(), "<h1>متجر</h1>".to_string())];
        let places = [
            ("moodboards/Ideas/01 أمواج.jpg".to_string(), file.clone()),
            (
                "moodboards/Ideas/02.png".to_string(),
                "0123456789abcdef0123456789abcdef.png".to_string(),
            ),
            // Not in this project: it isn't handed out, whoever asks.
            (
                "moodboards/Ideas/03.jpg".to_string(),
                "ffffffffffffffffffffffffffffffff.jpg".to_string(),
            ),
        ];
        let missing = write_project(&w, "Shop", &pages, &places, &pictures, &mut out).unwrap();
        assert_eq!(missing, 1);
        let bytes = out.into_inner();
        let all = names(&bytes);
        for name in [
            "index.html",
            "project.json",
            "moodboards/Ideas/01 أمواج.jpg",
            "palettes/Brand- day-night.ase",
            "palettes/brand- DAY-night 2.css",
            "themes/Brand- day-night.tailwind.css",
            "themes/Brand- day-night.tokens.json",
        ] {
            assert!(all.iter().any(|n| n == name), "{name} in {all:?}");
        }
        assert_eq!(all.len(), 1 + 1 + 1 + 2 * 4 + 3, "{all:?}");

        // Into another library, on a device without the pictures.
        let other = tempfile::tempdir().unwrap();
        let there = Pictures::new(other.path());
        let mut project = open_project(Cursor::new(&bytes)).unwrap();
        let lost = project
            .take_pictures(|bytes| there.add(&bytes, "jpg").map(Some))
            .unwrap();
        assert_eq!((project.name.as_str(), lost), ("Shop", 1));
        let mut new = Workspace::default();
        projects::add(&mut new, &project.name, project.contents).unwrap();
        roles::mirror(&mut new);
        new.validate().unwrap();
        let c = projects::contents(&new, "Shop");
        assert_eq!((c.palettes.len(), c.themes.len()), (2, 1));
        assert_eq!((c.gradients.len(), c.boards.len()), (1, 1));
        assert_eq!(
            roles::theme_id(&c.palettes[0]),
            Some(c.themes[0].id.as_str())
        );
        let shown: Vec<&str> = c.boards[0].files().collect();
        assert_eq!(shown[0], shown[1], "one picture shown twice is one file");
        assert_eq!(there.read(shown[0]).unwrap(), b"\xff\xd8 waves");
        assert!(there.read(shown[2]).is_err());
    }
    #[test]
    fn a_project_packed_again_in_a_folder_is_still_one() {
        let dir = tempfile::tempdir().unwrap();
        let pictures = Pictures::new(dir.path());
        let (w, file) = library(&pictures);
        let mut out = Cursor::new(Vec::new());
        let places = [("moodboards/1.jpg".to_string(), file)];
        write_project(&w, "Shop", &[], &places, &pictures, &mut out).unwrap();
        let mut from = ZipArchive::new(out).unwrap();
        let mut again = Writer::new(Cursor::new(Vec::new()));
        for i in 0..from.len() {
            let mut entry = from.by_index(i).unwrap();
            let name = format!("My shop/{}", entry.name().unwrap());
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            again.put(&name, &bytes).unwrap();
        }
        let mut project = open_project(again.zip.finish().unwrap()).unwrap();
        let lost = project
            .take_pictures(|_| Ok::<_, StoreError>(Some(format!("{}.jpg", new_id()))))
            .unwrap();
        assert_eq!(lost, 1);
    }
    #[test]
    fn what_is_no_project_is_refused() {
        let refused = |bytes: Vec<u8>| match open_project(Cursor::new(bytes)) {
            Ok(_) => panic!("accepted"),
            Err(e) => e.code(),
        };
        let zip = |name: &str, text: &str| {
            let mut z = Writer::new(Cursor::new(Vec::new()));
            z.put(name, text.as_bytes()).unwrap();
            z.zip.finish().unwrap().into_inner()
        };
        assert_eq!(refused(b"not a zip".to_vec()), "invalid_project");
        assert_eq!(refused(zip("notes.txt", "hello")), "invalid_project");
        assert_eq!(refused(zip(PROJECT, "{}")), "invalid_project");
        let project = |more: Value| {
            let mut v = json!({"pickerhub": "project", "version": 1, "name": "x"});
            v.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            zip(PROJECT, &v.to_string())
        };
        assert_eq!(refused(project(json!({}))), "invalid_project");
        assert_eq!(refused(project(json!({"version": 2}))), "newer_project");
        let palette = json!({"id": "p", "name": "P", "colors": [{"id": "c", "name": "n", "hex": "red"}], "collection": "", "roles": {}});
        assert_eq!(
            refused(project(json!({"palettes": [palette]}))),
            "invalid_project"
        );
        assert_eq!(
            refused(project(json!({"themes": [{"schema": 99}]}))),
            "newer_project"
        );
        for path in ["../up.txt", "/etc/x", "a//b", "a\\b", "c:x", "a/../b", ""] {
            assert!(!inside(path), "{path}");
        }
    }
    #[test]
    fn a_backup_brings_its_pictures() {
        let dir = tempfile::tempdir().unwrap();
        let pictures = Pictures::new(dir.path());
        let (w, file) = library(&pictures);
        let mut out = Cursor::new(Vec::new());
        write_backup(&w.to_json(), &pictures, &mut out).unwrap();
        assert_eq!(
            names(out.get_ref()),
            ["backup.json", &format!("pictures/{file}")]
        );
        let other = tempfile::tempdir().unwrap();
        let there = Pictures::new(other.path());
        let mut backup = open_backup(out).unwrap();
        assert_eq!(Workspace::parse(&backup.text).unwrap(), w);
        backup.take_pictures(&there, |_| false);
        assert_eq!(there.used(), 0, "what is no picture stays out");
        backup.take_pictures(&there, |b| b.starts_with(b"\xff\xd8"));
        assert_eq!(there.read(&file).unwrap(), b"\xff\xd8 waves");
    }
}
