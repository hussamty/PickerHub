//! Font Finder without a window: the catalog, the recognizer and the matcher behind a few calls
//! with plain data. The app runs it in a process of its own; tests and tools use it directly.
use crate::catalog::{self, Action, License, Status, Trusted, sha256};
use crate::engine::{Asked, Run, Shelf};
use crate::face::{Face, weight_name};
use crate::index::{Change, Index, Origin, Root, Shared, system_roots};
use crate::ink::{self, Ink};
use crate::matcher::{Fit, Match, Options, Target};
use crate::pack::{self, Problem};
use crate::page;
use crate::raster::Mask;
use crate::reader::{Choice, Place, Reader};
use crate::shape::{Axes, Font, Line, Pen, Spacing, Tongue, instance};
use crate::text::{self, Script};
use crate::verdict::{self, Identity, Nearness, Reason};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Font files kept in memory between requests.
const CACHE: usize = 96 * 1024 * 1024;
/// Crops whose ink is remembered, so that edited text is matched again without the picture.
const CROPS: usize = 6;
const SHOWN: usize = 5;
const FREE: usize = 3;
/// The largest preview drawn, in pixels.
const PREVIEW: usize = 4_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Failure {
    /// The bundled fonts or language data are missing or damaged.
    Resources,
    /// Nothing is known by that identifier (any more).
    Missing,
    Stopped,
    /// An argument is out of range.
    Request,
    Disk,
    /// The recognizer failed; the text can still be typed.
    Recognizer,
    PackFormat,
    PackLimits,
    PackDamaged,
    /// The chosen file or folder holds no usable font.
    NoFonts,
    /// The file's license does not allow what was asked, or was not verified.
    License,
}
impl From<Problem> for Failure {
    fn from(p: Problem) -> Self {
        match p {
            Problem::Format => Failure::PackFormat,
            Problem::Limits => Failure::PackLimits,
            Problem::Damaged => Failure::PackDamaged,
            Problem::Disk => Failure::Disk,
            Problem::Stopped => Failure::Stopped,
        }
    }
}
impl From<pickerhub_ocr::Error> for Failure {
    fn from(e: pickerhub_ocr::Error) -> Self {
        match e {
            pickerhub_ocr::Error::Data => Failure::Resources,
            pickerhub_ocr::Error::Stopped => Failure::Stopped,
            _ => Failure::Recognizer,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    Pack,
    Folder,
    File,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    id: String,
    kind: SourceKind,
    name: String,
    path: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub id: String,
    pub kind: SourceKind,
    pub name: String,
    pub faces: usize,
    /// The file or folder is not where it was.
    pub missing: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub families: usize,
    pub faces: usize,
    pub latin: usize,
    pub arabic: usize,
    pub bundled: usize,
    pub system: usize,
    pub sources: Vec<SourceInfo>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub crop: u64,
    #[serde(default)]
    pub choice: Choice,
    /// What the person typed; absent, the text is read from the picture.
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spot {
    /// Crop pixels per font unit.
    pub scale: f32,
    pub letters: f32,
    pub words: f32,
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub face_id: String,
    pub style: String,
    pub weight: f32,
    pub italic: bool,
    pub axes: BTreeMap<String, f32>,
    pub similarity: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub face_id: String,
    pub family: String,
    pub style: String,
    pub weight: f32,
    /// Weights that fit about as well: the uncertainty of the number above.
    pub weight_range: [f32; 2],
    pub width: f32,
    pub italic: bool,
    pub axes: BTreeMap<String, f32>,
    /// Drawn with the Arabic language forms of the font.
    pub arabic_forms: bool,
    pub origin: Origin,
    pub installed: bool,
    pub version: String,
    pub scripts: Vec<Script>,
    pub monospaced: bool,
    /// 0 to 1, for ordering only.
    pub similarity: f32,
    pub nearness: Nearness,
    /// Rough pixels per em in the picture, and letter spacing in thousandths of an em.
    pub size: f32,
    pub tracking: f32,
    /// Natural width and ink against the crop's, in percent.
    pub wider: f32,
    pub heavier: f32,
    /// Families drawn with the same letters in this script.
    pub kin: Vec<String>,
    pub license: License,
    pub place: Spot,
    pub variants: Vec<Variant>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunAnswer {
    pub script: Script,
    pub text: String,
    /// The run's ink in the crop: x, y, width, height.
    pub rect: [f32; 4],
    pub angle: f32,
    pub identity: Identity,
    pub reasons: Vec<Reason>,
    pub candidates: Vec<Candidate>,
    /// Open families that come nearest, whatever the original is.
    pub alternatives: Vec<Candidate>,
    /// Faces that could draw this text.
    pub able: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcription {
    pub text: String,
    /// `ocr` or `user`.
    pub origin: String,
    /// The recognizer's own 0 to 100, apart from any judgement about fonts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
    /// `lowConfidence` when the reading should be checked.
    pub warnings: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    /// `latin`, `arabic`, `mixed` or `unknown`.
    pub script: String,
    pub transcription: Transcription,
    pub runs: Vec<RunAnswer>,
    /// One family that covers and explains every run of a mixed line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combined: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Drawing {
    pub face_id: String,
    #[serde(default)]
    pub axes: BTreeMap<String, f32>,
    #[serde(default)]
    pub arabic_forms: bool,
    pub text: String,
    /// Draw over a crop of this size, where the match put the line.
    #[serde(default)]
    pub over: Option<(Spot, f32, f32)>,
    /// Pixels per crop pixel, or pixels per em without a crop.
    pub size: f32,
}
/// Coverage only: the page gives it a color.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Drawn {
    pub width: usize,
    pub height: usize,
    /// Rows from the top to the baseline.
    pub baseline: f32,
}

/// A portable reference to a face, as a theme stores it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wanted {
    pub family: String,
    pub weight: f32,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub index: u32,
}
/// A face as another device can name it. The license and the file's real name are given only when
/// the very file is in the reviewed catalog.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Portable {
    pub family: String,
    pub sha256: String,
    pub index: u32,
    pub generic: String,
    pub license: String,
    pub file: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundFace {
    pub face_id: String,
    pub family: String,
    pub style: String,
    pub axes: BTreeMap<String, f32>,
    /// The very file the theme was made with.
    pub exact: bool,
    pub scripts: Vec<Script>,
}

pub struct Saved {
    pub family: String,
    /// File names and contents, the license first.
    pub files: Vec<(String, Vec<u8>)>,
}

/// One face of one distinct file, however many copies of it exist.
struct Card {
    id: String,
    sha: String,
    path: PathBuf,
    face: Face,
    family: String,
    origin: Origin,
    installed: bool,
    bytes: u64,
}

struct Kept {
    sha: String,
    data: Arc<[u8]>,
    fonts: HashMap<u32, Font>,
    used: u64,
}
#[derive(Default)]
struct Cache {
    files: Vec<Kept>,
    clock: u64,
}

struct Crop {
    id: u64,
    inks: Vec<Ink>,
    /// The last reading's runs, which tell where a typed text divides.
    places: Vec<Place>,
}

pub struct Service {
    resources: PathBuf,
    home: PathBuf,
    system: Vec<Root>,
    trusted: Trusted,
    sources: Vec<Source>,
    index: Index,
    cards: Vec<Card>,
    targets: Vec<Target>,
    reader: Option<Reader>,
    cache: Mutex<Cache>,
    crops: VecDeque<Crop>,
    pub options: Options,
    pub fresh: bool,
}

type Progress<'a> = &'a (dyn Fn(usize, usize) + Sync);

impl Service {
    /// `resources` holds `fonts` and `ocr`; `home` is the folder this feature may write to.
    pub fn open(resources: &Path, home: &Path) -> Result<Service, Failure> {
        Self::open_with(resources, home, system_roots())
    }
    /// The same with other system font folders, for tests.
    pub fn open_with(resources: &Path, home: &Path, system: Vec<Root>) -> Result<Service, Failure> {
        let trusted = std::fs::read(resources.join("fonts/trusted.json"))
            .ok()
            .and_then(|d| Trusted::parse(&d))
            .ok_or(Failure::Resources)?;
        pack::sweep(&home.join("packs"));
        let sources = std::fs::read(home.join("sources.json"))
            .ok()
            .and_then(|d| serde_json::from_slice(&d).ok())
            .unwrap_or_default();
        let mut service = Service {
            resources: resources.into(),
            home: home.into(),
            system,
            trusted,
            sources,
            index: Index::load(&home.join("index.json")),
            cards: Vec::new(),
            targets: Vec::new(),
            reader: None,
            cache: Mutex::default(),
            crops: VecDeque::new(),
            options: Options::default(),
            fresh: false,
        };
        service.shelve();
        Ok(service)
    }

    fn roots(&self) -> Vec<Root> {
        let mut roots = vec![Root {
            origin: Origin::Bundled,
            path: self.resources.join("fonts/files"),
            source: String::new(),
        }];
        roots.extend(self.sources.iter().map(|s| Root {
            origin: if s.kind == SourceKind::Pack {
                Origin::Pack
            } else {
                Origin::Imported
            },
            path: if s.kind == SourceKind::Pack {
                s.path.join("files")
            } else {
                s.path.clone()
            },
            source: s.id.clone(),
        }));
        roots.extend(self.system.iter().cloned());
        roots
    }

    /// Looks for new, changed and removed fonts. `rebuild` forgets what was known first.
    pub fn refresh(
        &mut self,
        rebuild: bool,
        stop: &AtomicBool,
        progress: Progress,
    ) -> Result<Change, Failure> {
        if rebuild {
            self.index = Index::default();
        }
        let roots = self.roots();
        let journal = self.home.join("reading");
        let change = self
            .index
            .refresh(&roots, Some(&journal), self.options.workers, stop, progress)
            .ok_or(Failure::Stopped);
        let _ = std::fs::remove_file(&journal);
        let change = change?;
        if change.read + change.gone > 0 || !self.home.join("index.json").exists() || rebuild {
            // A read-only disk costs only the next start's time.
            let _ = self.index.save(&self.home.join("index.json"));
        }
        self.fresh = true;
        self.shelve();
        Ok(change)
    }

    fn shelve(&mut self) {
        let mut cards: Vec<Card> = Vec::new();
        let mut known: HashMap<(String, u32), usize> = HashMap::new();
        for file in &self.index.files {
            for face in &file.faces {
                if let Some(i) = known.get(&(file.sha256.clone(), face.index)) {
                    // The same file again: one card, with everywhere it was found.
                    cards[*i].installed |= file.origin == Origin::System;
                    continue;
                }
                known.insert((file.sha256.clone(), face.index), cards.len());
                let family = self
                    .trusted
                    .find(&file.sha256)
                    .map_or_else(|| face.family.clone(), |(f, _)| f.family.clone());
                cards.push(Card {
                    id: format!(
                        "{}-{}",
                        &file.sha256[..24.min(file.sha256.len())],
                        face.index
                    ),
                    sha: file.sha256.clone(),
                    path: file.path.clone(),
                    face: face.clone(),
                    family,
                    origin: file.origin,
                    installed: file.origin == Origin::System,
                    bytes: file.bytes,
                });
            }
        }
        let mut families: HashMap<String, u32> = HashMap::new();
        self.targets = cards
            .iter()
            .map(|c| {
                let next = families.len() as u32;
                Target {
                    family: *families.entry(catalog::key(&c.family)).or_insert(next),
                    weight: c.face.weight,
                    italic: c.face.italic,
                    axes: c.face.axes.clone(),
                }
            })
            .collect();
        self.cards = cards;
    }

    pub fn shown(&self) -> Shown {
        let count = |f: &dyn Fn(&Card) -> bool| self.cards.iter().filter(|c| f(c)).count();
        let families = |f: &dyn Fn(&Card) -> bool| {
            let mut ids: Vec<u32> = self
                .cards
                .iter()
                .zip(&self.targets)
                .filter(|(c, _)| f(c))
                .map(|(_, t)| t.family)
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids.len()
        };
        Shown {
            families: families(&|_| true),
            faces: self.cards.len(),
            latin: families(&|c| c.face.scripts.contains(&Script::Latin)),
            arabic: families(&|c| c.face.scripts.contains(&Script::Arabic)),
            bundled: count(&|c| c.origin == Origin::Bundled),
            system: count(&|c| c.installed),
            sources: self
                .sources
                .iter()
                .map(|s| SourceInfo {
                    id: s.id.clone(),
                    kind: s.kind,
                    name: s.name.clone(),
                    faces: self
                        .index
                        .files
                        .iter()
                        .filter(|f| f.source == s.id)
                        .map(|f| f.faces.len())
                        .sum(),
                    missing: !s.path.exists(),
                })
                .collect(),
        }
    }

    fn write_sources(&self) -> Result<(), Failure> {
        std::fs::create_dir_all(&self.home).map_err(|_| Failure::Disk)?;
        let next = self.home.join("sources.new");
        let data = serde_json::to_vec_pretty(&self.sources).map_err(|_| Failure::Disk)?;
        std::fs::write(&next, data)
            .and_then(|()| std::fs::rename(&next, self.home.join("sources.json")))
            .map_err(|_| Failure::Disk)
    }

    /// Adds a pack, a font file or a folder of fonts. Files and folders stay where they are.
    pub fn import(
        &mut self,
        path: &Path,
        stop: &AtomicBool,
        progress: Progress,
    ) -> Result<SourceInfo, Failure> {
        let named = |p: &Path| {
            p.file_name()
                .map(|n| {
                    n.to_string_lossy()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(80)
                        .collect::<String>()
                })
                .unwrap_or_default()
        };
        let info = std::fs::symlink_metadata(path).map_err(|_| Failure::Missing)?;
        let is_pack = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(pack::EXTENSION));
        let source = if info.is_file() && is_pack {
            let file = std::fs::File::open(path).map_err(|_| Failure::Disk)?;
            let packs = self.home.join("packs");
            std::fs::create_dir_all(&packs).map_err(|_| Failure::Disk)?;
            let stopped = || stop.load(Ordering::Relaxed);
            let (manifest, home) =
                pack::import(std::io::BufReader::new(file), &packs, &stopped, progress)?;
            Source {
                id: format!("pack-{}", manifest.id),
                kind: SourceKind::Pack,
                name: text::clean(&manifest.title),
                path: home,
            }
        } else if info.is_file() || info.is_dir() {
            let kind = if info.is_dir() {
                SourceKind::Folder
            } else {
                SourceKind::File
            };
            let mut probe = Index::default();
            let root = Root {
                origin: Origin::Imported,
                path: path.into(),
                source: String::new(),
            };
            probe
                .refresh(&[root], None, self.options.workers, stop, progress)
                .ok_or(Failure::Stopped)?;
            if probe.files.iter().all(|f| f.faces.is_empty()) {
                return Err(Failure::NoFonts);
            }
            Source {
                id: format!(
                    "local-{}",
                    &sha256(path.as_os_str().as_encoded_bytes())[..16]
                ),
                kind,
                name: named(path),
                path: path.into(),
            }
        } else {
            return Err(Failure::NoFonts);
        };
        let id = source.id.clone();
        self.sources.retain(|s| s.id != id);
        self.sources.push(source);
        self.write_sources()?;
        self.cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .files
            .clear();
        self.refresh(false, stop, &|_, _| {})?;
        self.shown()
            .sources
            .into_iter()
            .find(|s| s.id == id)
            .ok_or(Failure::Missing)
    }

    /// Forgets an imported source. A pack's own copy is deleted; files elsewhere are left alone.
    pub fn remove(&mut self, id: &str, stop: &AtomicBool) -> Result<(), Failure> {
        let at = self
            .sources
            .iter()
            .position(|s| s.id == id)
            .ok_or(Failure::Missing)?;
        let source = self.sources.remove(at);
        self.write_sources()?;
        if source.kind == SourceKind::Pack
            && source.path.parent() == Some(self.home.join("packs").as_path())
        {
            let _ = std::fs::remove_dir_all(&source.path);
        }
        self.refresh(false, stop, &|_, _| {})?;
        Ok(())
    }

    fn reader(&mut self) -> Result<&mut Reader, Failure> {
        if self.reader.is_none() {
            let read = |name: &str| {
                std::fs::read(self.resources.join("ocr").join(name))
                    .map(Arc::<[u8]>::from)
                    .map_err(|_| Failure::Resources)
            };
            self.reader = Some(Reader::new(
                read("eng.traineddata")?,
                read("ara.traineddata")?,
            ));
        }
        self.reader.as_mut().ok_or(Failure::Resources)
    }
    /// Lets go of everything that can be loaded again.
    pub fn rest(&mut self) {
        self.reader = None;
        self.cache = Mutex::default();
    }

    /// Text lines of a whole picture, as x, y, width, height in its own pixels.
    pub fn lines(
        &mut self,
        rgba: &[u8],
        width: usize,
        height: usize,
        stop: &AtomicBool,
    ) -> Result<Vec<[f32; 4]>, Failure> {
        Ok(page::lines(self.reader()?, rgba, width, height, stop)?)
    }
    /// Takes a crop's pixels and keeps only what its letters look like.
    pub fn crop(
        &mut self,
        id: u64,
        rgba: &[u8],
        width: usize,
        height: usize,
    ) -> Result<bool, Failure> {
        if width == 0
            || height == 0
            || width.saturating_mul(height) > ink::MAX_CROP
            || rgba.len() != width * height * 4
        {
            return Err(Failure::Request);
        }
        let inks = ink::read(rgba, width, height);
        let found = !inks.is_empty();
        self.crops.retain(|c| c.id != id);
        self.crops.push_back(Crop {
            id,
            inks,
            places: Vec::new(),
        });
        while self.crops.len() > CROPS {
            self.crops.pop_front();
        }
        Ok(found)
    }
    pub fn forget(&mut self, id: Option<u64>) {
        self.crops.retain(|c| id.is_some_and(|id| c.id != id));
    }

    fn font(&self, card: &Card) -> Option<Font> {
        {
            let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            cache.clock += 1;
            let now = cache.clock;
            if let Some(kept) = cache.files.iter_mut().find(|f| f.sha == card.sha) {
                kept.used = now;
                if let Some(font) = kept.fonts.get(&card.face.index) {
                    return Some(font.clone());
                }
                let font = Font::new(Shared(kept.data.clone()).blob(), card.face.index)?;
                kept.fonts.insert(card.face.index, font.clone());
                return Some(font);
            }
        }
        // Read outside the lock: the workers load different files at the same time.
        let data: Arc<[u8]> = std::fs::read(&card.path)
            .ok()
            .filter(|d| d.len() as u64 == card.bytes)?
            .into();
        let font = Font::new(Shared(data.clone()).blob(), card.face.index)?;
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let used = cache.clock;
        if data.len() < CACHE / 4 && !cache.files.iter().any(|f| f.sha == card.sha) {
            cache.files.push(Kept {
                sha: card.sha.clone(),
                data,
                fonts: HashMap::from([(card.face.index, font.clone())]),
                used,
            });
            let mut total: usize = cache.files.iter().map(|f| f.data.len()).sum();
            while total > CACHE {
                let oldest = cache
                    .files
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, f)| f.used)
                    .map(|(i, _)| i);
                let Some(oldest) = oldest else { break };
                total -= cache.files.swap_remove(oldest).data.len();
            }
        }
        Some(font)
    }

    pub fn answer(
        &mut self,
        question: &Question,
        stop: &AtomicBool,
        progress: Progress,
    ) -> Result<Answer, Failure> {
        let at = self
            .crops
            .iter()
            .position(|c| c.id == question.crop)
            .ok_or(Failure::Missing)?;
        let inks = self.crops[at].inks.clone();
        let typed = question
            .text
            .as_deref()
            .map(text::clean)
            .filter(|t| !t.is_empty());
        if typed
            .as_ref()
            .is_some_and(|t| t.chars().count() > text::MAX_CHARS)
        {
            return Err(Failure::Request);
        }
        let readings = match &typed {
            Some(_) => Vec::new(),
            None if inks.is_empty() => Vec::new(),
            None => self.reader()?.read(&inks, question.choice, stop)?,
        };
        let scripts = |i: usize| self.cards[i].face.scripts.as_slice();
        let load = |i: usize| self.font(&self.cards[i]);
        let shelf = Shelf {
            targets: &self.targets,
            scripts: &scripts,
            load: &load,
        };
        let asked = Asked {
            shelf: &shelf,
            options: Options {
                families: 24,
                ..self.options
            },
            stop,
            progress,
        };
        let (transcription, places, runs) = if let Some(text) = typed {
            let runs = asked.known(&inks, &text, &self.crops[at].places);
            let transcription = Transcription {
                text,
                origin: "user".into(),
                confidence: None,
                warnings: Vec::new(),
            };
            (transcription, None, runs)
        } else if let Some((i, runs)) = asked.read(&inks, &readings) {
            let reading = &readings[i];
            let transcription = Transcription {
                text: reading.text.clone(),
                origin: "ocr".into(),
                confidence: Some(reading.confidence),
                warnings: if reading.confidence < 80.0 {
                    vec!["lowConfidence".into()]
                } else {
                    Vec::new()
                },
            };
            (transcription, Some(reading.places.clone()), runs)
        } else {
            if stop.load(Ordering::Relaxed) {
                return Err(Failure::Stopped);
            }
            let transcription = Transcription {
                text: String::new(),
                origin: "ocr".into(),
                confidence: None,
                warnings: vec!["noText".into()],
            };
            return Ok(Answer {
                script: "unknown".into(),
                transcription,
                runs: Vec::new(),
                combined: None,
            });
        };
        if stop.load(Ordering::Relaxed) {
            return Err(Failure::Stopped);
        }
        let runs: Vec<RunAnswer> = runs.iter().map(|r| self.describe(r)).collect();
        let combined = self.combined(&runs);
        if let Some(places) = places {
            self.crops[at].places = places;
        }
        let mut seen: Vec<Script> = runs.iter().map(|r| r.script).collect();
        seen.sort();
        seen.dedup();
        Ok(Answer {
            script: match seen.as_slice() {
                [Script::Latin] => "latin",
                [Script::Arabic] => "arabic",
                [] => "unknown",
                _ => "mixed",
            }
            .into(),
            transcription,
            runs,
            combined,
        })
    }

    fn describe(&self, run: &Run) -> RunAnswer {
        let best = &run.ranking.best;
        let used = best
            .first()
            .and_then(|m| run.inks.get(m.ink))
            .or(run.inks.first());
        let script = if run.script == Script::Arabic {
            "arabic"
        } else {
            "latin"
        };
        let kin = best.first().map_or(&[][..], |m| {
            self.trusted.kin(&self.cards[m.target].sha, script)
        });
        let verdict = verdict::judge(
            run.script,
            &run.text,
            best,
            used,
            run.ranking.able,
            !kin.is_empty(),
        );
        let open = |m: &&Match| {
            self.trusted.license(&self.cards[m.target].sha).status == Status::VerifiedOpen
        };
        let first = best.first().map(|m| self.targets[m.target].family);
        RunAnswer {
            script: run.script,
            text: run.text.clone(),
            rect: used.map_or([0.0; 4], |i| i.rect),
            angle: used.map_or(0.0, |i| i.angle),
            identity: verdict.identity,
            reasons: verdict.reasons,
            candidates: best
                .iter()
                .take(SHOWN)
                .map(|m| self.candidate(run, m, script))
                .collect(),
            alternatives: best
                .iter()
                .filter(open)
                .filter(|m| {
                    // The original itself is no substitute, unless it was never established.
                    verdict.identity != Identity::Likely
                        || Some(self.targets[m.target].family) != first
                })
                .take(FREE)
                .map(|m| self.candidate(run, m, script))
                .collect(),
            able: run.ranking.able,
        }
    }

    fn axes(axes: &Axes) -> BTreeMap<String, f32> {
        axes.iter()
            .map(|(tag, v)| (String::from_utf8_lossy(tag).into_owned(), *v))
            .collect()
    }

    /// Weight, slant and the name of the style at a place in the design space.
    fn style(card: &Card, axes: &Axes) -> (f32, bool, String) {
        let at = |tag: &[u8; 4]| axes.iter().find(|a| &a.0 == tag).map(|a| a.1);
        let weight = at(b"wght").unwrap_or(card.face.weight);
        let italic = card.face.italic
            || at(b"slnt").is_some_and(|v| v < -1.0)
            || at(b"ital").is_some_and(|v| v > 0.5);
        let name = if card.face.axes.iter().any(|a| a.tag == "wght") {
            match (weight_name(weight), italic) {
                ("Regular", true) => "Italic".to_string(),
                (name, true) => format!("{name} Italic"),
                (name, false) => name.to_string(),
            }
        } else {
            card.face.style.clone()
        };
        (weight, italic, name)
    }

    fn candidate(&self, run: &Run, m: &Match, script: &str) -> Candidate {
        let card = &self.cards[m.target];
        let (weight, italic, style) = Self::style(card, &m.axes);
        let family = self.targets[m.target].family;
        let mut variants: Vec<Variant> = Vec::new();
        let mut range = [weight, weight];
        for other in run
            .ranking
            .close
            .iter()
            .filter(|o| self.targets[o.target].family == family)
        {
            let c = &self.cards[other.target];
            let (w, slanted, name) = Self::style(c, &other.axes);
            if m.score - other.score < 0.012 && slanted == italic {
                range = [range[0].min(w), range[1].max(w)];
            }
            if variants.len() < 6 && !variants.iter().any(|v| v.style == name) {
                variants.push(Variant {
                    face_id: c.id.clone(),
                    style: name,
                    weight: w,
                    italic: slanted,
                    axes: Self::axes(&other.axes),
                    similarity: other.score,
                });
            }
        }
        if let Some(axis) = card.face.axes.iter().find(|a| a.tag == "wght") {
            // A variable weight is an estimate; small or soft letters leave more room for doubt.
            let tall = run.inks.get(m.ink).map_or(20.0, |i| i.rect[3]);
            let slack = if tall >= 40.0 {
                30.0
            } else if tall >= 22.0 {
                50.0
            } else {
                90.0
            };
            range = [
                (weight - slack).max(axis.min).round(),
                (weight + slack).min(axis.max).round(),
            ];
        }
        Candidate {
            face_id: card.id.clone(),
            family: card.family.clone(),
            style,
            weight,
            weight_range: range,
            width: m
                .axes
                .iter()
                .find(|a| &a.0 == b"wdth")
                .map_or(card.face.width, |a| a.1),
            italic,
            axes: Self::axes(&m.axes),
            arabic_forms: m.tongue == Tongue::Arabic,
            origin: card.origin,
            installed: card.installed,
            version: card.face.version.clone(),
            scripts: card.face.scripts.clone(),
            monospaced: card.face.monospaced,
            similarity: m.score,
            nearness: verdict::nearness(run.script, m.score),
            size: m.size,
            tracking: m.tracking,
            wider: (m.wider * 1000.0).round() / 10.0,
            heavier: (m.heavier * 1000.0).round() / 10.0,
            kin: self.trusted.kin(&card.sha, script).to_vec(),
            license: self.trusted.license(&card.sha),
            place: Spot {
                scale: m.place.scale,
                letters: m.place.spacing.letters,
                words: m.place.spacing.words,
                x: m.place.x,
                y: m.place.y,
            },
            variants,
        }
    }

    /// A family that stands near the top for every run, when a line mixes scripts.
    fn combined(&self, runs: &[RunAnswer]) -> Option<String> {
        if runs.len() < 2 || runs.iter().all(|r| r.script == runs[0].script) {
            return None;
        }
        let near =
            |c: &Candidate| matches!(c.nearness, Nearness::NearlyIdentical | Nearness::VeryClose);
        runs[0]
            .candidates
            .iter()
            .filter(|c| near(c))
            .find(|c| {
                runs[1..].iter().all(|r| {
                    r.candidates
                        .iter()
                        .any(|o| near(o) && catalog::key(&o.family) == catalog::key(&c.family))
                })
            })
            .map(|c| c.family.clone())
    }

    fn card(&self, id: &str) -> Result<&Card, Failure> {
        self.cards
            .iter()
            .find(|c| c.id == id)
            .ok_or(Failure::Missing)
    }

    /// Draws text with one exact face, over a crop or on its own.
    pub fn draw(&self, drawing: &Drawing) -> Result<(Drawn, Vec<u8>), Failure> {
        let line = text::clean(&drawing.text);
        if line.is_empty()
            || line.chars().count() > text::MAX_CHARS
            || !(0.05..=600.0).contains(&drawing.size)
        {
            return Err(Failure::Request);
        }
        let card = self.card(&drawing.face_id)?;
        let font = self.font(card).ok_or(Failure::Missing)?;
        let axes: Axes = drawing
            .axes
            .iter()
            .filter_map(|(tag, v)| Some((tag.as_bytes().try_into().ok()?, *v)))
            .filter(|(_, v): &([u8; 4], f32)| v.is_finite())
            .take(16)
            .collect();
        let tongue = if drawing.arabic_forms {
            Tongue::Arabic
        } else {
            Tongue::Unstated
        };
        let shaped = Pen::new(instance(&font, &axes))
            .line_in(&line, tongue)
            .ok_or(Failure::NoFonts)?;
        let (mask, baseline) = match &drawing.over {
            Some((spot, width, height)) => over(&shaped, spot, *width, *height, drawing.size)?,
            None => alone(&shaped, drawing.size)?,
        };
        let drawn = Drawn {
            width: mask.width,
            height: mask.height,
            baseline,
        };
        Ok((drawn, mask.to_bytes()))
    }

    /// The exact file and its license text, for a verified open face only.
    pub fn save(&self, face: &str) -> Result<Saved, Failure> {
        let card = self.card(face)?;
        let (family, asset) = self.trusted.find(&card.sha).ok_or(Failure::License)?;
        let data = std::fs::read(&card.path).map_err(|_| Failure::Missing)?;
        // Read again and checked again: the file may have changed since it was indexed.
        if sha256(&data) != card.sha {
            return Err(Failure::Missing);
        }
        let license = std::fs::read(
            self.resources
                .join("fonts/licenses")
                .join(format!("{}.txt", family.id)),
        )
        .map_err(|_| Failure::Resources)?;
        if sha256(&license) != family.license_sha256 {
            return Err(Failure::Resources);
        }
        let name = asset
            .file
            .rsplit('/')
            .next()
            .unwrap_or("font.ttf")
            .to_string();
        let label = match family.license.as_str() {
            "OFL-1.1" => "OFL.txt",
            "Apache-2.0" => "LICENSE.txt",
            _ => "LICENCE.txt",
        };
        Ok(Saved {
            family: family.family.clone(),
            files: vec![(label.into(), license), (name, data)],
        })
    }
    /// The license text and copyright of a verified open face.
    pub fn license_text(&self, face: &str) -> Result<String, Failure> {
        let saved = self.save(face)?;
        String::from_utf8(saved.files.into_iter().next().ok_or(Failure::Resources)?.1)
            .map_err(|_| Failure::Resources)
    }
    pub fn link(&self, face: &str, action: Action) -> Result<String, Failure> {
        self.trusted
            .link(&self.card(face)?.sha, action)
            .ok_or(Failure::License)
    }
    /// What a theme needs to name this face elsewhere.
    pub fn portable(&self, face: &str) -> Result<Portable, Failure> {
        let card = self.card(face)?;
        let known = self.trusted.find(&card.sha);
        let generic = match known.map(|(f, _)| f.generic.as_str()) {
            Some(generic) if !generic.is_empty() => generic,
            _ if card.face.monospaced => "monospace",
            _ if card.face.serif => "serif",
            _ => "sans-serif",
        };
        Ok(Portable {
            family: card.family.clone(),
            sha256: card.sha.clone(),
            index: card.face.index,
            generic: generic.into(),
            license: known.map(|(f, _)| f.license.clone()).unwrap_or_default(),
            file: known
                .and_then(|(_, a)| a.file.rsplit('/').next())
                .unwrap_or_default()
                .to_string(),
        })
    }

    /// Finds a stored reference among the fonts at hand: the very file, or the family's nearest
    /// real style. `None` when the family is not here.
    pub fn find(&self, wanted: &Wanted) -> Option<FoundFace> {
        let key = catalog::key(&wanted.family);
        let of = |c: &&Card| catalog::key(&c.family) == key;
        let exact = self.cards.iter().filter(of).find(|c| {
            wanted.sha256.as_deref() == Some(c.sha.as_str()) && c.face.index == wanted.index
        });
        let near = || {
            self.cards.iter().filter(of).min_by(|a, b| {
                let gap = |c: &Card| {
                    let axis = c.face.axes.iter().find(|a| a.tag == "wght");
                    let weight = axis.map_or(c.face.weight, |a| wanted.weight.clamp(a.min, a.max));
                    (weight - wanted.weight).abs()
                        + if c.face.italic == wanted.italic {
                            0.0
                        } else {
                            1000.0
                        }
                };
                gap(a).total_cmp(&gap(b))
            })
        };
        let card = exact.or_else(near)?;
        let axes: Axes = card
            .face
            .axes
            .iter()
            .filter(|a| a.tag == "wght")
            .map(|a| (*b"wght", wanted.weight.clamp(a.min, a.max)))
            .collect();
        Some(FoundFace {
            face_id: card.id.clone(),
            family: card.family.clone(),
            style: Self::style(card, &axes).2,
            axes: Self::axes(&axes),
            exact: exact.is_some(),
            scripts: card.face.scripts.clone(),
        })
    }
}

fn over(
    line: &Line,
    spot: &Spot,
    width: f32,
    height: f32,
    zoom: f32,
) -> Result<(Mask, f32), Failure> {
    let (w, h) = ((width * zoom).round(), (height * zoom).round());
    if !(1.0..=16_000.0).contains(&w)
        || !(1.0..=16_000.0).contains(&h)
        || (w * h) as usize > PREVIEW
        || !(spot.scale > 0.0 && spot.scale.is_finite())
    {
        return Err(Failure::Request);
    }
    let fit = Fit {
        scale: spot.scale * zoom,
        spacing: Spacing {
            letters: spot.letters,
            words: spot.words,
        },
        x: spot.x * zoom,
        y: spot.y * zoom,
    };
    let top = line.bounds[3] + fit.y / fit.scale;
    let mask = line.draw(
        None,
        fit.spacing,
        fit.scale,
        line.bounds[0] - fit.x / fit.scale,
        top,
        w as usize,
        h as usize,
    );
    Ok((mask, top * fit.scale))
}
fn alone(line: &Line, size: f32) -> Result<(Mask, f32), Failure> {
    let scale = size / line.upem;
    let pad = 2.0;
    let (w, h) = (
        (line.width() * scale + pad * 2.0).ceil(),
        (line.height() * scale + pad * 2.0).ceil(),
    );
    if w > 16_000.0 || h > 16_000.0 || (w * h) as usize > PREVIEW {
        return Err(Failure::Request);
    }
    let top = line.bounds[3] + pad / scale;
    let mask = line.draw(
        None,
        Spacing::default(),
        scale,
        line.bounds[0] - pad / scale,
        top,
        w as usize,
        h as usize,
    );
    Ok((mask, top * scale))
}
