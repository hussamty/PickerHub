//! From ink to text: several quick readings of one line, joined across scripts by where the words
//! stand. The matcher later settles close calls by drawing them.
use crate::ink::Ink;
use crate::raster::Mask;
use crate::text::{self, Script};
use pickerhub_ocr::{Error, Language, Layout, Recognizer};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Choice {
    #[default]
    Auto,
    English,
    Arabic,
    Mixed,
}

/// A stretch of one script and where it stands, as fractions of the ink's width.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub script: Script,
    pub text: String,
    pub from: f32,
    pub to: f32,
}

#[derive(Clone, Debug)]
pub struct Transcript {
    /// Logical order, as someone would type it.
    pub text: String,
    /// The recognizer's own 0 to 100. It says nothing about the font.
    pub confidence: f32,
    /// Runs from left to right.
    pub places: Vec<Place>,
}

#[derive(Clone, Debug)]
struct Seen {
    text: String,
    confidence: f32,
    from: f32,
    to: f32,
}

/// Holds the language data, and each recognizer from its first use until [`Reader::rest`].
pub struct Reader {
    english: Arc<[u8]>,
    arabic: Arc<[u8]>,
    open: [Option<Recognizer>; 2],
}

const LIMIT: Duration = Duration::from_secs(12);
/// Line sizes tried, as rows of ink and the paper left around them.
const SIZES: [(usize, usize); 3] = [(30, 2), (38, 4), (48, 2)];

impl Reader {
    pub fn new(english: Arc<[u8]>, arabic: Arc<[u8]>) -> Self {
        Self {
            english,
            arabic,
            open: [None, None],
        }
    }
    /// Frees the recognizers; the next reading loads them again.
    pub fn rest(&mut self) {
        self.open = [None, None];
    }
    fn recognizer(&mut self, script: Script) -> Result<&mut Recognizer, Error> {
        let (slot, language) = match script {
            Script::Latin => (0, Language::English),
            Script::Arabic => (1, Language::Arabic),
        };
        if self.open[slot].is_none() {
            self.open[slot] = Some(Recognizer::new(language, &self.english, &self.arabic)?);
        }
        self.open[slot].as_mut().ok_or(Error::Data)
    }

    fn look(
        &mut self,
        ink: &Ink,
        script: Script,
        size: (usize, usize),
        stop: &AtomicBool,
    ) -> Result<Vec<Seen>, Error> {
        let (gray, w, h) = ink.page(size.0, size.1);
        let words = self
            .recognizer(script)?
            .read(&gray, w, h, Layout::Raw, stop, LIMIT)?;
        let inner = (w - size.1 * 2).max(1) as f32;
        let at = |x: i32| ((x as f32 - size.1 as f32) / inner).clamp(0.0, 1.0);
        let mut seen: Vec<Seen> = words
            .into_iter()
            .map(|w| Seen {
                text: tidy(&w.text, script),
                confidence: w.confidence.clamp(0.0, 100.0),
                from: at(w.rect[0]),
                to: at(w.rect[2]),
            })
            .filter(|w| !w.text.is_empty())
            .collect();
        seen.sort_by(|a, b| a.from.total_cmp(&b.from));
        Ok(seen)
    }

    /// Readings worth checking against the pixels, the most trusted first, all different.
    pub fn read(
        &mut self,
        inks: &[Ink],
        choice: Choice,
        stop: &AtomicBool,
    ) -> Result<Vec<Transcript>, Error> {
        let mut out: Vec<Transcript> = Vec::new();
        let scripts: &[Script] = match choice {
            Choice::English => &[Script::Latin],
            Choice::Arabic => &[Script::Arabic],
            Choice::Auto | Choice::Mixed => &[Script::Latin, Script::Arabic],
        };
        for ink in inks.iter().take(2) {
            for (round, size) in SIZES.into_iter().enumerate() {
                let mut views = Vec::new();
                for script in scripts {
                    views.push((*script, self.look(ink, *script, size, stop)?));
                }
                let found = match views.as_slice() {
                    [(script, seen)] => whole(*script, seen),
                    [(_, latin), (_, arabic)] => {
                        merge(&ink.mask, latin, arabic, choice == Choice::Mixed)
                    }
                    _ => None,
                };
                if let Some(t) = found {
                    match out.iter_mut().find(|o| o.text == t.text) {
                        // Seen again at another size: a little more certain.
                        Some(same) => {
                            same.confidence = (same.confidence.max(t.confidence) + 2.0).min(100.0)
                        }
                        None => out.push(t),
                    }
                }
                // Two sizes that agree with high confidence settle it.
                if round == 1 && out.len() == 1 && out[0].confidence > 88.0 {
                    return Ok(out);
                }
            }
        }
        out.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
        out.truncate(4);
        Ok(out)
    }

    /// Boxes of likely text lines in a whole picture, each x, y, width, height.
    pub fn lines(
        &mut self,
        gray: &[u8],
        width: usize,
        height: usize,
        stop: &AtomicBool,
    ) -> Result<Vec<[i32; 4]>, Error> {
        let words = self
            .recognizer(Script::Latin)?
            .lines(gray, width, height, stop)?;
        Ok(words
            .into_iter()
            .map(|w| {
                [
                    w.rect[0],
                    w.rect[1],
                    w.rect[2] - w.rect[0],
                    w.rect[3] - w.rect[1],
                ]
            })
            .collect())
    }
}

/// Marks the recognizer adds around noise, and joined forms it should have spelled out.
fn tidy(word: &str, script: Script) -> String {
    let word: String = word
        .chars()
        .filter(|c| !text::invisible(*c) && !matches!(c, '|' | '_' | '~' | '\\'))
        .collect();
    let letters = word.chars().filter(|c| c.is_alphanumeric()).count();
    let keep = letters > 0 || word.chars().all(|c| "-–—&+.,!?؟،".contains(c));
    if !keep || (script == Script::Arabic && word.chars().all(|c| c.is_ascii_punctuation())) {
        return String::new();
    }
    word
}

fn weight(seen: &Seen) -> f32 {
    (seen.to - seen.from).max(0.004)
}
fn trust<'a>(seen: impl Iterator<Item = &'a Seen>) -> f32 {
    let (mut sum, mut all) = (0.0, 0.0);
    for s in seen {
        sum += s.confidence * weight(s);
        all += weight(s);
    }
    if all > 0.0 { sum / all } else { 0.0 }
}

/// Words left to right become logical text: Arabic runs are read from the right.
fn join(script: Script, seen: &[&Seen]) -> String {
    let words: Vec<&str> = match script {
        Script::Latin => seen.iter().map(|s| s.text.as_str()).collect(),
        Script::Arabic => seen.iter().rev().map(|s| s.text.as_str()).collect(),
    };
    text::clean(&words.join(" "))
}

fn whole(script: Script, seen: &[Seen]) -> Option<Transcript> {
    let all: Vec<&Seen> = seen.iter().collect();
    let text = join(script, &all);
    (!text.is_empty()).then(|| Transcript {
        confidence: trust(seen.iter()),
        places: vec![Place {
            script,
            text: text.clone(),
            from: 0.0,
            to: 1.0,
        }],
        text,
    })
}

/// Stretches of ink separated by gaps wide enough to be spaces, as fractions of the width.
pub fn cells(mask: &Mask) -> Vec<(f32, f32)> {
    let gap = (mask.height as f32 * 0.12).max(2.0) as usize;
    let used: Vec<bool> = (0..mask.width)
        .map(|x| (0..mask.height).any(|y| mask.at(x, y) > 0.3))
        .collect();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (x, on) in used.iter().enumerate() {
        if *on {
            match out.last_mut() {
                Some(last) if x - last.1 <= gap => last.1 = x + 1,
                _ => out.push((x, x + 1)),
            }
        }
    }
    let w = mask.width as f32;
    out.into_iter()
        .map(|(a, b)| (a as f32 / w, b as f32 / w))
        .collect()
}

/// Gives each stretch of ink to the language that read it better, with few changes of mind.
fn merge(mask: &Mask, latin: &[Seen], arabic: &[Seen], mixed: bool) -> Option<Transcript> {
    // A recognizer sure of itself in its own script counts; letters it made of the other's do not.
    let own = |seen: &Seen, script: Script| {
        let (mut mine, mut all) = (0, 0);
        for c in seen.text.chars().filter(|c| c.is_alphabetic()) {
            all += 1;
            mine += (Script::of(c) == Some(script)) as usize;
        }
        if all == 0 {
            0.6
        } else {
            mine as f32 / all as f32
        }
    };
    let cells = cells(mask);
    let score = |seen: &[Seen], script: Script, (a, b): (f32, f32)| {
        let (mut sum, mut cover) = (0.0, 0.0);
        for s in seen {
            let shared = (s.to.min(b) - s.from.max(a)).max(0.0);
            sum += shared * s.confidence * own(s, script);
            cover += shared;
        }
        if cover > 0.0 {
            sum / (b - a).max(cover)
        } else {
            0.0
        }
    };
    // Best assignment by dynamic programming; a change of script costs as much as a doubtful word.
    let switch = if mixed { 6.0 } else { 14.0 };
    let mut paths: [(f32, Vec<bool>); 2] = [(0.0, Vec::new()), (0.0, Vec::new())];
    for cell in &cells {
        let wide = (cell.1 - cell.0) * mask.width as f32 / mask.height as f32;
        let gains = [
            score(latin, Script::Latin, *cell) * wide,
            score(arabic, Script::Arabic, *cell) * wide,
        ];
        let step = |to: usize| {
            let stay = paths[to].0;
            let change = paths[1 - to].0 - switch;
            let (base, from) = if stay >= change {
                (stay, to)
            } else {
                (change, 1 - to)
            };
            let mut path = paths[from].1.clone();
            path.push(to == 1);
            (base + gains[to], path)
        };
        paths = [step(0), step(1)];
    }
    let best = if paths[1].0 > paths[0].0 {
        &paths[1].1
    } else {
        &paths[0].1
    };
    let mut runs: Vec<(bool, f32, f32)> = Vec::new();
    for (cell, is_arabic) in cells.iter().zip(best) {
        match runs.last_mut() {
            Some(last) if last.0 == *is_arabic => last.2 = cell.1,
            _ => runs.push((*is_arabic, cell.0, cell.1)),
        }
    }
    let mut places = Vec::new();
    let (mut sum, mut all) = (0.0, 0.0);
    for (is_arabic, from, to) in runs {
        let (seen, script) = if is_arabic {
            (arabic, Script::Arabic)
        } else {
            (latin, Script::Latin)
        };
        let inside: Vec<&Seen> = seen
            .iter()
            .filter(|s| {
                let middle = (s.from + s.to) / 2.0;
                middle >= from && middle <= to
            })
            .collect();
        let text = join(script, &inside);
        if text.is_empty() {
            continue;
        }
        sum += trust(inside.iter().copied()) * (to - from);
        all += to - from;
        places.push(Place {
            script,
            text,
            from,
            to,
        });
    }
    if places.is_empty() {
        return None;
    }
    let arabic_first = {
        let wide = |s: Script| {
            places
                .iter()
                .filter(|p| p.script == s)
                .map(|p| p.to - p.from)
                .sum::<f32>()
        };
        wide(Script::Arabic) > wide(Script::Latin)
    };
    let mut order: Vec<&str> = places.iter().map(|p| p.text.as_str()).collect();
    if arabic_first {
        order.reverse();
    }
    Some(Transcript {
        text: text::clean(&order.join(" ")),
        confidence: sum / all.max(1e-6),
        places,
    })
}
