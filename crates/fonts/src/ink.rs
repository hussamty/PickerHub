//! Finds the letters in a crop: how much ink each original pixel holds, whatever the colors, the
//! polarity or the background. The crop itself is never changed.
use crate::raster::Mask;
use serde::{Deserialize, Serialize};

/// The tallest line worth keeping: a larger crop is reduced to this many rows of ink.
const TALLEST: usize = 128;
/// The largest crop analyzed at its own size.
pub const MAX_CROP: usize = 6_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reading {
    /// Whatever differs from a smooth background.
    Ground,
    /// Whatever is close to the letters' own color: photos, shadows and outlines.
    Color,
    /// The picture's own transparency.
    Alpha,
}

/// One line of ink, cut to its box.
#[derive(Clone, Debug)]
pub struct Ink {
    pub reading: Reading,
    pub mask: Mask,
    /// Where the box sits in the crop: x, y, width, height.
    pub rect: [f32; 4],
    /// Mask pixels per crop pixel.
    pub scale: f32,
    /// Distance between letters and ground, 0 to 1.
    pub contrast: f32,
    /// Letters run into the crop's edge: left, top, right, bottom.
    pub cut: [bool; 4],
    /// Degrees the line was turned to level it.
    pub angle: f32,
    /// How plausible this reading is as text, 0 to 1.
    pub sense: f32,
}

type Rgb = [f32; 3];

fn distance(a: Rgb, b: Rgb) -> f32 {
    // Weighted for the eye, scaled so that black to white is 1.
    let [r, g, b] = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (0.30 * r * r + 0.55 * g * g + 0.15 * b * b).sqrt()
}

/// Every plausible reading of an RGBA crop, best first. Empty when nothing looks like a line.
pub fn read(rgba: &[u8], width: usize, height: usize) -> Vec<Ink> {
    if width < 4
        || height < 4
        || width.saturating_mul(height) > MAX_CROP
        || rgba.len() < width * height * 4
    {
        return Vec::new();
    }
    let mut pixels: Vec<Rgb> = Vec::with_capacity(width * height);
    let mut alpha = Mask::new(width, height);
    let mut clear = 0usize;
    for (i, p) in rgba
        .as_chunks::<4>()
        .0
        .iter()
        .take(width * height)
        .enumerate()
    {
        let a = p[3] as f32 / 255.0;
        alpha.data[i] = a;
        clear += (p[3] < 32) as usize;
        pixels.push([p[0], p[1], p[2]].map(|v| v as f32 / 255.0));
    }
    let mut masks: Vec<(Reading, Mask, f32)> = Vec::new();
    if clear * 20 > width * height {
        // Letters on nothing: the transparency is the ink itself.
        masks.push((Reading::Alpha, alpha.clone(), 1.0));
        // Shown on white or black, whichever the letters stand out on.
        let (mut light, mut n) = (0.0, 0.0f32);
        for (p, a) in pixels.iter().zip(&alpha.data) {
            light += (p[0] * 0.3 + p[1] * 0.55 + p[2] * 0.15) * a;
            n += a;
        }
        let paper = if light / n.max(1e-6) > 0.6 { 0.0 } else { 1.0 };
        for (p, a) in pixels.iter_mut().zip(&alpha.data) {
            *p = p.map(|v| v * a + paper * (1.0 - a));
        }
    }
    let ground = Ground::fit(&pixels, width, height);
    if let Some((mask, contrast)) = against(&pixels, width, height, &ground) {
        masks.push((Reading::Ground, mask, contrast));
    }
    if let Some((mask, contrast)) = colored(&pixels, width, height, &ground) {
        masks.push((Reading::Color, mask, contrast));
    }
    let mut out: Vec<Ink> = masks
        .into_iter()
        .filter_map(|(reading, mask, contrast)| line(reading, mask, contrast))
        .collect();
    out.sort_by(|a, b| b.sense.total_cmp(&a.sense));
    out
}

/// A background that may shade smoothly in any direction.
struct Ground {
    terms: [[f32; 6]; 3],
    /// Typical distance of the ground's own pixels from it.
    noise: f32,
}
impl Ground {
    fn basis(x: f32, y: f32) -> [f32; 6] {
        [1.0, x, y, x * x, x * y, y * y]
    }
    fn at(&self, x: f32, y: f32) -> Rgb {
        let b = Self::basis(x, y);
        self.terms
            .map(|t| t.iter().zip(b).map(|(t, b)| t * b).sum::<f32>())
    }
    fn fit(pixels: &[Rgb], width: usize, height: usize) -> Ground {
        let step = ((width * height / 12_000) as f32).sqrt().ceil().max(1.0) as usize;
        let mut points: Vec<([f32; 2], Rgb, bool)> = Vec::new();
        let ring = (height / 12).max(1);
        for y in (0..height).step_by(step) {
            for x in (0..width).step_by(step) {
                let edge = x < ring || y < ring || x + ring >= width || y + ring >= height;
                points.push((
                    [
                        x as f32 / width as f32 * 2.0 - 1.0,
                        y as f32 / height as f32 * 2.0 - 1.0,
                    ],
                    pixels[y * width + x],
                    edge,
                ));
            }
        }
        // Two starting points: the crop's rim, and its most common color.
        let median = |of: Vec<&Rgb>| -> Rgb {
            let mut out = [0.0; 3];
            for (c, o) in out.iter_mut().enumerate() {
                let mut v: Vec<f32> = of.iter().map(|p| p[c]).collect();
                v.sort_by(f32::total_cmp);
                *o = v.get(v.len() / 2).copied().unwrap_or(1.0);
            }
            out
        };
        let mut bins = std::collections::HashMap::<[u8; 3], usize>::new();
        for p in &points {
            *bins.entry(p.1.map(|v| (v * 11.99) as u8)).or_default() += 1;
        }
        let common = bins.iter().max_by_key(|(k, n)| (**n, **k)).map(|(k, _)| *k);
        let starts = [
            median(points.iter().filter(|p| p.2).map(|p| &p.1).collect()),
            median(
                points
                    .iter()
                    .filter(|p| Some(p.1.map(|v| (v * 11.99) as u8)) == common)
                    .map(|p| &p.1)
                    .collect(),
            ),
        ];
        let mut best: Option<(f32, Ground)> = None;
        for start in starts {
            let mut ground = Ground {
                terms: start.map(|v| [v, 0.0, 0.0, 0.0, 0.0, 0.0]),
                noise: 0.0,
            };
            for (terms, reach) in [(1, 0.22), (3, 0.2), (3, 0.14), (6, 0.1), (6, 0.07)] {
                let near: Vec<_> = points
                    .iter()
                    .filter(|(at, p, _)| distance(*p, ground.at(at[0], at[1])) < reach)
                    .collect();
                if near.len() < points.len() / 12 + 8 {
                    break;
                }
                if let Some(terms) = solve(&near, terms) {
                    ground.terms = terms;
                }
            }
            let mut gaps: Vec<f32> = points
                .iter()
                .map(|(at, p, _)| distance(*p, ground.at(at[0], at[1])))
                .collect();
            let near = gaps.iter().filter(|g| **g < 0.06).count() as f32 / points.len() as f32;
            gaps.sort_by(f32::total_cmp);
            ground.noise = gaps[(gaps.len() as f32 * near * 0.6) as usize % gaps.len()];
            if best.as_ref().is_none_or(|(n, _)| near > *n + 0.02) {
                best = Some((near, ground));
            }
        }
        best.map(|b| b.1).unwrap_or(Ground {
            terms: [[1.0, 0.0, 0.0, 0.0, 0.0, 0.0]; 3],
            noise: 0.0,
        })
    }
}

/// Least squares over the first `terms` basis functions.
fn solve(points: &[&([f32; 2], Rgb, bool)], terms: usize) -> Option<[[f32; 6]; 3]> {
    let mut m = [[0f64; 9]; 6];
    for (at, p, _) in points {
        let b = Ground::basis(at[0], at[1]);
        for i in 0..terms {
            for j in 0..terms {
                m[i][j] += (b[i] * b[j]) as f64;
            }
            for c in 0..3 {
                m[i][6 + c] += (b[i] * p[c]) as f64;
            }
        }
    }
    for i in 0..terms {
        let pivot = (i..terms).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, pivot);
        if m[i][i].abs() < 1e-6 {
            return None;
        }
        for r in 0..terms {
            if r != i {
                let k = m[r][i] / m[i][i];
                let row = m[i];
                for (v, p) in m[r].iter_mut().zip(row) {
                    *v -= k * p;
                }
            }
        }
    }
    let mut out = [[0f32; 6]; 3];
    for i in 0..terms {
        for (c, o) in out.iter_mut().enumerate() {
            o[i] = (m[i][6 + c] / m[i][i]) as f32;
        }
    }
    Some(out)
}

/// The letters' color: the most common one among pixels far from the ground.
fn letters(pixels: &[Rgb], gaps: &[f32], floor: f32) -> Option<(Rgb, f32)> {
    let mut far: Vec<f32> = gaps.iter().copied().filter(|g| *g > floor).collect();
    if far.len() < 12 {
        return None;
    }
    far.sort_by(f32::total_cmp);
    let solid = far[far.len() * 6 / 10] * 0.85;
    let mut bins = std::collections::HashMap::<[u8; 3], (usize, [f32; 3])>::new();
    for (p, g) in pixels.iter().zip(gaps) {
        if *g >= solid {
            let bin = bins.entry(p.map(|v| (v * 9.99) as u8)).or_default();
            bin.0 += 1;
            for (sum, v) in bin.1.iter_mut().zip(p) {
                *sum += v;
            }
        }
    }
    let (_, (n, sum)) = bins.iter().max_by_key(|(k, v)| (v.0, **k))?;
    let color = sum.map(|v| v / *n as f32);
    let (mut sum, mut n) = (0.0, 0.0f32);
    for (p, g) in pixels.iter().zip(gaps) {
        if distance(*p, color) < 0.1 {
            sum += g;
            n += 1.0;
        }
    }
    Some((color, sum / n.max(1.0)))
}

fn against(pixels: &[Rgb], width: usize, height: usize, ground: &Ground) -> Option<(Mask, f32)> {
    let mut gaps = Vec::with_capacity(pixels.len());
    let mut under = Vec::with_capacity(pixels.len());
    for (i, p) in pixels.iter().enumerate() {
        let x = (i % width) as f32 / width as f32 * 2.0 - 1.0;
        let y = (i / width) as f32 / height as f32 * 2.0 - 1.0;
        let g = ground.at(x, y);
        gaps.push(distance(*p, g));
        under.push(g);
    }
    let floor = (ground.noise * 3.0).max(0.035);
    let (color, contrast) = letters(pixels, &gaps, floor)?;
    if contrast < 0.04 {
        return None;
    }
    // One flat color: how far each pixel moved from the ground toward it. A gradient fill: how far
    // it moved at all.
    let flat = {
        let (mut near, mut all) = (0usize, 0usize);
        for (p, g) in pixels.iter().zip(&gaps) {
            if *g > contrast * 0.75 {
                all += 1;
                near += (distance(*p, color) < 0.09 + contrast * 0.08) as usize;
            }
        }
        near * 10 > all * 7
    };
    let mut mask = Mask::new(width, height);
    let noise = (ground.noise * 2.0 / contrast).clamp(0.02, 0.3);
    for i in 0..pixels.len() {
        let v = if flat {
            let (mut dot, mut len) = (0.0, 0.0);
            for (c, w) in [0.30, 0.55, 0.15].into_iter().enumerate() {
                let f = color[c] - under[i][c];
                dot += w * f * (pixels[i][c] - under[i][c]);
                len += w * f * f;
            }
            dot / len.max(1e-5)
        } else {
            gaps[i] / contrast
        };
        mask.data[i] = ((v - noise) / (1.0 - noise)).clamp(0.0, 1.0);
    }
    Some((mask, contrast.min(1.0)))
}

fn colored(pixels: &[Rgb], width: usize, height: usize, ground: &Ground) -> Option<(Mask, f32)> {
    let gaps: Vec<f32> = pixels
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let x = (i % width) as f32 / width as f32 * 2.0 - 1.0;
            let y = (i / width) as f32 / height as f32 * 2.0 - 1.0;
            distance(*p, ground.at(x, y))
        })
        .collect();
    let (color, contrast) = letters(pixels, &gaps, (ground.noise * 3.0).max(0.06))?;
    if contrast < 0.08 {
        return None;
    }
    let reach = (contrast * 0.9).clamp(0.08, 0.5);
    let mut mask = Mask::new(width, height);
    for (m, p) in mask.data.iter_mut().zip(pixels) {
        *m = (1.12 - distance(*p, color) / reach * 1.12).clamp(0.0, 1.0);
    }
    Some((mask, contrast.min(1.0)))
}

pub(crate) struct Blob {
    /// Left, top, right, bottom.
    pub bounds: [usize; 4],
    pub area: f32,
    pixels: Vec<u32>,
}

pub(crate) fn blobs(mask: &Mask, level: f32) -> Vec<Blob> {
    let mut seen = vec![false; mask.data.len()];
    let mut out = Vec::new();
    let (w, h) = (mask.width, mask.height);
    for start in 0..mask.data.len() {
        if seen[start] || mask.data[start] <= level {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![start as u32];
        let mut blob = Blob {
            bounds: [w, h, 0, 0],
            area: 0.0,
            pixels: Vec::new(),
        };
        while let Some(at) = stack.pop() {
            let (x, y) = (at as usize % w, at as usize / w);
            blob.pixels.push(at);
            blob.area += mask.data[at as usize];
            let b = &mut blob.bounds;
            *b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let n = ny * w + nx;
                    if !seen[n] && mask.data[n] > level {
                        seen[n] = true;
                        stack.push(n as u32);
                    }
                }
            }
        }
        out.push(blob);
    }
    out
}

/// Keeps one line of letters: drops frames, rules, specks and slivers of the lines above and below,
/// and never a dot or a mark that belongs to it.
fn line(reading: Reading, mut mask: Mask, contrast: f32) -> Option<Ink> {
    let found = blobs(&mask, 0.35);
    if found.is_empty() || found.len() > 6000 {
        return None;
    }
    let (w, h) = (mask.width, mask.height);
    let tall = |b: &Blob| b.bounds[3] - b.bounds[1];
    let wide = |b: &Blob| b.bounds[2] - b.bounds[0];
    // Frames and rules: across the whole crop, or thin and very long.
    let frame = |b: &Blob| {
        let (bw, bh) = (wide(b), tall(b));
        let fill = b.area / (bw * bh) as f32;
        let all = bw + 2 >= w && bh + 2 >= h;
        (all && fill < 0.12)
            || (bw + 2 >= w && bh * 14 < bw && fill > 0.85)
            || (bw > bh * 40 && fill > 0.9 && bw * 3 > w)
            || (bh + 2 >= h
                && bw * 12 < bh
                && fill > 0.85
                && (b.bounds[0] <= 1 || b.bounds[2] + 1 >= w))
    };
    let mut keep: Vec<bool> = found.iter().map(|b| !frame(b)).collect();
    // The line's band: rows weighted by ink, grown from the densest one.
    let mut rows = vec![0f32; h];
    for (b, k) in found.iter().zip(&keep) {
        if *k {
            for p in &b.pixels {
                rows[*p as usize / w] += mask.data[*p as usize];
            }
        }
    }
    let peak = rows.iter().copied().fold(0.0, f32::max);
    if peak <= 0.0 {
        return None;
    }
    let mut bands: Vec<(usize, usize, f32)> = Vec::new();
    let mut open: Option<(usize, f32)> = None;
    for (y, ink) in rows.iter().copied().chain([0.0]).enumerate() {
        match (ink > peak * 0.004, open) {
            (true, None) => open = Some((y, ink)),
            (true, Some((s, sum))) => open = Some((s, sum + ink)),
            (false, Some((s, sum))) => {
                bands.push((s, y, sum));
                open = None;
            }
            _ => {}
        }
    }
    // A band running into the crop's top or bottom is most often part of the line above or below.
    let whole = |b: &(usize, usize, f32)| {
        if bands.len() > 1 && (b.0 == 0 || b.1 == h) {
            b.2 * 0.15
        } else {
            b.2
        }
    };
    let main = bands
        .iter()
        .copied()
        .max_by(|a, b| whole(a).total_cmp(&whole(b)))
        .unwrap_or((0, h, 0.0));
    let height = (main.1 - main.0).max(1);
    // Marks sit apart from the letters; another line's sliver touches the crop's edge.
    let (mut top, mut bottom) = (main.0, main.1);
    // A row of dots holds little ink; a second line of small text holds much more.
    let marks = |s: usize, e: usize, sum: f32| (e - s) * 5 <= height * 3 && sum <= main.2 * 0.14;
    for &(s, e, sum) in bands.iter().rev().filter(|b| b.1 <= main.0) {
        if s > 0 && top - e <= height * 45 / 100 && marks(s, e, sum) {
            top = s;
        } else {
            break;
        }
    }
    for &(s, e, sum) in bands.iter().filter(|b| b.0 >= main.1) {
        if e < h && s - bottom <= height * 45 / 100 && marks(s, e, sum) {
            bottom = e;
        } else {
            break;
        }
    }
    for (b, k) in found.iter().zip(&mut keep) {
        *k &= b.bounds[1] < bottom && b.bounds[3] > top;
    }
    // Specks: far smaller than the smallest dot could be at this size, or lone noise.
    let mut heights: Vec<usize> = found
        .iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(b, _)| tall(b))
        .collect();
    heights.sort_unstable();
    let letter = *heights.get(heights.len() * 3 / 4)? as f32;
    let least = (letter * letter * 0.0022).max(1.2);
    for (b, k) in found.iter().zip(&mut keep) {
        *k &= b.area >= least;
    }
    let kept: Vec<&Blob> = found
        .iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(b, _)| b)
        .collect();
    if kept.is_empty() {
        return None;
    }
    // Erase what was dropped, with its soft rim; keep every other faint pixel near the letters.
    let mut allowed = vec![false; w * h];
    let reach = 2usize;
    for b in &kept {
        for p in &b.pixels {
            let (x, y) = (*p as usize % w, *p as usize / w);
            for ny in y.saturating_sub(reach)..(y + reach + 1).min(h) {
                allowed[ny * w + x.saturating_sub(reach)..ny * w + (x + reach + 1).min(w)]
                    .fill(true);
            }
        }
    }
    for (b, k) in found.iter().zip(&keep) {
        if !*k {
            for p in &b.pixels {
                allowed[*p as usize] = false;
            }
        }
    }
    for (v, a) in mask.data.iter_mut().zip(&allowed) {
        if !*a {
            *v = 0.0;
        }
    }
    let ink: f32 = kept.iter().map(|b| b.area).sum();
    let mut bounds = mask.bounds(0.3)?;
    let mut angle = 0.0;
    let mut turned = None;
    let found = skew(&mask.crop(
        bounds[0],
        bounds[1],
        bounds[2] - bounds[0],
        bounds[3] - bounds[1],
    ));
    if found.abs() > 0.3 {
        let level = rotate(&mask, found);
        if let Some(b) = level.bounds(0.3) {
            angle = found;
            turned = Some(level);
            bounds = b;
        }
    }
    let mask = turned.unwrap_or(mask);
    let [x0, y0, x1, y1] = bounds;
    let (bw, bh) = (x1 - x0, y1 - y0);
    if bw < 4 || bh < 5 {
        return None;
    }
    let cut = [x0 == 0, y0 == 0, x1 >= mask.width, y1 >= mask.height];
    // Leave a margin of paper so soft edges survive resampling.
    let pad = 2;
    let (cx, cy) = (x0.saturating_sub(pad), y0.saturating_sub(pad));
    let mut cropped = mask.crop(cx, cy, x1 + pad - cx, y1 + pad - cy);
    let mut scale = 1.0;
    if bh > TALLEST {
        scale = TALLEST as f32 / bh as f32;
        cropped = cropped.resize(
            ((cropped.width as f32 * scale).round() as usize).max(1),
            ((cropped.height as f32 * scale).round() as usize).max(1),
        );
    }
    let fill = ink / (bw * bh) as f32;
    let sense = sense(&kept, fill, bw as f32 / bh as f32, bh as f32);
    Some(Ink {
        reading,
        mask: cropped,
        rect: [x0 as f32, y0 as f32, bw as f32, bh as f32],
        scale,
        contrast,
        cut,
        angle,
        sense,
    })
}

/// Text fills a middling share of its box with several pieces of similar height.
fn sense(kept: &[&Blob], fill: f32, aspect: f32, height: f32) -> f32 {
    let soft = |v: f32, lo: f32, hi: f32, edge: f32| {
        if v < lo {
            (1.0 - (lo - v) / edge).clamp(0.0, 1.0)
        } else if v > hi {
            (1.0 - (v - hi) / edge).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    let pieces = kept.len() as f32;
    let expected = (aspect * 1.2).max(1.0);
    let count = soft((pieces / expected).ln(), -2.0, 1.4, 2.0);
    let solid = soft(fill, 0.08, 0.48, 0.2);
    let small = kept
        .iter()
        .filter(|b| (b.bounds[3] - b.bounds[1]) as f32 <= height * 0.1)
        .count() as f32;
    let clean = 1.0 - (small / pieces - 0.5).max(0.0);
    count * solid * clean
}

/// The angle, in degrees, that makes the rows most distinct, when it clearly does.
fn skew(mask: &Mask) -> f32 {
    if mask.width < mask.height * 3 {
        return 0.0;
    }
    let step = (mask.height as f32 / 48.0)
        .max(mask.width as f32 / 900.0)
        .max(1.0);
    let small = mask.resize(
        ((mask.width as f32 / step) as usize).max(1),
        ((mask.height as f32 / step) as usize).max(1),
    );
    let pad = (small.width as f32 * 0.11) as usize + 2;
    let score = |degrees: f32| {
        let slope = degrees.to_radians().tan();
        let mut rows = vec![0f32; small.height + pad * 2 + 1];
        for x in 0..small.width {
            let shift = (x as f32 - small.width as f32 / 2.0) * slope + pad as f32;
            let base = shift.floor();
            let part = shift - base;
            for y in 0..small.height {
                let v = small.at(x, y);
                if v > 0.0 {
                    let at = (y as f32 + base).max(0.0) as usize;
                    if at + 1 < rows.len() {
                        rows[at] += v * (1.0 - part);
                        rows[at + 1] += v * part;
                    }
                }
            }
        }
        rows.windows(2).map(|w| (w[0] - w[1]).powi(2)).sum::<f32>()
    };
    let level = score(0.0);
    let mut best = (level, 0.0f32);
    for i in -14..=14 {
        let a = i as f32 * 0.5;
        let s = score(a);
        if s > best.0 {
            best = (s, a);
        }
    }
    let around = best.1;
    for i in -4..=4 {
        let a = around + i as f32 * 0.1;
        let s = score(a);
        if s > best.0 {
            best = (s, a);
        }
    }
    if best.0 > level * 1.12 { best.1 } else { 0.0 }
}

/// Turns the image by a small angle about its middle, on a canvas large enough for all of it.
pub fn rotate(mask: &Mask, degrees: f32) -> Mask {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (w, h) = (mask.width as f32, mask.height as f32);
    let width = (w * cos + h * sin.abs()).ceil() as usize;
    let height = (h * cos + w * sin.abs()).ceil() as usize;
    let mut out = Mask::new(width, height);
    let (cx, cy) = (width as f32 / 2.0, height as f32 / 2.0);
    for y in 0..height {
        for x in 0..width {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let sx = dx * cos + dy * sin + w / 2.0 - 0.5;
            let sy = -dx * sin + dy * cos + h / 2.0 - 0.5;
            let (fx, fy) = (sx.floor(), sy.floor());
            let (px, py) = (sx - fx, sy - fy);
            let get = |x: f32, y: f32| {
                if x < 0.0 || y < 0.0 || x >= w || y >= h {
                    0.0
                } else {
                    mask.at(x as usize, y as usize)
                }
            };
            out.data[y * width + x] = (get(fx, fy) * (1.0 - px) + get(fx + 1.0, fy) * px)
                * (1.0 - py)
                + (get(fx, fy + 1.0) * (1.0 - px) + get(fx + 1.0, fy + 1.0) * px) * py;
        }
    }
    out
}

impl Ink {
    /// The part of the line between two fractions of its width, cut to its own box.
    pub fn part(&self, from: f32, to: f32) -> Option<Ink> {
        let w = self.mask.width as f32;
        let x = (from * w).round().max(0.0) as usize;
        let end = ((to * w).round() as usize).min(self.mask.width);
        let cut = self
            .mask
            .crop(x, 0, end.saturating_sub(x), self.mask.height);
        let [x0, y0, x1, y1] = cut.bounds(0.3)?;
        if x1 - x0 < 4 || y1 - y0 < 5 {
            return None;
        }
        // Keep paper around the letters, as in a line of its own.
        let pad = 2;
        let mut mask = Mask::new(x1 - x0 + pad * 2, y1 - y0 + pad * 2);
        for y in 0..mask.height {
            for column in 0..mask.width {
                let (sx, sy) = (x0 + column, y0 + y);
                if sx >= pad && sy >= pad && sx - pad < cut.width && sy - pad < cut.height {
                    mask.data[y * (x1 - x0 + pad * 2) + column] = cut.at(sx - pad, sy - pad);
                }
            }
        }
        let k = 1.0 / self.scale;
        // The mask starts `pad` pixels of paper before the ink, unless the crop cut it there.
        let (left, top) = self.mask.bounds(0.3).map_or((0, 0), |b| (b[0], b[1]));
        Some(Ink {
            rect: [
                self.rect[0] + (x + x0) as f32 * k - left as f32 * k,
                self.rect[1] + y0 as f32 * k - top as f32 * k,
                (x1 - x0) as f32 * k,
                (y1 - y0) as f32 * k,
            ],
            mask,
            ..self.clone()
        })
    }
    /// Dark letters on white paper with room around them, `letter` rows of ink high: what text
    /// recognition reads best.
    pub fn page(&self, letter: usize, pad: usize) -> (Vec<u8>, usize, usize) {
        let k = letter as f32 / (self.mask.height as f32 - 4.0).max(1.0);
        let small = self.mask.resize(
            ((self.mask.width as f32 * k).round() as usize).clamp(8, 6000),
            ((self.mask.height as f32 * k).round() as usize).max(8),
        );
        let (w, h) = (small.width + pad * 2, small.height + pad * 2);
        let mut out = vec![255u8; w * h];
        for y in 0..small.height {
            for x in 0..small.width {
                out[(y + pad) * w + x + pad] = 255 - (small.at(x, y).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        (out, w, h)
    }
}
