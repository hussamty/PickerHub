//! AVIF stills. Web views on some Linux systems have no decoder for them, so this one is ours on every
//! system: `avif-parse` reads the container and `re_rav1d`, the Memory Safety project's Rust port of dav1d,
//! the AV1 picture inside. High dynamic range pictures are refused: their colors have no one answer in sRGB.
use super::{MAX_PIXELS, PictureError, unreadable};
use image::{DynamicImage, RgbaImage, imageops};
use moxcms::ColorProfile;
use re_rav1d::pixel::YUVRange;
use re_rav1d::{Decoder, Error, Picture, PixelLayout, PlanarImageComponent as Part, Settings};

/// Whether the file's brands say AVIF.
pub fn is_avif(bytes: &[u8]) -> bool {
    let size = match bytes.first_chunk::<4>() {
        Some(size) => u32::from_be_bytes(*size) as usize,
        None => return false,
    };
    bytes.get(4..8) == Some(b"ftyp")
        && bytes
            .get(8..size.min(bytes.len()).min(256))
            .is_some_and(|brands| {
                let (four, _) = brands.as_chunks::<4>();
                four.iter().any(|b| b == b"avif" || b == b"avis")
            })
}

/// The contents of every box of a kind inside the file's header. Rotation, mirroring and the color
/// description are such boxes, and the container's reader leaves them out.
fn properties<'a>(bytes: &'a [u8], kind: &[u8; 4]) -> Vec<&'a [u8]> {
    let boxed = |inside: &'a [u8], at: usize| -> Option<&'a [u8]> {
        let size = u32::from_be_bytes(*inside.get(at.checked_sub(4)?..)?.first_chunk::<4>()?);
        let end = (at - 4).checked_add(size as usize)?;
        inside.get(at + 4..end.min(inside.len()))
    };
    let Some(head) = bytes
        .windows(4)
        .position(|w| w == b"meta")
        .and_then(|at| boxed(bytes, at))
    else {
        return Vec::new();
    };
    head.windows(4)
        .enumerate()
        .filter(|(_, w)| w == kind)
        .filter_map(|(at, _)| boxed(head, at))
        .collect()
}
/// What the file says about its numbers, as the codes of ITU-T H.273: primaries, transfer, matrix, and
/// whether the full range is used. The file's own box comes before what the AV1 stream says.
struct Coding {
    primaries: u16,
    transfer: u16,
    matrix: u16,
    full: bool,
}
impl Coding {
    const UNSPECIFIED: u16 = 2;
    fn of(bytes: &[u8], picture: &Picture) -> Self {
        let stream = Self {
            primaries: picture.color_primaries() as u16,
            transfer: picture.transfer_characteristic() as u16,
            matrix: picture.matrix_coefficients() as u16,
            full: picture.color_range() == YUVRange::Full,
        };
        let Some(&[a, b, c, d, e, f, range, ..]) = properties(bytes, b"colr")
            .into_iter()
            .find_map(|b| b.strip_prefix(b"nclx"))
        else {
            return stream;
        };
        let said = |hi: u8, lo: u8, stream: u16| match u16::from_be_bytes([hi, lo]) {
            Self::UNSPECIFIED => stream,
            code => code,
        };
        Self {
            primaries: said(a, b, stream.primaries),
            transfer: said(c, d, stream.transfer),
            matrix: said(e, f, stream.matrix),
            full: range & 0x80 != 0,
        }
    }
}

fn frame(data: &[u8]) -> Result<Picture, PictureError> {
    let mut settings = Settings::new();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    settings.set_n_threads(threads as u32);
    settings.set_max_frame_delay(1);
    settings.set_frame_size_limit(MAX_PIXELS as u32);
    let mut decoder = Decoder::with_settings(&settings).map_err(unreadable)?;
    match decoder.send_data(data.to_vec(), None, None, None) {
        Ok(()) | Err(Error::Again) => {}
        Err(e) => return Err(unreadable(e)),
    }
    // One picture is asked for; a decoder that still wants data after this many turns has none to give.
    for _ in 0..64 {
        match decoder.get_picture() {
            Ok(picture) => return Ok(picture),
            Err(Error::Again) => match decoder.send_pending_data() {
                Ok(()) | Err(Error::Again) => std::thread::yield_now(),
                Err(e) => return Err(unreadable(e)),
            },
            Err(e) => return Err(unreadable(e)),
        }
    }
    Err(unreadable("the picture is cut short"))
}

/// One plane's samples as numbers: luma from 0 to 1, chroma from -0.5 to 0.5.
struct Samples {
    data: re_rav1d::Plane,
    stride: usize,
    wide: bool,
    zero: f32,
    scale: f32,
    /// How far the plane is halved across and down.
    half: (u32, u32),
}
impl Samples {
    fn new(picture: &Picture, part: Part, full: bool, half: Option<(u32, u32)>) -> Self {
        let bits = picture.bit_depth() as u32;
        let step = (1u32 << (bits - 8)) as f32;
        let most = ((1u32 << bits) - 1) as f32;
        let (zero, span) = match (half.is_some(), full) {
            (false, true) => (0., most),
            (false, false) => (16. * step, 219. * step),
            (true, true) => (128. * step, most),
            (true, false) => (128. * step, 224. * step),
        };
        Self {
            data: picture.plane(part),
            stride: picture.stride(part) as usize,
            wide: bits > 8,
            zero,
            scale: 1. / span,
            half: half.unwrap_or((0, 0)),
        }
    }
    fn at(&self, x: u32, y: u32) -> f32 {
        let (x, y) = ((x >> self.half.0) as usize, (y >> self.half.1) as usize);
        let raw = if self.wide {
            let at = y * self.stride + x * 2;
            self.data
                .get(at..at + 2)
                .map_or(0, |b| u16::from_ne_bytes([b[0], b[1]]))
        } else {
            self.data
                .get(y * self.stride + x)
                .map_or(0, |b| u16::from(*b))
        };
        (f32::from(raw) - self.zero) * self.scale
    }
}

fn within(file: &avif_parse::AvifData) -> Result<(u32, u32), PictureError> {
    let head = file.primary_item_metadata().map_err(unreadable)?;
    let (w, h) = (head.max_frame_width.get(), head.max_frame_height.get());
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(PictureError::TooLarge);
    }
    Ok((w, h))
}
/// Width and height, from the header alone.
pub fn size(bytes: &[u8]) -> Result<(u32, u32), PictureError> {
    within(&avif_parse::read_avif(&mut &bytes[..]).map_err(unreadable)?)
}
/// The picture upright, and the color profile its numbers belong to when that isn't sRGB.
pub fn open(bytes: &[u8]) -> Result<(DynamicImage, Option<Vec<u8>>), PictureError> {
    let file = avif_parse::read_avif(&mut &bytes[..]).map_err(unreadable)?;
    within(&file)?;
    let picture = frame(&file.primary_item)?;
    let coding = Coding::of(bytes, &picture);
    // PQ and HLG.
    if matches!(coding.transfer, 16 | 18) {
        return Err(unreadable("a high dynamic range picture"));
    }
    let (w, h) = (picture.width(), picture.height());
    let half = match picture.pixel_layout() {
        PixelLayout::I420 => (1, 1),
        PixelLayout::I422 => (1, 0),
        PixelLayout::I444 | PixelLayout::I400 => (0, 0),
    };
    let grey = picture.pixel_layout() == PixelLayout::I400;
    let luma = Samples::new(&picture, Part::Y, coding.full, None);
    let chroma = (!grey)
        .then(|| [Part::U, Part::V].map(|p| Samples::new(&picture, p, coding.full, Some(half))));
    // Green, blue and red as they are, instead of luma and chroma.
    let direct = coding.matrix == 0;
    // How much red and blue weigh in the luma. Pictures that don't say are BT.601, as other readers take them.
    let (kr, kb) = match coding.matrix {
        1 => (0.2126, 0.0722),
        9 | 10 => (0.2627, 0.0593),
        _ => (0.299, 0.114),
    };
    let alpha = match &file.alpha_item {
        Some(item) => Some(frame(item)?),
        None => None,
    };
    let alpha = alpha
        .as_ref()
        .filter(|a| a.width() == w && a.height() == h)
        .map(|a| Samples::new(a, Part::Y, a.color_range() == YUVRange::Full, None));
    let byte = |v: f32| (v * 255.).round().clamp(0., 255.) as u8;
    let mut out = RgbaImage::new(w, h);
    for (x, y, pixel) in out.enumerate_pixels_mut() {
        let l = luma.at(x, y);
        let [mut r, mut g, mut b] = match &chroma {
            None => [l; 3],
            // Green, blue and red as they are: the middle of a chroma plane is not a half here.
            Some([u, v]) if direct => [
                v.at(x, y) + v.zero * v.scale,
                l,
                u.at(x, y) + u.zero * u.scale,
            ],
            Some([u, v]) => {
                let r = l + 2. * (1. - kr) * v.at(x, y);
                let b = l + 2. * (1. - kb) * u.at(x, y);
                [r, (l - kr * r - kb * b) / (1. - kr - kb), b]
            }
        };
        let a = alpha.as_ref().map_or(1., |a| a.at(x, y).clamp(0., 1.));
        if file.premultiplied_alpha && a > 0. {
            [r, g, b] = [r / a, g / a, b / a];
        }
        pixel.0 = [byte(r), byte(g), byte(b), byte(a)];
    }
    let mut image = DynamicImage::ImageRgba8(out);
    // Turned counterclockwise first, then mirrored, as the format has it.
    let first = |kind| {
        properties(bytes, kind)
            .first()
            .and_then(|b| b.first().copied())
    };
    match first(b"irot").map_or(0, |b| b & 3) {
        1 => image = image.rotate270(),
        2 => image = image.rotate180(),
        3 => image = image.rotate90(),
        _ => {}
    }
    if let Some(axis) = first(b"imir") {
        image = DynamicImage::ImageRgba8(if axis & 1 == 0 {
            imageops::flip_vertical(&image)
        } else {
            imageops::flip_horizontal(&image)
        });
    }
    let profile = properties(bytes, b"colr")
        .into_iter()
        .find_map(|b| b.strip_prefix(b"prof").or_else(|| b.strip_prefix(b"rICC")))
        .map(<[u8]>::to_vec)
        .or_else(|| match coding.primaries {
            9 => ColorProfile::new_bt2020().encode().ok(),
            12 => ColorProfile::new_display_p3().encode().ok(),
            _ => None,
        });
    Ok((image, profile))
}

#[cfg(test)]
mod tests {
    use super::*;
    const FULL: &[u8] = include_bytes!("../tests/fixtures/full-444.avif");
    const LIMITED: &[u8] = include_bytes!("../tests/fixtures/limited-420.avif");
    const TEN: &[u8] = include_bytes!("../tests/fixtures/ten-bit-420.avif");
    const P3: &[u8] = include_bytes!("../tests/fixtures/display-p3.avif");
    const THREE: [[u8; 3]; 3] = [[0x28, 0x56, 0xB4], [0xF2, 0xC1, 0x4E], [0xC8, 0x55, 0x3D]];

    #[test]
    fn every_way_of_storing_them_gives_the_same_colors() {
        for (name, bytes) in [
            ("4:4:4 full", FULL),
            ("4:2:0 limited", LIMITED),
            ("10 bits", TEN),
            ("Display P3", P3),
        ] {
            assert!(is_avif(bytes) && crate::readable(bytes), "{name}");
            assert_eq!(size(bytes).unwrap(), (192, 64), "{name}");
            let image = crate::decode(bytes).unwrap();
            for (i, want) in THREE.iter().enumerate() {
                let seen = image.get_pixel(i as u32 * 64 + 32, 32).0;
                let off = (0..3).map(|k| seen[k].abs_diff(want[k])).max().unwrap();
                assert!(off <= 3 && seen[3] == 255, "{name}: {seen:?} for {want:?}");
            }
        }
    }
    #[test]
    fn its_colors_are_analyzed_like_any_other_picture() {
        let found = crate::analyze("three", FULL, 6, &|| true).ok().unwrap();
        assert_eq!(found.metadata["colors"].as_array().unwrap().len(), 3);
        assert_eq!(found.metadata["width"], 192);
    }
    #[test]
    fn damaged_or_foreign_files_are_refused() {
        assert!(
            !is_avif(b"") && !is_avif(b"\0\0\0\x18ftypheic\0\0\0\0heic") && !is_avif(&[0xFF; 40])
        );
        for cut in [20, FULL.len() / 2, FULL.len() - 20] {
            assert!(open(&FULL[..cut]).is_err(), "cut at {cut}");
        }
        for at in (24..FULL.len()).step_by(7) {
            let mut bytes = FULL.to_vec();
            bytes[at] ^= 0x5A;
            // Any answer will do, as long as there is one.
            let _ = open(&bytes);
            let _ = size(&bytes);
        }
    }
    #[test]
    fn properties_are_found_inside_the_header_only() {
        let boxed = |kind: &[u8; 4], body: &[u8]| {
            let mut out = ((body.len() + 8) as u32).to_be_bytes().to_vec();
            out.extend_from_slice(kind);
            out.extend_from_slice(body);
            out
        };
        let head = boxed(
            b"meta",
            &[boxed(b"irot", &[1]), boxed(b"colr", b"profICC")].concat(),
        );
        let file = [head, boxed(b"mdat", &boxed(b"imir", &[1]))].concat();
        assert_eq!(properties(&file, b"irot"), [&[1][..]]);
        assert_eq!(properties(&file, b"colr"), [&b"profICC"[..]]);
        assert!(properties(&file, b"imir").is_empty() && properties(b"meta", b"irot").is_empty());
    }
}
