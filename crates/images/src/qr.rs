//! QR codes: a small palette for another device to read off the screen, and palettes read from a camera or a
//! picture. A code holds plain text, the palette's name and then its colors one to a line, so any phone's own
//! camera shows it and nothing has to be installed to use it.
use image::RgbaImage;
use qrcodegen::{QrCode, QrCodeEcc};
use rqrr::PreparedImage;

/// More make a code that phones read slowly, or not at all, from a screen; a file carries any number.
pub const MAX_COLORS: usize = 24;
/// The longer side a picture is searched at: enough for a code that fills a tenth of a photo.
const SIDE: u32 = 1400;

/// A code as its squares: how many there are each way, and the dark ones as an SVG path, one unit to a square.
#[derive(Debug, PartialEq)]
pub struct Code {
    pub size: i32,
    pub path: String,
}
/// What a palette's code says.
pub fn palette_text(name: &str, colors: &[String]) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut lines = vec![name];
    lines.extend(colors.iter().map(|c| c.to_ascii_uppercase()));
    lines.join("\n")
}
/// The code for a text, with enough repeated for a screen with a glare on it. None when it is too long.
pub fn write(text: &str) -> Option<Code> {
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let mut path = String::new();
    for y in 0..code.size() {
        let mut x = 0;
        while x < code.size() {
            let start = x;
            while x < code.size() && code.get_module(x, y) {
                x += 1;
            }
            if x > start {
                path += &format!("M{start} {y}h{}v1H{start}z", x - start);
            }
            x += 1;
        }
    }
    Some(Code {
        size: code.size(),
        path,
    })
}

/// The texts of the codes in a grey picture, given as one byte for each of its `w` by `h` pixels.
pub fn read_grey(w: usize, h: usize, grey: &[u8]) -> Vec<String> {
    if w == 0 || h == 0 || grey.len() != w * h {
        return Vec::new();
    }
    let mut picture = PreparedImage::prepare_from_greyscale(w, h, |x, y| grey[y * w + x]);
    let grids = picture.detect_grids();
    grids
        .iter()
        .filter_map(|g| Some(g.decode().ok()?.1))
        .collect()
}
/// The same for any picture.
pub fn read(rgba: &RgbaImage) -> Vec<String> {
    let long = rgba.width().max(rgba.height());
    let smaller;
    let rgba = if long > SIDE {
        let to = |v: u32| (u64::from(v) * u64::from(SIDE) / u64::from(long)).max(1) as u32;
        smaller = image::imageops::thumbnail(rgba, to(rgba.width()), to(rgba.height()));
        &smaller
    } else {
        rgba
    };
    let grey: Vec<u8> = rgba
        .pixels()
        .map(|p| {
            let [r, g, b, a] = p.0.map(u32::from);
            // What is see-through lies on white, as a code does.
            let v = (r * 299 + g * 587 + b * 114) / 1000;
            ((v * a + 255 * (255 - a)) / 255) as u8
        })
        .collect();
    read_grey(rgba.width() as usize, rgba.height() as usize, &grey)
}

/// The palette a code's text holds: every color in it, and its first line for a name when that is not one of
/// them. Codes made by others are read too, as long as they write their colors as `#RRGGBB` or `RRGGBB`.
pub fn palette_in(text: &str) -> Option<(String, Vec<String>)> {
    let codes = |line: &str, bare: bool| -> Vec<String> {
        line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .filter_map(|word| match word.strip_prefix('#') {
                Some(hex) => Some(hex),
                None => bare.then_some(word),
            })
            .filter(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(|hex| format!("#{}", hex.to_ascii_uppercase()))
            .collect()
    };
    let mut colors = codes(text, false);
    if colors.is_empty() {
        colors = codes(text, true);
    }
    colors.truncate(MAX_COLORS);
    let first = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    let named = codes(first, true).is_empty();
    let name = if named {
        first.chars().take(100).collect()
    } else {
        String::new()
    };
    (!colors.is_empty()).then_some((name, colors))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// The code as a screen shows it, in a picture with something around it.
    fn drawn(code: &Code, unit: u32, ink: [u8; 3]) -> RgbaImage {
        let side = (code.size as u32 + 8) * unit;
        let mut out = RgbaImage::from_pixel(side + 120, side + 60, Rgba([90, 130, 170, 255]));
        for y in 0..side {
            for x in 0..side {
                out.put_pixel(x + 40, y + 20, Rgba([255, 255, 255, 255]));
            }
        }
        for run in code.path.split('M').skip(1) {
            let (x, rest) = run.split_once(' ').unwrap();
            let (y, rest) = rest.split_once('h').unwrap();
            let (long, _) = rest.split_once('v').unwrap();
            let [x, y, long] = [x, y, long].map(|n| n.parse::<u32>().unwrap());
            for dy in 0..unit {
                for dx in 0..long * unit {
                    out.put_pixel(
                        40 + (x + 4) * unit + dx,
                        20 + (y + 4) * unit + dy,
                        Rgba([ink[0], ink[1], ink[2], 255]),
                    );
                }
            }
        }
        out
    }
    #[test]
    fn a_palette_crosses_from_screen_to_camera() {
        let colors: Vec<String> = (0..MAX_COLORS)
            .map(|i| format!("#{:02x}8F{:02X}", i * 9, 255 - i * 7))
            .collect();
        for name in ["Harbour", "ميناء المساء 🌊", "  two\n lines "] {
            let code = write(&palette_text(name, &colors)).unwrap();
            let seen = read(&drawn(&code, 5, [17, 17, 17]));
            assert_eq!(seen.len(), 1, "{name}");
            let (read_name, read_colors) = palette_in(&seen[0]).unwrap();
            assert_eq!(
                read_name,
                name.split_whitespace().collect::<Vec<_>>().join(" ")
            );
            assert_eq!(read_colors.len(), MAX_COLORS);
            assert_eq!(read_colors[1], "#098FF8");
        }
        assert!(write(&"x".repeat(4000)).is_none());
    }
    #[test]
    fn a_large_photo_is_searched_too() {
        let code = write(&palette_text("Sea", &["#1C63C7".into()])).unwrap();
        let photo = drawn(&code, 60, [30, 25, 20]);
        assert!(photo.width() > SIDE);
        assert_eq!(read(&photo).len(), 1);
        assert!(read(&RgbaImage::from_pixel(300, 200, Rgba([9, 9, 9, 255]))).is_empty());
        assert!(read_grey(10, 10, &[0; 5]).is_empty());
    }
    #[test]
    fn codes_from_elsewhere() {
        let read = |text: &str| palette_in(text);
        let two = |name: &str| Some((name.to_string(), vec!["#1C63C7".into(), "#E7B93F".into()]));
        assert_eq!(read("Harbour\n#1c63c7\n#E7B93F"), two("Harbour"));
        assert_eq!(read("#1C63C7 #E7B93F"), two(""));
        assert_eq!(read("1C63C7-E7B93F"), two(""));
        assert_eq!(read("Harbour #1 \r\n #1C63C7,#E7B93F"), two("Harbour #1"));
        assert_eq!(read("https://example.com/menu"), None);
        assert_eq!(read(""), None);
        // A word of six letters that could be a number is no color beside real ones.
        assert_eq!(
            read("facade\n#1C63C7").unwrap(),
            ("".to_string(), vec!["#1C63C7".to_string()])
        );
    }
}
