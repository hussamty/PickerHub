//! Turns outlines into coverage: exact signed areas per pixel, no hinting, no gamma.

/// A coverage image, 0 for paper and 1 for ink, rows top to bottom.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mask {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f32>,
}
impl Mask {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![0.0; width * height],
        }
    }
    #[inline]
    pub fn at(&self, x: usize, y: usize) -> f32 {
        self.data[y * self.width + x]
    }
    pub fn row(&self, y: usize) -> &[f32] {
        &self.data[y * self.width..(y + 1) * self.width]
    }
    pub fn sum(&self) -> f32 {
        let mut lanes = [0f32; 16];
        let (chunks, rest) = self.data.as_chunks::<16>();
        let rest: f32 = rest.iter().sum();
        for c in chunks {
            for (l, v) in lanes.iter_mut().zip(c) {
                *l += v;
            }
        }
        lanes.iter().sum::<f32>() + rest
    }
    pub fn crop(&self, x: usize, y: usize, width: usize, height: usize) -> Mask {
        let x = x.min(self.width);
        let y = y.min(self.height);
        let width = width.min(self.width - x);
        let height = height.min(self.height - y);
        let mut out = Mask::new(width, height);
        for row in 0..height {
            out.data[row * width..(row + 1) * width]
                .copy_from_slice(&self.row(y + row)[x..x + width]);
        }
        out
    }
    /// The smallest box holding everything above `level`, as x0, y0, x1, y1.
    pub fn bounds(&self, level: f32) -> Option<[usize; 4]> {
        let mut found: Option<[usize; 4]> = None;
        for y in 0..self.height {
            let row = self.row(y);
            let Some(first) = row.iter().position(|v| *v > level) else {
                continue;
            };
            let last = row.iter().rposition(|v| *v > level).unwrap_or(first);
            found = Some(match found {
                None => [first, y, last + 1, y + 1],
                Some([x0, y0, x1, _]) => [x0.min(first), y0, x1.max(last + 1), y + 1],
            });
        }
        found
    }
    /// Averages when shrinking and interpolates when growing, each axis on its own.
    pub fn resize(&self, width: usize, height: usize) -> Mask {
        if width == 0 || height == 0 || self.data.is_empty() {
            return Mask::new(width, height);
        }
        let columns = weights(self.width, width);
        let rows = weights(self.height, height);
        let mut middle = Mask::new(width, self.height);
        for y in 0..self.height {
            let source = self.row(y);
            for (x, (first, w)) in columns.iter().enumerate() {
                let mut sum = 0.0;
                for (i, w) in w.iter().enumerate() {
                    sum += source[first + i] * w;
                }
                middle.data[y * width + x] = sum;
            }
        }
        let mut out = Mask::new(width, height);
        for (y, (first, w)) in rows.iter().enumerate() {
            let target = &mut out.data[y * width..(y + 1) * width];
            for (i, w) in w.iter().enumerate() {
                let source = &middle.data[(first + i) * width..(first + i + 1) * width];
                for (t, s) in target.iter_mut().zip(source) {
                    *t += s * w;
                }
            }
        }
        out
    }
    /// A Gaussian of the given standard deviation; paper surrounds the image.
    pub fn blur(&self, sigma: f32) -> Mask {
        if sigma < 0.15 || self.width == 0 || self.height == 0 {
            return self.clone();
        }
        let reach = ((sigma * 2.8).ceil() as usize).clamp(1, 24);
        // The kernel is the bell's area over each pixel, so small deviations stay exact enough.
        let mut taps: Vec<f32> = (0..=reach)
            .map(|i| {
                let i = i as f32;
                let bell = |x: f32| (-x * x / (2.0 * sigma * sigma)).exp();
                (bell(i - 0.5) + 4.0 * bell(i) + bell(i + 0.5)) / 6.0
            })
            .collect();
        let sum = taps[0] + 2.0 * taps[1..].iter().sum::<f32>();
        taps.iter_mut().for_each(|t| *t /= sum);
        let (w, h) = (self.width, self.height);
        // Whole rows at a time in both directions, which the compiler turns into wide additions.
        let mut middle = Mask::new(w, h);
        let mut line = vec![0.0f32; w + reach * 2];
        for y in 0..h {
            line[reach..reach + w].copy_from_slice(self.row(y));
            let out = &mut middle.data[y * w..(y + 1) * w];
            for (o, v) in out.iter_mut().zip(&line[reach..]) {
                *o = v * taps[0];
            }
            for (i, t) in taps.iter().enumerate().skip(1) {
                let (left, right) = (
                    &line[reach - i..reach - i + w],
                    &line[reach + i..reach + i + w],
                );
                for ((o, a), b) in out.iter_mut().zip(left).zip(right) {
                    *o += (a + b) * t;
                }
            }
        }
        let mut out = Mask::new(w, h);
        for y in 0..h {
            let target = &mut out.data[y * w..(y + 1) * w];
            for (o, v) in target.iter_mut().zip(middle.row(y)) {
                *o = v * taps[0];
            }
            for (i, t) in taps.iter().enumerate().skip(1) {
                if y >= i {
                    for (o, v) in target.iter_mut().zip(middle.row(y - i)) {
                        *o += v * t;
                    }
                }
                if y + i < h {
                    for (o, v) in target.iter_mut().zip(middle.row(y + i)) {
                        *o += v * t;
                    }
                }
            }
        }
        out
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        self.data
            .iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
            .collect()
    }
}

/// The shared ink of two rows, summed in lanes the compiler can widen.
pub fn shared(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0f32; 16];
    // Equal lengths, so that both remainders begin at the same place.
    let n = a.len().min(b.len());
    let ((p, p_rest), (q, q_rest)) = (a[..n].as_chunks::<16>(), b[..n].as_chunks::<16>());
    let rest: f32 = p_rest.iter().zip(q_rest).map(|(a, b)| a.min(*b)).sum();
    for (p, q) in p.iter().zip(q) {
        for i in 0..16 {
            lanes[i] += if p[i] < q[i] { p[i] } else { q[i] };
        }
    }
    lanes.iter().sum::<f32>() + rest
}

fn weights(from: usize, to: usize) -> Vec<(usize, Vec<f32>)> {
    let ratio = from as f32 / to as f32;
    (0..to)
        .map(|i| {
            if ratio >= 1.0 {
                let (a, b) = (i as f32 * ratio, (i + 1) as f32 * ratio);
                let first = (a.floor() as usize).min(from - 1);
                let last = (b.ceil() as usize).clamp(first + 1, from);
                let mut w: Vec<f32> = (first..last)
                    .map(|p| ((b.min(p as f32 + 1.0)) - a.max(p as f32)).max(0.0))
                    .collect();
                let sum: f32 = w.iter().sum::<f32>().max(1e-6);
                w.iter_mut().for_each(|v| *v /= sum);
                (first, w)
            } else {
                let center = ((i as f32 + 0.5) * ratio - 0.5).clamp(0.0, from as f32 - 1.0);
                let first = center.floor() as usize;
                let part = center - first as f32;
                if first + 1 < from {
                    (first, vec![1.0 - part, part])
                } else {
                    (first, vec![1.0])
                }
            }
        })
        .collect()
}

/// Accumulates the signed area to the right of every edge (the method font-rs made common).
pub struct Raster {
    width: usize,
    height: usize,
    acc: Vec<f32>,
}
impl Raster {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            acc: vec![0.0; (width + 2) * height + 2],
        }
    }
    /// An edge in pixels, y down. Anything outside the image is clipped without losing its winding.
    pub fn edge(&mut self, mut x0: f32, mut y0: f32, mut x1: f32, mut y1: f32) {
        if y0 == y1 || !(x0 + y0 + x1 + y1).is_finite() {
            return;
        }
        let dir = if y0 < y1 {
            1.0
        } else {
            std::mem::swap(&mut x0, &mut x1);
            std::mem::swap(&mut y0, &mut y1);
            -1.0
        };
        let slope = (x1 - x0) / (y1 - y0);
        if y0 < 0.0 {
            x0 -= y0 * slope;
            y0 = 0.0;
        }
        let bottom = y1.min(self.height as f32);
        if y0 >= bottom {
            return;
        }
        let limit = self.width as f32;
        let mut x = x0;
        for y in y0 as usize..(bottom.ceil() as usize).min(self.height) {
            let row = y * (self.width + 2);
            let dy = ((y + 1) as f32).min(bottom) - (y as f32).max(y0);
            let next = x + slope * dy;
            let d = dy * dir;
            let (a, b) = if x < next { (x, next) } else { (next, x) };
            let (a, b) = (a.clamp(0.0, limit), b.clamp(0.0, limit));
            let first = a.floor();
            let i = first as usize;
            let last = b.ceil();
            if last <= first + 1.0 {
                let middle = 0.5 * (a + b) - first;
                self.acc[row + i] += d - d * middle;
                self.acc[row + i + 1] += d * middle;
            } else {
                let s = 1.0 / (b - a);
                let head = a - first;
                let a0 = 0.5 * s * (1.0 - head) * (1.0 - head);
                let tail = b - last + 1.0;
                let am = 0.5 * s * tail * tail;
                let end = last as usize;
                self.acc[row + i] += d * a0;
                if end == i + 2 {
                    self.acc[row + i + 1] += d * (1.0 - a0 - am);
                } else {
                    let a1 = s * (1.5 - head);
                    self.acc[row + i + 1] += d * (a1 - a0);
                    for v in &mut self.acc[row + i + 2..row + end - 1] {
                        *v += d * s;
                    }
                    let a2 = a1 + (end - i - 3) as f32 * s;
                    self.acc[row + end - 1] += d * (1.0 - a2 - am);
                }
                self.acc[row + end] += d * am;
            }
            x = next;
        }
    }
    pub fn finish(self) -> Mask {
        let mut out = Mask::new(self.width, self.height);
        for y in 0..self.height {
            let mut sum = 0.0;
            let row = &self.acc[y * (self.width + 2)..];
            let line = &mut out.data[y * self.width..(y + 1) * self.width];
            for (value, change) in line.iter_mut().zip(row) {
                sum += change;
                *value = sum.abs().min(1.0);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(raster: &mut Raster, x0: f32, y0: f32, x1: f32, y1: f32) {
        raster.edge(x0, y0, x0, y1);
        raster.edge(x0, y1, x1, y1);
        raster.edge(x1, y1, x1, y0);
        raster.edge(x1, y0, x0, y0);
    }
    #[test]
    fn coverage_is_exact() {
        let mut r = Raster::new(6, 4);
        square(&mut r, 1.5, 1.0, 4.25, 3.5);
        let m = r.finish();
        assert!((m.sum() - 2.75 * 2.5).abs() < 1e-4);
        assert!((m.at(1, 1) - 0.5).abs() < 1e-5);
        assert!((m.at(4, 3) - 0.125).abs() < 1e-5);
    }
    #[test]
    fn slanted_edges_and_clipping_hold() {
        let mut r = Raster::new(8, 8);
        for (a, b) in [
            ((-4.0, -4.0), (12.0, -4.0)),
            ((12.0, -4.0), (-4.0, 12.0)),
            ((-4.0, 12.0), (-4.0, -4.0)),
        ] {
            r.edge(a.0, a.1, b.0, b.1);
        }
        let m = r.finish();
        // The triangle covers x + y < 8 inside the image.
        assert!((m.sum() - 32.0).abs() < 1e-3, "{}", m.sum());
        assert!(m.data.iter().all(|v| (0.0..=1.0).contains(v)));
    }
    #[test]
    fn overlaps_never_exceed_full_ink() {
        let mut r = Raster::new(6, 6);
        square(&mut r, 0.0, 0.0, 4.0, 4.0);
        square(&mut r, 2.0, 2.0, 6.0, 6.0);
        assert!((r.finish().sum() - 28.0).abs() < 1e-4);
    }
    #[test]
    fn resizing_and_blurring_keep_the_ink() {
        let mut r = Raster::new(40, 40);
        square(&mut r, 14.0, 14.0, 26.0, 26.0);
        let m = r.finish();
        assert!((m.resize(20, 20).sum() * 4.0 - m.sum()).abs() < 0.01);
        assert!((m.blur(1.4).sum() - m.sum()).abs() < 0.05);
        assert_eq!(m.bounds(0.5), Some([14, 14, 26, 26]));
    }
}
