//! Draws a line of text with one face exactly as asked: real shaping, no fallback, no invented
//! styles. A character the face cannot draw makes the face ineligible.
use crate::raster::{Mask, Raster};
use crate::text;
use harfrust::{Buffer, Direction, ShapeOptions, ShaperFont};
use skrifa::raw::model::glyph::outline::PathSink;
use skrifa::{DrawMemory, ScalerFont};
use skrifa::{GlyphId, Tag};
use std::collections::HashMap;
use std::sync::Arc;

pub use harfrust::Font;

/// Variation settings, `("wght", 640.0)`; tags the face lacks are ignored and values are clamped.
pub type Axes = Vec<([u8; 4], f32)>;

pub fn instance(font: &Font, axes: &[([u8; 4], f32)]) -> Font {
    if axes.is_empty() || font.axes().is_empty() {
        return font.default_instance();
    }
    font.instance_builder()
        .variations(axes.iter().map(|(tag, v)| (Tag::new(tag), *v)))
        .build()
}

/// The language a line was set in, as far as it changes the drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tongue {
    #[default]
    Unstated,
    Arabic,
}

/// A flattened glyph in font units, y up.
#[derive(Debug, Default)]
pub struct Path {
    edges: Vec<[f32; 4]>,
    bounds: Option<[f32; 4]>,
}

#[derive(Default)]
struct Flatten {
    path: Path,
    start: (f32, f32),
    at: (f32, f32),
    tolerance: f32,
}
impl Flatten {
    fn push(&mut self, x: f32, y: f32) {
        let (ax, ay) = self.at;
        self.path.edges.push([ax, ay, x, y]);
        self.at = (x, y);
        for (x, y) in [(ax, ay), (x, y)] {
            self.path.bounds = Some(match self.path.bounds {
                None => [x, y, x, y],
                Some([a, b, c, d]) => [a.min(x), b.min(y), c.max(x), d.max(y)],
            });
        }
    }
    fn steps(&self, bend: f32) -> usize {
        ((bend / self.tolerance).sqrt().ceil() as usize).clamp(1, 24)
    }
}
impl PathSink for Flatten {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        self.start = (x, y);
        self.at = (x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.push(x, y);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (ax, ay) = self.at;
        let bend = (ax - 2.0 * cx + x).hypot(ay - 2.0 * cy + y) / 4.0;
        let n = self.steps(bend);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            self.push(
                u * u * ax + 2.0 * u * t * cx + t * t * x,
                u * u * ay + 2.0 * u * t * cy + t * t * y,
            );
        }
    }
    fn curve_to(&mut self, bx: f32, by: f32, cx: f32, cy: f32, x: f32, y: f32) {
        let (ax, ay) = self.at;
        let bend = (ax - 2.0 * bx + cx)
            .hypot(ay - 2.0 * by + cy)
            .max((bx - 2.0 * cx + x).hypot(by - 2.0 * cy + y))
            * 0.75;
        let n = self.steps(bend);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.push(
                a * ax + b * bx + c * cx + d * x,
                a * ay + b * by + c * cy + d * y,
            );
        }
    }
    fn close(&mut self) {
        if self.at != self.start {
            let (x, y) = self.start;
            self.push(x, y);
        }
    }
}

/// One face at one place in its design space, with the outlines it has drawn so far.
pub struct Pen {
    font: Font,
    scaler: ScalerFont,
    paths: HashMap<u32, Arc<Path>>,
}
impl Pen {
    pub fn new(font: Font) -> Self {
        let scaler = ScalerFont::unhinted(font.clone(), None);
        Self {
            font,
            scaler,
            paths: HashMap::new(),
        }
    }
    pub fn font(&self) -> &Font {
        &self.font
    }
    fn path(&mut self, glyph: u32) -> Option<Arc<Path>> {
        if let Some(path) = self.paths.get(&glyph) {
            return Some(path.clone());
        }
        let mut sink = Flatten {
            tolerance: self.font.units_per_em() as f32 / 900.0,
            ..Flatten::default()
        };
        if let Some(outline) = self.scaler.outline(GlyphId::new(glyph)) {
            outline.draw(DrawMemory::Scratch, &mut sink).ok()?;
        }
        sink.close();
        let path = Arc::new(sink.path);
        self.paths.insert(glyph, path.clone());
        Some(path)
    }

    /// Shapes a cleaned line. `None` when any character has no glyph in this very face.
    pub fn line(&mut self, text: &str) -> Option<Line> {
        self.line_in(text, Tongue::Unstated)
    }
    /// The same, with the language the page declared: some Arabic fonts draw other letterforms.
    pub fn line_in(&mut self, text: &str, tongue: Tongue) -> Option<Line> {
        if text.is_empty() || text.chars().count() > text::MAX_CHARS {
            return None;
        }
        // Words are numbered in reading order; a glyph belongs to the word its cluster is in.
        let mut words = vec![0u16; text.len() + 1];
        let mut word = 0;
        for (i, ch) in text.char_indices() {
            if ch == ' ' {
                word += 1;
            }
            words[i] = word;
        }
        let mut line = Line {
            glyphs: Vec::new(),
            advance: 0.0,
            upem: self.font.units_per_em().max(16) as f32,
            bounds: [0.0; 4],
            words: Vec::new(),
            clusters: 0,
            trace: 0,
        };
        let mut order: Vec<u16> = Vec::new();
        for run in text::visual(text) {
            let mut buffer = Buffer::new();
            // Clusters stay byte offsets in the whole line, and joining sees across run edges.
            buffer.set_pre_context(&text[..run.start]);
            for (i, ch) in text[run.start..run.end].char_indices() {
                buffer.push(ch as u32, (run.start + i) as u32);
            }
            buffer.set_post_context(&text[run.end..]);
            buffer.set_direction(if run.rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            buffer.set_script(Some(match run.script {
                text::Script::Arabic => harfrust::Script::ARABIC,
                text::Script::Latin => harfrust::Script::LATIN,
            }));
            if run.script == text::Script::Arabic && tongue == Tongue::Arabic {
                buffer.set_language(harfrust::Language::new("ar"));
            }
            {
                let shaper = ShaperFont::new(&self.font);
                harfrust::shape(&shaper, &mut buffer, ShapeOptions::new()).ok()?;
            }
            let placed: Vec<_> = buffer
                .glyph_infos()
                .iter()
                .zip(buffer.glyph_positions())
                .map(|(i, p)| {
                    (
                        i.glyph_id,
                        i.cluster as usize,
                        [p.x_advance, p.x_offset, p.y_offset].map(|v| v as f32),
                    )
                })
                .collect();
            let mut previous = None;
            for (id, cluster, [advance, dx, dy]) in placed {
                line.trace = line.trace.wrapping_mul(0x100_0000_01b3).wrapping_add(
                    id as u64 ^ (((advance + dx * 3.0 + dy * 7.0) as i64 as u64) << 20),
                );
                let ch = text.get(cluster..)?.chars().next()?;
                if id == 0 && !text::invisible(ch) {
                    return None;
                }
                if previous.is_some_and(|p| p != cluster)
                    || (previous.is_none() && !line.glyphs.is_empty())
                {
                    line.clusters += 1;
                }
                previous = Some(cluster);
                let word = words[cluster];
                let path = self.path(id)?;
                if let Some([x0, y0, x1, y1]) = path.bounds {
                    let (x, y) = (line.advance + dx, dy);
                    let ink = [x0 + x, y0 + y, x1 + x, y1 + y];
                    let at = order.iter().position(|w| *w == word).unwrap_or_else(|| {
                        order.push(word);
                        line.words.push(Word {
                            ink,
                            first: line.clusters,
                            last: line.clusters,
                        });
                        order.len() - 1
                    });
                    line.words[at].add(ink, line.clusters);
                    line.glyphs.push(Glyph {
                        path,
                        x,
                        y,
                        cluster: line.clusters,
                        word: at as u16,
                    });
                }
                line.advance += advance;
            }
        }
        let first = line.words.first()?.ink;
        line.bounds = line.words.iter().fold(first, |a, w| union(a, w.ink));
        let [x0, y0, x1, y1] = line.bounds;
        (x1 > x0 && y1 > y0 && (x1 - x0 + y1 - y0).is_finite()).then_some(line)
    }
}

fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

struct Glyph {
    path: Arc<Path>,
    x: f32,
    y: f32,
    cluster: u32,
    word: u16,
}
/// A word's ink in font units and the clusters it spans, in visual order.
#[derive(Clone, Debug)]
pub struct Word {
    pub ink: [f32; 4],
    pub first: u32,
    pub last: u32,
}
impl Word {
    fn add(&mut self, ink: [f32; 4], cluster: u32) {
        self.ink = union(self.ink, ink);
        self.last = cluster;
    }
}

/// How a line is set on the page. Lengths are in font units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spacing {
    pub letters: f32,
    pub words: f32,
}

/// A shaped line, in font units with y up and the pen starting at 0.
pub struct Line {
    glyphs: Vec<Glyph>,
    pub advance: f32,
    pub upem: f32,
    /// Left, bottom, right, top of the ink.
    pub bounds: [f32; 4],
    /// Words with ink, left to right.
    pub words: Vec<Word>,
    /// How many letter gaps the line has.
    pub clusters: u32,
    /// Equal for two lines drawn by the same glyphs at the same places.
    pub trace: u64,
}
impl Line {
    pub fn width(&self) -> f32 {
        self.bounds[2] - self.bounds[0]
    }
    pub fn height(&self) -> f32 {
        self.bounds[3] - self.bounds[1]
    }
    fn shift(&self, cluster: u32, word: u16, spacing: Spacing) -> f32 {
        cluster as f32 * spacing.letters + word as f32 * spacing.words
    }
    /// The ink of a word once spacing is applied.
    pub fn word(&self, index: usize, spacing: Spacing) -> [f32; 4] {
        let w = &self.words[index];
        let [x0, y0, x1, y1] = w.ink;
        [
            x0 + self.shift(w.first, index as u16, spacing),
            y0,
            x1 + self.shift(w.last, index as u16, spacing),
            y1,
        ]
    }
    /// Draws the line, or one word of it, with font unit (`left`, `top`) at the image's corner.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        word: Option<usize>,
        spacing: Spacing,
        scale: f32,
        left: f32,
        top: f32,
        width: usize,
        height: usize,
    ) -> Mask {
        let mut raster = Raster::new(width, height);
        for g in &self.glyphs {
            if word.is_some_and(|w| w != g.word as usize) {
                continue;
            }
            let x = g.x + self.shift(g.cluster, g.word, spacing) - left;
            let y = top - g.y;
            for [x0, y0, x1, y1] in &g.path.edges {
                raster.edge(
                    (x0 + x) * scale,
                    (y - y0) * scale,
                    (x1 + x) * scale,
                    (y - y1) * scale,
                );
            }
        }
        raster.finish()
    }
}
