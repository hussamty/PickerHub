//! Where the text lines are in a whole picture.
use crate::ink::blobs;
use crate::raster::Mask;
use crate::reader::Reader;
use pickerhub_ocr::Error;
use std::sync::atomic::AtomicBool;

/// The most pixels the layout step looks at.
const LOOK: f32 = 2_400_000.0;
/// The most lines offered.
pub const MOST: usize = 60;

/// Boxes x, y, width, height in the picture's own pixels, top to bottom.
pub fn lines(
    reader: &mut Reader,
    rgba: &[u8],
    width: usize,
    height: usize,
    stop: &AtomicBool,
) -> Result<Vec<[f32; 4]>, Error> {
    if width < 8 || height < 8 || rgba.len() < width * height * 4 {
        return Err(Error::Size);
    }
    let mut gray = Mask::new(width, height);
    for (g, p) in gray.data.iter_mut().zip(rgba.as_chunks::<4>().0) {
        let a = p[3] as f32 / 255.0;
        let v = (p[0] as f32 * 0.3 + p[1] as f32 * 0.55 + p[2] as f32 * 0.15) / 255.0;
        *g = v * a + 1.0 - a;
    }
    // Small text is enlarged a little, a large picture reduced.
    let pixels = (width * height) as f32;
    let k = (LOOK / pixels)
        .sqrt()
        .min(if pixels < 500_000.0 { 2.0 } else { 1.0 });
    let (w, h) = (
        ((width as f32 * k) as usize).max(8),
        ((height as f32 * k) as usize).max(8),
    );
    let small = gray.resize(w, h);
    drop(gray);
    // Local contrast in both directions: letters stand out from their surroundings whether they
    // are lighter or darker, on any slowly changing ground.
    let reach = (h.min(w) as f32 / 24.0).clamp(8.0, 40.0);
    let ground = small.blur(reach.min(8.0)).data;
    let mut found: Vec<[f32; 4]> = Vec::new();
    for dark in [true, false] {
        let mut stand = Mask::new(w, h);
        for ((o, v), g) in stand.data.iter_mut().zip(&small.data).zip(&ground) {
            let d = if dark { g - v } else { v - g };
            *o = ((d - 0.02).max(0.0) * 3.2).min(1.0);
        }
        let page: Vec<u8> = stand.data.iter().map(|v| 255 - (v * 255.0) as u8).collect();
        let mut seen: Vec<[f32; 4]> = reader
            .lines(&page, w, h, stop)?
            .into_iter()
            .map(|b| b.map(|v| v as f32))
            .collect();
        // The layout step is trained on pages: short lines, Arabic ones above all, can escape it.
        for row in rows(&stand) {
            let covered = seen.iter().any(|s| {
                let x = (s[0] + s[2]).min(row[0] + row[2]) - s[0].max(row[0]);
                let y = (s[1] + s[3]).min(row[1] + row[3]) - s[1].max(row[1]);
                x > row[2] * 0.6 && y > row[3] * 0.5
            });
            if !covered {
                seen.push(row);
            }
        }
        let pieces: Vec<[f32; 4]> = blobs(&stand, 0.3)
            .into_iter()
            .map(|b| b.bounds.map(|v| v as f32))
            .collect();
        for line in tidy(seen).into_iter().flat_map(|b| divide(&stand, b)) {
            if !lettered(&pieces, line, w as f32, h as f32) {
                continue;
            }
            let line = line.map(|v| v / k);
            if line[2] >= 8.0 && line[3] >= 6.0 {
                found.push(line);
            }
        }
    }
    Ok(place(tidy(found), width as f32, height as f32))
}

/// Whether a box holds letters rather than the edge of a drawing: a part of a larger shape, or one
/// shape that runs off the picture, such as a circle in its corner.
fn lettered(pieces: &[[f32; 4]], line: [f32; 4], width: f32, height: f32) -> bool {
    let [x0, y0, x1, y1] = [line[0], line[1], line[0] + line[2], line[1] + line[3]];
    let inside = |p: &&[f32; 4]| {
        let (x, y) = ((p[0] + p[2]) / 2.0, (p[1] + p[3]) / 2.0);
        x > x0 && x < x1 && y > y0 && y < y1
    };
    // Specks beside a shape do not make it text.
    let mut big = pieces
        .iter()
        .filter(inside)
        .filter(|p| p[3] - p[1] > line[3] * 0.2);
    let Some(p) = big.next() else {
        // Letters too faint to have a shape are given the benefit of the doubt.
        return !pieces.iter().any(|p| {
            p[0] < x1 && p[2] > x0 && p[1] < y1 && p[3] > y0 && p[3] - p[1] > line[3] * 0.7
        });
    };
    if big.next().is_some() {
        return true;
    }
    let (across, down) = (width * 0.025, height * 0.025);
    p[0] > across && p[1] > down && p[2] < width - across && p[3] < height - down
}

/// Letters in a row: pieces of similar height standing side by side, with their dots and marks.
fn rows(stand: &Mask) -> Vec<[f32; 4]> {
    // The ground under wide letters rises with them, so their edges are what stands out.
    let top = (stand.height as f32 * 0.5).max(12.0);
    let pieces: Vec<([f32; 4], f32)> = blobs(stand, 0.3)
        .into_iter()
        .map(|b| (b.bounds.map(|v| v as f32), b.area))
        .filter(|(b, _)| b[3] - b[1] < top && b[2] - b[0] < stand.width as f32 * 0.95)
        .take(4000)
        .collect();
    let tall = |b: &[f32; 4]| b[3] - b[1];
    // Letters first, the tallest leading; then whatever small sits right above or below them.
    let mut order: Vec<usize> = (0..pieces.len())
        .filter(|i| tall(&pieces[*i].0) >= 6.0)
        .collect();
    order.sort_by(|a, b| pieces[*a].0[0].total_cmp(&pieces[*b].0[0]).then(a.cmp(b)));
    let mut groups: Vec<([f32; 4], f32, usize)> = Vec::new();
    for i in order {
        let (b, area) = pieces[i];
        let near = groups.iter_mut().find(|(g, _, _)| {
            let level = g[3].min(b[3]) - g[1].max(b[1]);
            let size = tall(g).max(tall(&b));
            level > tall(g).min(tall(&b)) * 0.45
                && b[0] - g[2] < size * 0.7
                && tall(&b) > tall(g) * 0.18
        });
        match near {
            Some((g, sum, n)) => {
                *g = [
                    g[0].min(b[0]),
                    g[1].min(b[1]),
                    g[2].max(b[2]),
                    g[3].max(b[3]),
                ];
                *sum += area;
                *n += 1;
            }
            None => groups.push((b, area, 1)),
        }
    }
    groups
        .into_iter()
        .filter_map(|(mut g, mut sum, mut n)| {
            let size = tall(&g);
            for (b, area) in &pieces {
                let across = b[2] > g[0] - size * 0.1 && b[0] < g[2] + size * 0.1;
                let apart = (g[1] - b[3]).max(b[1] - g[3]);
                if across && tall(b) < size * 0.45 && apart > -tall(b) && apart < size * 0.35 {
                    g = [
                        g[0].min(b[0]),
                        g[1].min(b[1]),
                        g[2].max(b[2]),
                        g[3].max(b[3]),
                    ];
                    sum += area;
                    n += 1;
                }
            }
            let (w, h) = (g[2] - g[0], tall(&g));
            let fill = sum / (w * h);
            (w > h * 1.1 && h >= 8.0 && n >= 2 && (0.07..0.6).contains(&fill))
                .then_some([g[0], g[1], w, h])
        })
        .collect()
}

/// Joins pieces of one line, and drops boxes inside others.
fn tidy(mut boxes: Vec<[f32; 4]>) -> Vec<[f32; 4]> {
    loop {
        let mut joined = None;
        'pairs: for i in 0..boxes.len() {
            for j in 0..boxes.len() {
                if i == j {
                    continue;
                }
                let (a, b) = (boxes[i], boxes[j]);
                let top = a[1].max(b[1]);
                let bottom = (a[1] + a[3]).min(b[1] + b[3]);
                let level = (bottom - top) / a[3].min(b[3]);
                let gap = a[0].max(b[0]) - (a[0] + a[2]).min(b[0] + b[2]);
                let alike = a[3].min(b[3]) / a[3].max(b[3]);
                if level > 0.6
                    && (gap < -b[2].min(a[2]) * 0.5 || (gap < a[3].max(b[3]) * 0.9 && alike > 0.45))
                {
                    joined = Some((i, j));
                    break 'pairs;
                }
            }
        }
        let Some((i, j)) = joined else { break };
        let b = boxes.swap_remove(j.max(i));
        let a = &mut boxes[i.min(j)];
        let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
        *a = [
            x,
            y,
            (a[0] + a[2]).max(b[0] + b[2]) - x,
            (a[1] + a[3]).max(b[1] + b[3]) - y,
        ];
    }
    boxes
}

/// Two lines taken for one are told apart by a clean gap between two bands of letters.
fn divide(stand: &Mask, b: [f32; 4]) -> Vec<[f32; 4]> {
    let [x0, y0] = [b[0].max(0.0) as usize, b[1].max(0.0) as usize];
    let (x1, y1) = (
        ((b[0] + b[2]) as usize).min(stand.width),
        ((b[1] + b[3]) as usize).min(stand.height),
    );
    if x1 <= x0 || y1 <= y0 {
        return Vec::new();
    }
    let ink: Vec<f32> = (y0..y1)
        .map(|y| stand.row(y)[x0..x1].iter().filter(|v| **v > 0.3).count() as f32)
        .collect();
    let mut bands: Vec<(usize, usize, f32)> = Vec::new();
    for (i, n) in ink.iter().enumerate() {
        if *n > 0.0 {
            match bands.last_mut() {
                Some(l) if l.1 == i => *l = (l.0, i + 1, l.2 + n),
                _ => bands.push((i, i + 1, *n)),
            }
        }
    }
    let most = bands.iter().map(|l| l.2).fold(0.0, f32::max);
    let lines: Vec<_> = bands
        .iter()
        .filter(|l| l.2 > most * 0.16 && l.1 - l.0 >= 7)
        .collect();
    if lines.len() < 2 {
        return vec![b];
    }
    // Cut halfway between neighbours, so each keeps its own marks.
    let mut out = Vec::new();
    let mut top = 0;
    for (i, l) in lines.iter().enumerate() {
        let bottom = lines.get(i + 1).map_or(y1 - y0, |n| (l.1 + n.0) / 2);
        let used = |x: &usize| (top..bottom).any(|y| stand.at(*x, y0 + y) > 0.3);
        let (left, right) = ((x0..x1).find(used), (x0..x1).rfind(used));
        if let (Some(left), Some(right)) = (left, right) {
            out.push([
                left as f32,
                (y0 + top) as f32,
                (right + 1 - left) as f32,
                (bottom - top) as f32,
            ]);
        }
        top = bottom;
    }
    out
}

fn place(mut boxes: Vec<[f32; 4]>, width: f32, height: f32) -> Vec<[f32; 4]> {
    boxes.retain(|b| b[3] < height * 0.9 || b[2] > b[3] * 1.5);
    for b in &mut boxes {
        // Room for soft edges and marks the layout step left out.
        let pad = (b[3] * 0.18).max(3.0);
        let (x, y) = ((b[0] - pad).max(0.0), (b[1] - pad).max(0.0));
        *b = [
            x,
            y,
            (b[0] + b[2] + pad).min(width) - x,
            (b[1] + b[3] + pad).min(height) - y,
        ];
    }
    boxes.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
    boxes.truncate(MOST);
    boxes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_edges_of_drawings_are_not_lines() {
        let line = [0.0, 440.0, 160.0, 160.0];
        let holds = |pieces: &[[f32; 4]], line| lettered(pieces, line, 800.0, 600.0);
        let circle = [9.0, 442.0, 158.0, 592.0];
        assert!(!holds(&[circle], line));
        assert!(!holds(&[circle, [20.0, 450.0, 24.0, 454.0]], line));
        assert!(!holds(&[[0.0, 440.0, 700.0, 600.0]], line), "part of more");
        // A joined Arabic word is one shape too, a line cut by the side is several, and letters may
        // be too faint to stand out.
        let word = [296.0, 96.0, 210.0, 70.0];
        assert!(holds(&[[300.0, 100.0, 500.0, 160.0]], word));
        assert!(holds(&[], word));
        assert!(holds(
            &[[0.0, 442.0, 60.0, 600.0], [80.0, 450.0, 158.0, 590.0]],
            line
        ));
    }
}
