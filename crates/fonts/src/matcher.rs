//! Which faces could have drawn this line. Every candidate is shaped with the exact text, drawn at
//! the size the pixels ask for and compared with them; nothing is judged by its name.
//!
//! Two passes: every face at a small size, then the best of them closely, word by word, with
//! variable axes refined inside their real ranges.
use crate::face::Axis;
use crate::ink::Ink;
use crate::raster::{self, Mask};
use crate::shape::{Axes, Font, Line, Pen, Spacing, Tongue, instance};
use crate::text::Script;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Rows of ink in the first pass, and at most in the second.
const COARSE: f32 = 36.0;
const FINE: f32 = 64.0;
/// Paper kept around the letters while comparing.
const PAD: usize = 6;
/// The longest line compared, in multiples of its height.
const LONGEST: f32 = 60.0;

/// A face the caller can load. `family` groups the faces that share one.
#[derive(Clone, Debug)]
pub struct Target {
    pub family: u32,
    pub weight: f32,
    pub italic: bool,
    pub axes: Vec<Axis>,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Threads used, the caller's included.
    pub workers: usize,
    /// Faces compared closely.
    pub finalists: usize,
    /// Families returned.
    pub families: usize,
    /// Compare every face closely: the slow reference the fast path is measured against.
    pub exhaustive: bool,
}
impl Default for Options {
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        Self {
            // Half the machine at most: the picker and the rest of the desktop stay responsive.
            workers: (cores / 2).clamp(1, 6),
            finalists: 40,
            families: 12,
            exhaustive: false,
        }
    }
}

/// How the line sits on the ink: the size, the spacing in font units, and the ink's top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Pixels per font unit.
    pub scale: f32,
    pub spacing: Spacing,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug)]
pub struct Match {
    pub target: usize,
    pub axes: Axes,
    pub tongue: Tongue,
    /// 0 to 1: how much of the ink the face explains. A measurement, not a probability.
    pub score: f32,
    /// The worst word's own score.
    pub weakest: f32,
    /// Pixels per em in the crop's own pixels.
    pub size: f32,
    /// Letter spacing in thousandths of an em.
    pub tracking: f32,
    /// Which reading of the crop it was compared with.
    pub ink: usize,
    /// Where to draw it over the crop.
    pub place: Fit,
    /// The line's natural width against the crop's, 0 when equal: how text would reflow.
    pub wider: f32,
    /// Its ink against the crop's, 0 when equal.
    pub heavier: f32,
}

#[derive(Debug, Default)]
pub struct Ranking {
    /// The best face of each family, best first.
    pub best: Vec<Match>,
    /// Faces able to draw the text.
    pub able: usize,
    /// Every closely compared face, for the weights of a family.
    pub close: Vec<Match>,
    pub cancelled: bool,
}

/// The line's ink at a working size.
struct Sample {
    mask: Mask,
    soft: Mask,
    sum: f32,
    /// Left, top, right, bottom of the ink.
    rect: [f32; 4],
    /// Working pixels per crop pixel.
    zoom: f32,
    blur: f32,
}

/// Where the ink begins and ends, to a fraction of a pixel.
fn edges(mask: &Mask) -> Option<[f32; 4]> {
    let [x0, y0, x1, y1] = mask.bounds(0.2)?;
    let column = |x: usize| (y0..y1).map(|y| mask.at(x, y)).fold(0.0, f32::max);
    let row = |y: usize| mask.row(y)[x0..x1].iter().copied().fold(0.0, f32::max);
    Some([
        x0 as f32 + 1.0 - column(x0),
        y0 as f32 + 1.0 - row(y0),
        x1 as f32 - 1.0 + column(x1 - 1),
        y1 as f32 - 1.0 + row(y1 - 1),
    ])
}

impl Sample {
    fn new(ink: &Ink, rows: f32, softness: f32, base: f32) -> Option<Sample> {
        let source = &ink.mask;
        let [x0, y0, x1, y1] = edges(source)?;
        let k = rows / (y1 - y0).max(1.0);
        let (w, h) = (
            ((source.width as f32 * k).round() as usize).max(4),
            ((source.height as f32 * k).round() as usize).max(4),
        );
        let small = source.resize(w, h);
        let (kx, ky) = (
            w as f32 / source.width as f32,
            h as f32 / source.height as f32,
        );
        let mut mask = Mask::new(w + PAD * 2, h + PAD * 2);
        for y in 0..h {
            let at = (y + PAD) * mask.width + PAD;
            mask.data[at..at + w].copy_from_slice(small.row(y));
        }
        let zoom = k * ink.scale;
        // Text already soft in the picture softens the candidates by as much.
        let own = (softness * zoom).max(0.0);
        let soft = mask.blur(base);
        Some(Sample {
            sum: soft.sum(),
            rect: [
                x0 * kx + PAD as f32,
                y0 * ky + PAD as f32,
                x1 * kx + PAD as f32,
                y1 * ky + PAD as f32,
            ],
            mask,
            soft,
            zoom,
            blur: (base * base + own * own).sqrt(),
        })
    }
    fn width(&self) -> f32 {
        self.rect[2] - self.rect[0]
    }
    fn height(&self) -> f32 {
        self.rect[3] - self.rect[1]
    }
}

/// Twice the shared ink over all the ink: 1 when the two are identical.
fn overlap(a: &Mask, b: &Mask, dx: isize, dy: isize, sum: f32) -> f32 {
    let mut shared = 0.0;
    let (w, h) = (a.width as isize, a.height as isize);
    let (x0, x1) = (dx.max(0), (b.width as isize + dx).min(w));
    if x1 <= x0 {
        return 0.0;
    }
    for y in dy.max(0)..(b.height as isize + dy).min(h) {
        let p = &a.data[(y * w + x0) as usize..(y * w + x1) as usize];
        let from = (y - dy) * b.width as isize + x0 - dx;
        let q = &b.data[from as usize..(from + x1 - x0) as usize];
        shared += raster::shared(p, q);
    }
    2.0 * shared / sum.max(1e-6)
}

/// The settings worth trying for a line's size and spacing.
fn fits(line: &Line, sample: &Sample, script: Script) -> Vec<Fit> {
    let (w, h) = (line.width(), line.height());
    let place = |scale: f32, spacing: Spacing| Fit {
        scale,
        spacing,
        x: sample.rect[0],
        y: sample.rect[1],
    };
    let tight = sample.width() / w;
    let tall = sample.height() / h;
    let mut out = vec![place(tight, Spacing::default())];
    let off = (tight / tall).ln();
    if off.abs() > 0.012 && off.abs() < 0.7 {
        let spare = sample.width() / tall - w;
        // Set wider or tighter: letters in Latin, spaces in either script.
        let gaps = line.clusters as f32;
        if script == Script::Latin && gaps > 0.0 && (spare / gaps / line.upem).abs() < 0.3 {
            out.push(place(
                tall,
                Spacing {
                    letters: spare / gaps,
                    words: 0.0,
                },
            ));
        }
        let spaces = line.words.len() as f32 - 1.0;
        if spaces > 0.0 && (-0.12..0.8).contains(&(spare / spaces / line.upem)) {
            out.push(place(
                tall,
                Spacing {
                    letters: 0.0,
                    words: spare / spaces,
                },
            ));
        }
    }
    out
}

fn paint(line: &Line, fit: &Fit, sample: &Sample) -> Mask {
    line.draw(
        None,
        fit.spacing,
        fit.scale,
        line.bounds[0] - fit.x / fit.scale,
        line.bounds[3] + fit.y / fit.scale,
        sample.mask.width,
        sample.mask.height,
    )
}

/// The best small shift of the whole line, and its score.
fn settle(line: &Line, fit: Fit, sample: &Sample, reach: isize) -> (f32, Fit) {
    let drawn = paint(line, &fit, sample).blur(sample.blur);
    let sum = drawn.sum() + sample.sum;
    let mut best = (overlap(&sample.soft, &drawn, 0, 0, sum), 0, 0);
    // A walk rather than a grid: the ink boxes already agree to a pixel or so.
    for _ in 0..reach {
        let (_, cx, cy) = best;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let s = overlap(&sample.soft, &drawn, cx + dx, cy + dy, sum);
            if s > best.0 {
                best = (s, cx + dx, cy + dy);
            }
        }
        if (best.1, best.2) == (cx, cy) {
            break;
        }
    }
    (
        best.0,
        Fit {
            x: fit.x + best.1 as f32,
            y: fit.y + best.2 as f32,
            ..fit
        },
    )
}

/// Resizes about the ink's left edge, giving the change in width to the spacing in use.
fn rescale(line: &Line, fit: &Fit, factor: f32, sample: &Sample) -> Fit {
    let scale = fit.scale * factor;
    let mut out = Fit { scale, ..*fit };
    let spare = sample.width() / scale - line.width();
    if fit.spacing.letters != 0.0 && line.clusters > 0 {
        out.spacing.letters = spare / line.clusters as f32;
    } else if fit.spacing.words != 0.0 && line.words.len() > 1 {
        out.spacing.words = spare / (line.words.len() - 1) as f32;
    }
    out.y = fit.y + line.height() * (fit.scale - scale) / 2.0;
    out
}

fn improve(line: &Line, start: (f32, Fit), sample: &Sample) -> (f32, Fit) {
    let mut best = start;
    for step in [0.02, 0.01, 0.005] {
        for factor in [1.0 + step, 1.0 - step] {
            let tried = settle(line, rescale(line, &best.1, factor, sample), sample, 2);
            if tried.0 > best.0 {
                best = tried;
                break;
            }
        }
    }
    best
}

/// Each word on its own, allowed to slide a little: layout engines round word positions, and one
/// misread word must not hide how well the others agree.
fn words(line: &Line, fit: &Fit, sample: &Sample) -> (f32, f32) {
    let (mut total, mut weight, mut weakest) = (0.0, 0.0, 1.0f32);
    let slack = (sample.zoom * 1.2).ceil().clamp(2.0, 6.0) as isize;
    let left = line.bounds[0] - fit.x / fit.scale;
    let top = line.bounds[3] + fit.y / fit.scale;
    for i in 0..line.words.len() {
        let [x0, y0, x1, y1] = line.word(i, fit.spacing);
        let margin = slack as f32 + 3.0;
        let ax = ((x0 - left) * fit.scale - margin).floor().max(0.0);
        let ay = ((top - y1) * fit.scale - margin).floor().max(0.0);
        let w = (((x1 - left) * fit.scale + margin).ceil() - ax).max(1.0) as usize;
        let h = (((top - y0) * fit.scale + margin).ceil() - ay).max(1.0) as usize;
        let w = w.min(sample.mask.width.saturating_sub(ax as usize));
        let h = h.min(sample.mask.height.saturating_sub(ay as usize));
        if w < 2 || h < 2 {
            return (0.0, 0.0);
        }
        let draw = |dx: f32, dy: f32| {
            line.draw(
                Some(i),
                fit.spacing,
                fit.scale,
                left + (ax - dx) / fit.scale,
                top - (ay - dy) / fit.scale,
                w,
                h,
            )
            .blur(sample.blur)
        };
        let drawn = draw(0.0, 0.0);
        let ink = drawn.sum();
        // The ink this word answers for: its own box, halfway into the gaps beside it.
        let half = |a: f32, b: f32| ((a + b) / 2.0 - left) * fit.scale;
        let from = if i == 0 {
            0.0
        } else {
            half(line.word(i - 1, fit.spacing)[2], x0)
        };
        let to = if i + 1 == line.words.len() {
            f32::MAX
        } else {
            half(x1, line.word(i + 1, fit.spacing)[0])
        };
        let a = (from.max(ax) - ax) as usize;
        let b = (to.min(ax + w as f32) - ax).max(0.0) as usize;
        let mut own = sample.soft.crop(ax as usize, ay as usize, w, h);
        for y in 0..own.height {
            let row = &mut own.data[y * w..(y + 1) * w];
            row[..a.min(w)].fill(0.0);
            row[b.min(w)..].fill(0.0);
        }
        let sum = ink + own.sum();
        let mut best = (overlap(&own, &drawn, 0, 0, sum), 0isize, 0isize);
        for _ in 0..slack {
            let (_, cx, cy) = best;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if (cx + dx).abs() > slack || (cy + dy).abs() > 2 {
                    continue;
                }
                let s = overlap(&own, &drawn, cx + dx, cy + dy, sum);
                if s > best.0 {
                    best = (s, cx + dx, cy + dy);
                }
            }
            if (best.1, best.2) == (cx, cy) {
                break;
            }
        }
        // Then between pixels: the score falls off about evenly on both sides of the true place.
        let beside = |dx, dy| overlap(&own, &drawn, best.1 + dx, best.2 + dy, sum);
        let lean = |low: f32, high: f32| {
            let drop = (best.0 - low.min(high)).max(1e-4);
            ((high - low) / (2.0 * drop)).clamp(-0.5, 0.5)
        };
        let (fx, fy) = (
            lean(beside(-1, 0), beside(1, 0)),
            lean(beside(0, -1), beside(0, 1)),
        );
        if fx.abs().max(fy.abs()) > 0.08 {
            let finer = draw(best.1 as f32 + fx, best.2 as f32 + fy);
            best.0 = best
                .0
                .max(overlap(&own, &finer, 0, 0, finer.sum() + own.sum()));
        }
        total += best.0 * ink;
        weight += ink;
        weakest = weakest.min(best.0);
    }
    (total / weight.max(1e-6), weakest)
}

/// Leaning on unusual spacing or a poor size costs a little, so a distorted font cannot win.
fn toll(line: &Line, fit: &Fit, sample: &Sample) -> f32 {
    let letters = (fit.spacing.letters / line.upem).abs();
    let words = (fit.spacing.words / line.upem).abs();
    let tall = (line.height() * fit.scale / sample.height()).ln().abs();
    letters.min(0.3) * 0.12 + words.min(0.8) * 0.02 + (tall - 0.04).max(0.0) * 0.3
}

/// The places in a face's design space the first pass looks at.
fn openings(target: &Target) -> Vec<Axes> {
    let axis = |tag: &str| target.axes.iter().find(|a| a.tag == tag && a.max > a.min);
    let mut out: Vec<Axes> = vec![Vec::new()];
    let mut cross = |tag: [u8; 4], values: Vec<f32>| {
        let mut next = Vec::new();
        for base in &out {
            for v in &values {
                let mut axes = base.clone();
                axes.push((tag, *v));
                next.push(axes);
            }
        }
        out = next;
    };
    if let Some(a) = axis("wght") {
        let mut values: Vec<f32> = [400.0, 700.0]
            .iter()
            .map(|v: &f32| v.clamp(a.min, a.max))
            .collect();
        values.dedup();
        cross(*b"wght", values);
    }
    if let Some(a) = axis("wdth") {
        let mut values = vec![100f32.clamp(a.min, a.max)];
        if a.min <= 82.0 {
            values.push(a.min.max(75.0));
        }
        if a.max >= 118.0 {
            values.push(a.max.min(125.0));
        }
        cross(*b"wdth", values);
    }
    if let Some(a) = axis("slnt") {
        cross(*b"slnt", vec![0f32.clamp(a.min, a.max), a.min]);
    } else if let Some(a) = axis("ital") {
        cross(*b"ital", vec![a.min, a.max]);
    }
    out
}

fn tongues(script: Script) -> &'static [Tongue] {
    match script {
        Script::Arabic => &[Tongue::Arabic, Tongue::Unstated],
        Script::Latin => &[Tongue::Unstated],
    }
}

fn at(axes: &Axes, tag: &[u8; 4]) -> Option<f32> {
    axes.iter().find(|a| &a.0 == tag).map(|a| a.1)
}
fn with(axes: &Axes, tag: &[u8; 4], value: f32) -> Axes {
    let mut out: Axes = axes.iter().filter(|a| &a.0 != tag).copied().collect();
    out.push((*tag, value));
    out.sort_by_key(|a| a.0);
    out
}

#[derive(Clone)]
struct Rough {
    target: usize,
    axes: Axes,
    tongue: Tongue,
    score: f32,
    ink: usize,
}

struct Work<'a> {
    text: &'a str,
    script: Script,
    targets: &'a [Target],
    load: &'a (dyn Fn(usize) -> Option<Font> + Sync),
    stop: &'a AtomicBool,
    /// Where each reading's ink begins in the crop.
    corners: Vec<[f32; 2]>,
}

impl Work<'_> {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Runs `job` for each number below `count` on a few threads; results keep no order.
    fn spread<T: Send>(
        &self,
        count: usize,
        workers: usize,
        job: impl Fn(usize) -> Vec<T> + Sync,
    ) -> Vec<T> {
        let next = AtomicUsize::new(0);
        let out = Mutex::new(Vec::new());
        let run = || {
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= count || self.stopped() {
                    break;
                }
                let found = job(i);
                if !found.is_empty() {
                    out.lock().unwrap_or_else(|e| e.into_inner()).extend(found);
                }
            }
        };
        std::thread::scope(|scope| {
            for _ in 1..workers.min(count).max(1) {
                scope.spawn(run);
            }
            run();
        });
        out.into_inner().unwrap_or_else(|e| e.into_inner())
    }

    fn rough(&self, target: usize, samples: &[Sample]) -> Vec<Rough> {
        let Some(font) = (self.load)(target) else {
            return Vec::new();
        };
        let info = &self.targets[target];
        let mut out: Vec<Rough> = Vec::new();
        let trial = |axes: Axes, only: Option<&Rough>| -> Option<Rough> {
            let mut pen = Pen::new(instance(&font, &axes));
            let mut best: Option<Rough> = None;
            let mut seen = None;
            for tongue in tongues(self.script) {
                if only.is_some_and(|r| r.tongue != *tongue) {
                    continue;
                }
                let line = pen.line_in(self.text, *tongue)?;
                if seen.replace(line.trace) == Some(line.trace) {
                    continue;
                }
                for (ink, sample) in samples.iter().enumerate() {
                    if only.is_some_and(|r| r.ink != ink) {
                        continue;
                    }
                    for fit in fits(&line, sample, self.script) {
                        let (score, fit) = settle(&line, fit, sample, 2);
                        let score = score - toll(&line, &fit, sample);
                        if best.as_ref().is_none_or(|b| score > b.score) {
                            best = Some(Rough {
                                target,
                                axes: axes.clone(),
                                tongue: *tongue,
                                score,
                                ink,
                            });
                        }
                    }
                }
            }
            best
        };
        for axes in openings(info) {
            if self.stopped() {
                return Vec::new();
            }
            let Some(found) = trial(axes, None) else {
                return Vec::new();
            };
            out.push(found);
        }
        // Follow the weight beyond the usual two only where it leads.
        if let Some(range) = info.axes.iter().find(|a| a.tag == "wght")
            && let Some(best) = out
                .iter()
                .max_by(|a, b| a.score.total_cmp(&b.score))
                .cloned()
        {
            let weight = at(&best.axes, b"wght").unwrap_or(400.0);
            let further = if weight >= 650.0 {
                range.max.min(900.0)
            } else {
                range.min.max(200.0)
            };
            if (further - weight).abs() > 60.0 {
                out.extend(trial(with(&best.axes, b"wght", further), Some(&best)));
            }
        }
        out.sort_by(|a, b| b.score.total_cmp(&a.score));
        out.truncate(1);
        out
    }

    fn close(
        &self,
        font: &Font,
        (axes, tongue): (&Axes, Tongue),
        sample: &Sample,
        start: Option<Fit>,
    ) -> Option<(f32, f32, Fit, f32)> {
        let line = Pen::new(instance(font, axes)).line_in(self.text, tongue)?;
        let mut tried: Vec<(f32, Fit)> = match start {
            Some(fit) => vec![settle(&line, rescale(&line, &fit, 1.0, sample), sample, 3)],
            None => fits(&line, sample, self.script)
                .into_iter()
                .map(|fit| settle(&line, fit, sample, 3))
                .collect(),
        };
        tried.sort_by(|a, b| {
            (b.0 - toll(&line, &b.1, sample)).total_cmp(&(a.0 - toll(&line, &a.1, sample)))
        });
        tried.truncate(2);
        let mut best: Option<(f32, f32, Fit, f32)> = None;
        for t in tried {
            let (_, fit) = improve(&line, t, sample);
            let (mean, weakest) = words(&line, &fit, sample);
            let score = mean - toll(&line, &fit, sample);
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, weakest, fit, line.upem));
            }
        }
        best
    }

    fn refine(&self, rough: &Rough, samples: &[Sample]) -> Option<Match> {
        let font = (self.load)(rough.target)?;
        let info = &self.targets[rough.target];
        let sample = &samples[rough.ink];
        let mut axes = rough.axes.clone();
        let mut best = self.close(&font, (&axes, rough.tongue), sample, None)?;
        let mut walk = |tag: &[u8; 4], steps: &[f32], round: f32| {
            let Some(range) = info
                .axes
                .iter()
                .find(|a| a.tag.as_bytes() == tag && a.max > a.min)
            else {
                return;
            };
            for step in steps {
                for direction in [1.0, -1.0] {
                    let mut moved = false;
                    loop {
                        if self.stopped() {
                            return;
                        }
                        let from = at(&axes, tag).unwrap_or(range.default);
                        let to = ((from + step * direction) / round).round() * round;
                        let to = to.clamp(range.min, range.max);
                        if (to - from).abs() < round * 0.5 {
                            break;
                        }
                        let next = with(&axes, tag, to);
                        match self.close(&font, (&next, rough.tongue), sample, Some(best.2)) {
                            Some(tried) if tried.0 > best.0 + 1e-4 => {
                                best = tried;
                                axes = next;
                                moved = true;
                            }
                            _ => break,
                        }
                    }
                    if moved {
                        break;
                    }
                }
            }
        };
        walk(b"wght", &[150.0, 70.0, 30.0], 10.0);
        walk(b"wdth", &[12.0, 5.0], 1.0);
        walk(b"opsz", &[16.0, 6.0], 1.0);
        walk(b"wght", &[40.0, 20.0], 10.0);
        let (score, weakest, fit, upem) = best;
        let line = Pen::new(instance(&font, &axes)).line_in(self.text, rough.tongue)?;
        let drawn = paint(&line, &fit, sample).sum();
        let corner = self.corners[rough.ink];
        Some(Match {
            place: Fit {
                scale: fit.scale / sample.zoom,
                spacing: fit.spacing,
                x: corner[0] + (fit.x - sample.rect[0]) / sample.zoom,
                y: corner[1] + (fit.y - sample.rect[1]) / sample.zoom,
            },
            wider: (line.width() / line.height()) / (sample.width() / sample.height()) - 1.0,
            heavier: drawn / sample.mask.sum().max(1.0) - 1.0,
            target: rough.target,
            axes,
            tongue: rough.tongue,
            score,
            weakest,
            size: fit.scale * upem / sample.zoom,
            tracking: fit.spacing.letters / upem * 1000.0,
            ink: rough.ink,
        })
    }
}

/// Estimates how soft the crop's own edges are, in crop pixels, from a face that already fits.
fn softness(work: &Work, inks: &[Ink], best: &[Rough]) -> f32 {
    let mut votes: Vec<f32> = Vec::new();
    for rough in best.iter().take(5) {
        let Some(font) = (work.load)(rough.target) else {
            continue;
        };
        let mut top = (0.0, 0.35);
        for soft in [0.0, 0.35, 0.6, 0.9, 1.3, 1.8] {
            let ink = &inks[rough.ink];
            let rows = (ink.rect[3] * ink.scale).clamp(COARSE, FINE);
            let Some(sample) = Sample::new(ink, rows, soft, 0.5) else {
                continue;
            };
            let Some(line) =
                Pen::new(instance(&font, &rough.axes)).line_in(work.text, rough.tongue)
            else {
                continue;
            };
            let score = fits(&line, &sample, work.script)
                .into_iter()
                .map(|fit| settle(&line, fit, &sample, 2).0)
                .fold(0.0, f32::max);
            if score > top.0 {
                top = (score, soft);
            }
        }
        votes.push(top.1);
    }
    votes.sort_by(f32::total_cmp);
    votes.get(votes.len() / 2).copied().unwrap_or(0.35)
}

/// One line, one transcription and the faces to try, with the readings of its ink.
pub struct Question<'a> {
    pub inks: &'a [Ink],
    /// Already cleaned.
    pub text: &'a str,
    pub script: Script,
    pub targets: &'a [Target],
    pub load: &'a (dyn Fn(usize) -> Option<Font> + Sync),
    pub options: Options,
    pub stop: &'a AtomicBool,
    pub progress: &'a (dyn Fn(usize, usize) + Sync),
}

/// The first pass: every face that can draw the text, best first.
pub struct Shortlist {
    rough: Vec<Rough>,
    inks: Vec<Ink>,
}
impl Shortlist {
    /// How well the best face explains the ink. It also tells transcriptions apart: the right one
    /// fits better, whatever the font.
    pub fn score(&self) -> f32 {
        self.rough.first().map_or(0.0, |r| r.score)
    }
    /// Targets in order, for measuring what the first pass loses.
    pub fn order(&self) -> Vec<usize> {
        self.rough.iter().map(|r| r.target).collect()
    }
}

impl<'a> Question<'a> {
    fn work(&self) -> Work<'a> {
        Work {
            text: self.text,
            script: self.script,
            targets: self.targets,
            load: self.load,
            stop: self.stop,
            corners: self.inks.iter().map(|i| [i.rect[0], i.rect[1]]).collect(),
        }
    }
    pub fn shortlist(&self) -> Shortlist {
        let inks: Vec<Ink> = self
            .inks
            .iter()
            .filter(|i| i.rect[2] / i.rect[3].max(1.0) < LONGEST)
            .take(3)
            .cloned()
            .collect();
        let samples: Vec<Sample> = inks
            .iter()
            .filter_map(|i| Sample::new(i, COARSE, 0.35, 0.9))
            .collect();
        if samples.len() != inks.len() || samples.is_empty() || self.text.is_empty() {
            return Shortlist {
                rough: Vec::new(),
                inks,
            };
        }
        let work = self.work();
        let done = AtomicUsize::new(0);
        let mut rough = work.spread(self.targets.len(), self.options.workers, |i| {
            let found = work.rough(i, &samples);
            (self.progress)(done.fetch_add(1, Ordering::Relaxed) + 1, self.targets.len());
            found
        });
        rough.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.target.cmp(&b.target)));
        Shortlist { rough, inks }
    }
    /// The second pass over the best of the first.
    pub fn compare(&self, first: &Shortlist) -> Ranking {
        let Shortlist { rough, inks } = first;
        let (mut work, options, targets) = (self.work(), self.options, self.targets);
        work.corners = inks.iter().map(|i| [i.rect[0], i.rect[1]]).collect();
        let able = rough.len();
        if work.stopped() || rough.is_empty() {
            return Ranking {
                able,
                cancelled: work.stopped(),
                ..Ranking::default()
            };
        }
        let soft = softness(&work, inks, rough);
        // The best faces overall, but no more than a few of one family, so that a large family's
        // weights do not crowd out another family.
        let mut finalists: Vec<Rough> = Vec::new();
        for r in rough {
            let family = targets[r.target].family;
            let same = finalists
                .iter()
                .filter(|f| targets[f.target].family == family)
                .count();
            if options.exhaustive || (same < 4 && finalists.len() < options.finalists) {
                finalists.push(r.clone());
            }
        }
        let samples: Vec<Sample> = inks
            .iter()
            .filter_map(|i| Sample::new(i, (i.rect[3] * i.scale).clamp(COARSE, FINE), soft, 0.5))
            .collect();
        if samples.len() != inks.len() {
            return Ranking::default();
        }
        let mut close = work.spread(finalists.len(), options.workers, |i| {
            work.refine(&finalists[i], &samples).into_iter().collect()
        });
        close.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.target.cmp(&b.target)));
        let mut best: Vec<Match> = Vec::new();
        for m in &close {
            let family = targets[m.target].family;
            if best.len() < options.families
                && !best.iter().any(|b| targets[b.target].family == family)
            {
                best.push(m.clone());
            }
        }
        Ranking {
            best,
            able,
            close,
            cancelled: work.stopped(),
        }
    }
    pub fn rank(&self) -> Ranking {
        self.compare(&self.shortlist())
    }
}
