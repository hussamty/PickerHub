//! Pictures: decoded within limits, turned the way they were taken, brought to sRGB, and read for
//! their colors and where each one lives. The desktop app and the phone companion both use this.
//!
//! A picture's numbers mean nothing without its color profile. Photos from many phones are Display
//! P3 and many cameras write Adobe RGB; read as sRGB, every color in them comes out wrong. So the
//! embedded profile is applied first, and a picture without one (or with a damaged one) is sRGB.
use image::{DynamicImage, ImageDecoder, ImageReader, RgbaImage, imageops::FilterType};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};
use serde_json::{Value, json};
use std::io::Cursor;

mod avif;
pub mod qr;

pub const MAX_BYTES: usize = 32 << 20;
pub const MAX_PIXELS: u64 = 40_000_000;
/// The most a compressed original may take while it is kept: every pixel, poorly compressed.
pub const KEPT_BYTES: usize = 4 * MAX_PIXELS as usize;
const PREVIEW: u32 = 768;

#[derive(Debug, PartialEq)]
pub enum PictureError {
    TooLarge,
    Unreadable(String),
    /// The caller no longer wants the answer.
    Stopped,
}

fn unreadable(e: impl std::fmt::Display) -> PictureError {
    PictureError::Unreadable(e.to_string())
}

/// A decoder for an encoded picture whose size is within the limits; nothing is decoded yet.
fn decoder(bytes: &[u8], limit: usize) -> Result<impl ImageDecoder + '_, PictureError> {
    if bytes.len() > limit {
        return Err(PictureError::TooLarge);
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(unreadable)?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_PIXELS * 4 + (64 << 20));
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(unreadable)?;
    let (w, h) = decoder.dimensions();
    if w as u64 * h as u64 > MAX_PIXELS {
        return Err(PictureError::TooLarge);
    }
    Ok(decoder)
}

/// Whether these bytes are in a format this crate decodes: PNG, JPEG, WebP or AVIF.
pub fn readable(bytes: &[u8]) -> bool {
    use image::ImageFormat::{Jpeg, Png, WebP};
    avif::is_avif(bytes) || matches!(image::guess_format(bytes), Ok(Png | Jpeg | WebP))
}
/// Checks the format and size from the header alone.
pub fn check(bytes: &[u8]) -> Result<(), PictureError> {
    if avif::is_avif(bytes) {
        return if bytes.len() > MAX_BYTES {
            Err(PictureError::TooLarge)
        } else {
            avif::size(bytes).map(|_| ())
        };
    }
    decoder(bytes, MAX_BYTES).map(|_| ())
}

/// A picture as it is meant to be seen (its first frame, turned the way its EXIF data says) and the
/// color profile its numbers belong to.
fn open(bytes: &[u8], limit: usize) -> Result<(DynamicImage, Option<Vec<u8>>), PictureError> {
    if avif::is_avif(bytes) && bytes.len() <= limit {
        return avif::open(bytes);
    }
    let mut decoder = decoder(bytes, limit)?;
    let turn = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let profile = decoder.icc_profile().ok().flatten();
    let mut image = DynamicImage::from_decoder(decoder).map_err(unreadable)?;
    image.apply_orientation(turn);
    Ok((image, profile))
}

/// Every pixel in sRGB. A profile that says nothing new (most files carry plain sRGB) changes no
/// pixel, not even by a rounding step.
fn to_srgb(image: &mut RgbaImage, profile: Option<&[u8]>) {
    let Some(profile) = profile.and_then(|bytes| ColorProfile::new_from_slice(bytes).ok()) else {
        return;
    };
    let srgb = ColorProfile::new_srgb();
    let options = TransformOptions::default();
    match profile.color_space {
        DataColorSpace::Rgb => {
            let Ok(convert) =
                profile.create_transform_8bit(Layout::Rgba, &srgb, Layout::Rgba, options)
            else {
                return;
            };
            // A grid of colors first: is this sRGB already?
            let steps = [0u8, 64, 128, 192, 255];
            let grid: Vec<u8> = steps
                .iter()
                .flat_map(|r| steps.iter().map(move |g| (*r, *g)))
                .flat_map(|(r, g)| steps.iter().flat_map(move |b| [r, g, *b, 255]))
                .collect();
            let mut seen = vec![0; grid.len()];
            if convert.transform(&grid, &mut seen).is_err()
                || grid.iter().zip(&seen).all(|(a, b)| a.abs_diff(*b) <= 1)
            {
                return;
            }
            let row = image.width() as usize * 4;
            let mut line = vec![0; row];
            for pixels in image.chunks_exact_mut(row.max(4)) {
                if convert.transform(pixels, &mut line).is_ok() {
                    pixels.copy_from_slice(&line);
                }
            }
        }
        DataColorSpace::Gray => {
            let Ok(convert) =
                profile.create_transform_8bit(Layout::Gray, &srgb, Layout::Rgb, options)
            else {
                return;
            };
            let grays: Vec<u8> = (0..=255).collect();
            let mut seen = vec![0; 256 * 3];
            if convert.transform(&grays, &mut seen).is_err()
                || grays
                    .iter()
                    .all(|g| seen[*g as usize * 3].abs_diff(*g) <= 1)
            {
                return;
            }
            for pixel in image.pixels_mut() {
                let at = pixel.0[0] as usize * 3;
                pixel.0[..3].copy_from_slice(&seen[at..at + 3]);
            }
        }
        // A CMYK profile no longer fits: the decoder has turned the picture into RGB.
        _ => {}
    }
}

/// The whole picture, turned and in sRGB. Pasted pixels, compressed by the app itself, may take more
/// room than a file may.
pub fn decode(bytes: &[u8]) -> Result<RgbaImage, PictureError> {
    let (image, profile) = open(bytes, KEPT_BYTES)?;
    let mut rgba = image.into_rgba8();
    to_srgb(&mut rgba, profile.as_deref());
    Ok(rgba)
}

/// What the interface shows for a picture: its size and colors as JSON, and a PNG preview.
#[derive(Debug)]
pub struct Analysis {
    pub metadata: Value,
    pub png: Vec<u8>,
}

/// Reads an encoded picture. `wanted` is asked between steps, so an answer nobody waits for any
/// more stops early.
pub fn analyze(
    name: &str,
    bytes: &[u8],
    count: usize,
    wanted: &dyn Fn() -> bool,
) -> Result<Analysis, PictureError> {
    check(bytes)?;
    go_on(wanted)?;
    let (image, profile) = open(bytes, MAX_BYTES)?;
    read(name, image, profile, count, wanted)
}

/// Reads bare pixels from the clipboard or the screen, which are sRGB already.
pub fn analyze_pixels(
    name: &str,
    image: RgbaImage,
    count: usize,
    wanted: &dyn Fn() -> bool,
) -> Result<Analysis, PictureError> {
    read(name, DynamicImage::ImageRgba8(image), None, count, wanted)
}

fn go_on(wanted: &dyn Fn() -> bool) -> Result<(), PictureError> {
    if wanted() {
        Ok(())
    } else {
        Err(PictureError::Stopped)
    }
}

fn read(
    name: &str,
    image: DynamicImage,
    profile: Option<Vec<u8>>,
    count: usize,
    wanted: &dyn Fn() -> bool,
) -> Result<Analysis, PictureError> {
    go_on(wanted)?;
    let (w, h) = (image.width(), image.height());
    let preview = if w.max(h) > PREVIEW {
        image.resize(PREVIEW, PREVIEW, FilterType::Triangle)
    } else {
        image
    };
    let mut rgba = preview.into_rgba8();
    to_srgb(&mut rgba, profile.as_deref());
    let (pw, ph) = rgba.dimensions();
    go_on(wanted)?;
    let colors = pickerhub::locate_sensitive(
        rgba.as_raw(),
        pw as usize,
        ph as usize,
        count.clamp(3, 16),
        if count >= 12 { 0.55 } else { 1.0 },
    );
    go_on(wanted)?;
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        Cursor::new(&mut png),
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Sub,
    );
    rgba.write_with_encoder(encoder).map_err(unreadable)?;
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    Ok(Analysis {
        png,
        metadata: json!({
            "name": if stem.trim().is_empty() { "image" } else { stem },
            "width": w, "height": h,
            "previewWidth": pw, "previewHeight": ph,
            "fingerprint": fingerprint(rgba.as_raw()),
            "colors": colors,
        }),
    })
}

/// A short, stable fingerprint of the analyzed pixels (FNV-1a, 64 bits), so a theme can tell
/// whether two images were the same picture without keeping either one.
fn fingerprint(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageEncoder, codecs::jpeg::JpegEncoder, codecs::png::PngEncoder};

    const YES: &dyn Fn() -> bool = &|| true;
    fn halves(w: u32, h: u32, split: u32, left: [u8; 4], right: [u8; 4]) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, _| {
            image::Rgba(if x < split { left } else { right })
        })
    }
    fn png(image: &RgbaImage, profile: Option<ColorProfile>) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = PngEncoder::new(&mut out);
        if let Some(p) = profile {
            encoder.set_icc_profile(p.encode().unwrap()).unwrap();
        }
        image.write_with_encoder(encoder).unwrap();
        out
    }
    /// The color the bytes stand for in a CSS color space: a second opinion, from src/css_color.rs.
    fn meant(space: &str, c: [u8; 3]) -> pickerhub::color::Color {
        let [r, g, b] = c.map(|v| f64::from(v) / 255.);
        let text = format!("color({space} {r} {g} {b})");
        pickerhub::css_color::read(&text).unwrap().color
    }
    fn near(a: pickerhub::color::Color, b: [u8; 3]) -> bool {
        [a.0, a.1, a.2]
            .iter()
            .zip(b)
            .all(|(x, y)| x.abs_diff(y) <= 1)
    }

    #[test]
    fn a_two_color_picture_gives_both_colors_with_marks() {
        let img = halves(1600, 900, 1200, [135, 206, 235, 255], [200, 85, 61, 255]);
        let v = analyze("meadow.png", &png(&img, None), 16, YES)
            .unwrap()
            .metadata;
        assert_eq!(v["name"], "meadow");
        assert_eq!(v["previewWidth"], 768);
        let colors = v["colors"].as_array().unwrap();
        assert_eq!(colors[0]["hex"], "#87CEEB");
        assert!((colors[0]["percent"].as_f64().unwrap() - 75.0).abs() < 1.0);
        assert!(colors.iter().all(|c| c["x"].is_f64()));
        assert!(matches!(
            analyze("x.png", b"not an image", 16, YES),
            Err(PictureError::Unreadable(_))
        ));
        assert_eq!(
            analyze("x.png", &png(&img, None), 16, &|| false).unwrap_err(),
            PictureError::Stopped
        );
        assert_eq!(
            check(&vec![0; MAX_BYTES + 1]).unwrap_err(),
            PictureError::TooLarge
        );
    }

    /// The audit's case (F2): a picture tagged Adobe RGB was read as if it were sRGB.
    #[test]
    fn colors_are_read_through_the_pictures_own_profile() {
        let (left, right) = ([176, 85, 62], [72, 102, 150]);
        let opaque = |c: [u8; 3]| [c[0], c[1], c[2], 255];
        let img = halves(300, 200, 180, opaque(left), opaque(right));
        for (space, profile) in [
            ("a98-rgb", ColorProfile::new_adobe_rgb()),
            ("display-p3", ColorProfile::new_display_p3()),
        ] {
            let tagged = png(&img, Some(profile.clone()));
            let whole = decode(&tagged).unwrap();
            let seen = |x: u32| {
                let p = whole.get_pixel(x, 100).0;
                [p[0], p[1], p[2]]
            };
            assert!(
                near(meant(space, left), seen(20)),
                "{space}: {:?}",
                seen(20)
            );
            assert!(
                near(meant(space, right), seen(280)),
                "{space}: {:?}",
                seen(280)
            );
            // The same colors reach the analysis, and they are not the file's bare numbers.
            let v = analyze("photo.png", &tagged, 16, YES).unwrap().metadata;
            let first = v["colors"][0]["hex"].as_str().unwrap().to_string();
            let read = pickerhub::css_color::read(&first).unwrap().color;
            assert!(
                near(meant(space, left), [read.0, read.1, read.2]),
                "{space}: {first}"
            );
            assert_ne!(first, "#B0553E", "{space}");

            // The same through a JPEG, whose colors survive to within its compression.
            let mut jpeg = Vec::new();
            let mut encoder = JpegEncoder::new_with_quality(&mut jpeg, 100);
            encoder.set_icc_profile(profile.encode().unwrap()).unwrap();
            DynamicImage::ImageRgba8(img.clone())
                .into_rgb8()
                .write_with_encoder(encoder)
                .unwrap();
            let p = decode(&jpeg).unwrap().get_pixel(20, 100).0;
            let want = meant(space, left);
            assert!(
                want.0.abs_diff(p[0]) < 4 && want.1.abs_diff(p[1]) < 4 && want.2.abs_diff(p[2]) < 4,
                "{space} JPEG: {p:?}"
            );
        }
    }

    #[test]
    fn plain_srgb_and_broken_profiles_change_nothing() {
        let img = RgbaImage::from_fn(256, 4, |x, y| {
            image::Rgba([
                x as u8,
                (255 - x) as u8,
                (x as u8).wrapping_mul(7),
                60 * y as u8 + 60,
            ])
        });
        assert_eq!(decode(&png(&img, None)).unwrap(), img);
        assert_eq!(
            decode(&png(&img, Some(ColorProfile::new_srgb()))).unwrap(),
            img
        );
        let mut broken = Vec::new();
        let mut encoder = PngEncoder::new(&mut broken);
        encoder.set_icc_profile(b"not a profile".to_vec()).unwrap();
        img.write_with_encoder(encoder).unwrap();
        assert_eq!(decode(&broken).unwrap(), img);
    }

    /// A photo a phone stored sideways is read, and shown, the way it was taken.
    #[test]
    fn a_picture_is_turned_as_its_exif_data_says() {
        let img = halves(40, 20, 20, [250, 0, 0, 255], [0, 0, 250, 255]);
        let mut jpeg = Vec::new();
        DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(img).into_rgb8())
            .write_to(&mut Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
            .unwrap();
        // Orientation 6 (turn a quarter clockwise), as the first segment after the start marker.
        let mut exif =
            b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0".to_vec();
        let mut turned = jpeg[..2].to_vec();
        turned.extend([0xff, 0xe1]);
        turned.extend((exif.len() as u16 + 2).to_be_bytes());
        turned.append(&mut exif);
        turned.extend_from_slice(&jpeg[2..]);
        assert_eq!(decode(&jpeg).unwrap().dimensions(), (40, 20));
        let image = decode(&turned).unwrap();
        assert_eq!(image.dimensions(), (20, 40));
        assert!(image.get_pixel(10, 5).0[0] > 200 && image.get_pixel(10, 35).0[2] > 200);
        let v = analyze("x.jpg", &turned, 16, YES).unwrap().metadata;
        assert_eq!((&v["width"], &v["height"]), (&json!(20), &json!(40)));
        assert!(check(&turned[..60]).is_err());
    }
}
