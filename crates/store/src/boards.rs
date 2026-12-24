//! Moodboards: pictures, colors, palettes, gradients and notes side by side. The library holds the boards;
//! the pictures themselves are files in a folder beside it, so the library stays small and quick to save.
//!
//! A picture nobody shows any more isn't deleted at once: undo may bring it back, and so may an older copy of
//! the library. It is marked, and goes a month later, or when the user asks for the space.
use crate::model::{Gradient, is_hex, is_name};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const MAX_BOARDS: usize = 64;
pub const MAX_ITEMS: usize = 200;
pub const MAX_NOTE: usize = 600;
/// What all pictures may take together, and one.
pub const MAX_FOLDER: u64 = 512 << 20;
pub const MAX_PICTURE: usize = 6 << 20;
/// How long a picture nobody shows is kept.
const KEPT: Duration = Duration::from_secs(30 * 86_400);
pub const SIZES: [&str; 4] = ["small", "wide", "tall", "large"];

/// A picture on a board: the name of its file and its size. Its own name and its colors are among the
/// fields kept as they are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub file: String,
    pub width: u32,
    pub height: u32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
/// One thing on a board. `kind` is `picture`, `color`, `palette`, `gradient` or `note`; a kind from a newer
/// version is kept and shown as something this one doesn't know.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub size: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gradient: Option<Gradient>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub name: String,
    /// The project it belongs to, by name, as a palette's.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub collection: String,
    pub items: Vec<Item>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A picture's file name is made here and never comes from outside: 32 hex digits and one of two endings.
pub fn is_file(name: &str) -> bool {
    name.split_once('.').is_some_and(|(id, ext)| {
        id.len() == 32
            && id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && matches!(ext, "jpg" | "png")
    })
}
fn id_ok(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
impl Item {
    fn valid(&self) -> bool {
        let whole = match self.kind.as_str() {
            "picture" => self.picture.is_some(),
            "color" => self.colors.len() == 1,
            "palette" => !self.colors.is_empty(),
            "gradient" => self.gradient.is_some(),
            _ => true,
        };
        whole
            && id_ok(&self.id)
            && SIZES.contains(&self.size.as_str())
            && self.colors.len() <= 64
            && self.colors.iter().all(|c| is_hex(c))
            && self.text.chars().count() <= MAX_NOTE
            && self
                .picture
                .as_ref()
                .is_none_or(|p| is_file(&p.file) && p.width > 0 && p.height > 0)
    }
}
impl Board {
    pub fn valid(&self) -> bool {
        id_ok(&self.id)
            && is_name(&self.name)
            && self.collection.encode_utf16().count() <= 100
            && self.items.len() <= MAX_ITEMS
            && self.items.iter().all(Item::valid)
            && self
                .items
                .iter()
                .map(|i| &i.id)
                .collect::<HashSet<_>>()
                .len()
                == self.items.len()
    }
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.items
            .iter()
            .filter_map(|i| i.picture.as_ref())
            .map(|p| p.file.as_str())
    }
}

/// The folder of the pictures, inside the library's.
#[derive(Clone, Debug)]
pub struct Pictures(PathBuf);
impl Pictures {
    pub fn new(library: &Path) -> Self {
        Self(library.join("pictures"))
    }
    pub fn path(&self, file: &str) -> Option<PathBuf> {
        is_file(file).then(|| self.0.join(file))
    }
    pub fn read(&self, file: &str) -> std::io::Result<Vec<u8>> {
        let path = self.path(file).ok_or(std::io::ErrorKind::InvalidInput)?;
        std::fs::read(path)
    }
    /// Keeps a picture under a new name, unless the folder would grow past its limit.
    pub fn add(&self, bytes: &[u8], ext: &str) -> std::io::Result<String> {
        if bytes.len() > MAX_PICTURE || self.used() + bytes.len() as u64 > MAX_FOLDER {
            return Err(std::io::ErrorKind::StorageFull.into());
        }
        let file = format!("{}.{ext}", uuid::Uuid::new_v4().simple());
        let path = self.path(&file).ok_or(std::io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(&self.0)?;
        crate::atomic_write(&path, bytes)?;
        Ok(file)
    }
    /// Keeps a picture under the name a restored library shows it by.
    pub fn put(&self, file: &str, bytes: &[u8]) -> std::io::Result<()> {
        let path = self.path(file).ok_or(std::io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(&self.0)?;
        crate::atomic_write(&path, bytes)
    }
    fn files(&self) -> Vec<(String, u64)> {
        let Ok(list) = std::fs::read_dir(&self.0) else {
            return Vec::new();
        };
        list.flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                is_file(&name).then_some((name, e.metadata().ok()?.len()))
            })
            .collect()
    }
    /// How many bytes the pictures take.
    pub fn used(&self) -> u64 {
        self.files().iter().map(|(_, size)| size).sum()
    }
    /// The bytes of pictures no board shows.
    pub fn unused(&self, shown: &HashSet<String>) -> u64 {
        let files = self.files();
        files
            .iter()
            .filter(|(f, _)| !shown.contains(f))
            .map(|(_, size)| size)
            .sum()
    }
    /// Marks the pictures nobody shows and deletes those marked a month ago, or all of them `now`. Returns the
    /// bytes freed.
    pub fn tidy(&self, shown: &HashSet<String>, now: bool) -> u64 {
        let mut freed = 0;
        for (file, size) in self.files() {
            let mark = self.0.join(format!("{file}.unused"));
            if shown.contains(&file) {
                let _ = std::fs::remove_file(mark);
                continue;
            }
            let since = std::fs::metadata(&mark).and_then(|m| m.modified()).ok();
            let old = since
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|d| d >= KEPT);
            if now || old {
                if std::fs::remove_file(self.0.join(&file)).is_ok() {
                    freed += size;
                }
                let _ = std::fs::remove_file(mark);
            } else if since.is_none() {
                let _ = std::fs::write(mark, b"");
            }
        }
        freed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn board() -> Board {
        serde_json::from_value(json!({
            "id": "b1", "name": "Spring shop", "collection": "Shop", "later": 1,
            "items": [
                {"id": "a", "kind": "picture", "size": "large", "picture": {"file": "0123456789abcdef0123456789abcdef.jpg", "width": 800, "height": 600, "name": "Waves"}},
                {"id": "b", "kind": "color", "size": "small", "colors": ["#2856B4"]},
                {"id": "c", "kind": "note", "size": "wide", "text": "ملاحظة"},
                {"id": "d", "kind": "hologram", "size": "small", "depth": 3}
            ]
        }))
        .unwrap()
    }
    #[test]
    fn a_board_keeps_what_it_does_not_know() {
        let b = board();
        assert!(b.valid());
        let text = serde_json::to_value(&b).unwrap();
        assert_eq!(text["later"], 1);
        assert_eq!(text["items"][3]["depth"], 3);
        assert_eq!(text["items"][0]["picture"]["name"], "Waves");
        assert_eq!(
            b.files().collect::<Vec<_>>(),
            ["0123456789abcdef0123456789abcdef.jpg"]
        );
    }
    #[test]
    fn bad_boards_are_refused() {
        let spoil = |f: &dyn Fn(&mut Board)| {
            let mut b = board();
            f(&mut b);
            !b.valid()
        };
        assert!(spoil(&|b| b.name = " ".into()));
        assert!(spoil(&|b| b.items[1].colors = vec!["blue".into()]));
        assert!(spoil(&|b| b.items[1].id = "a".into()));
        assert!(spoil(&|b| b.items[1].size = "huge".into()));
        assert!(spoil(&|b| b.items[0].picture = None));
        assert!(spoil(&|b| b.items[2].text = "x".repeat(MAX_NOTE + 1)));
        for file in [
            "../../etc/passwd",
            "0123456789abcdef0123456789abcdef.svg",
            "0123456789ABCDEF0123456789abcdef.jpg",
            "x.jpg",
            "",
        ] {
            assert!(
                spoil(&|b| b.items[0].picture.as_mut().unwrap().file = file.into()),
                "{file}"
            );
        }
    }
    #[test]
    fn pictures_stay_until_a_month_after_nobody_shows_them() {
        let dir = tempfile::tempdir().unwrap();
        let all = Pictures::new(dir.path());
        let (kept, left) = (
            all.add(b"one", "jpg").unwrap(),
            all.add(b"three", "png").unwrap(),
        );
        assert_eq!((all.used(), all.read(&kept).unwrap()), (8, b"one".to_vec()));
        let shown = HashSet::from([kept.clone()]);
        assert_eq!((all.unused(&shown), all.tidy(&shown, false)), (5, 0));
        assert!(all.read(&left).is_ok(), "marked, not deleted");
        // Shown again, by undo or an older library: the mark goes.
        all.tidy(&HashSet::from([kept.clone(), left.clone()]), false);
        assert!(!dir.path().join(format!("pictures/{left}.unused")).exists());
        // A month later.
        all.tidy(&shown, false);
        let mark = std::fs::File::options()
            .write(true)
            .open(dir.path().join(format!("pictures/{left}.unused")))
            .unwrap();
        mark.set_modified(SystemTime::now() - KEPT - Duration::from_secs(60))
            .unwrap();
        assert_eq!(all.tidy(&shown, false), 5);
        assert!(all.read(&left).is_err() && all.read(&kept).is_ok());
        assert_eq!(all.tidy(&HashSet::new(), true), 3);
        assert_eq!(all.used(), 0);
        assert!(all.read("../workspace.json").is_err());
        assert!(all.add(&vec![0; MAX_PICTURE + 1], "jpg").is_err());
    }
}
