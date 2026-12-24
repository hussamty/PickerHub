//! Reads a color as people write it: any CSS color format, plus the HSV and CMYK text this app
//! copies. The interface reads the same formats (ui/src/lib/css-color.ts) and both are held to one
//! table, tests/fixtures/css-colors.json, so a value means the same color wherever it is entered.
use crate::color::Color;

#[derive(Clone, Debug, PartialEq)]
pub struct CssColor {
    pub color: Color,
    pub alpha: f64,
    /// The color lies outside sRGB: `color` keeps its lightness and hue and gives up chroma.
    pub clipped: bool,
    /// CSS reads the text as something surprising (`oklch(70 …)` is white): what was probably meant.
    pub meant: Option<(String, Color)>,
}

#[derive(Clone, Copy)]
struct Part<'a> {
    value: f64,
    percent: bool,
    unit: &'a str,
}
impl<'a> Part<'a> {
    fn read(raw: &'a str) -> Option<Self> {
        let text = raw.trim();
        if text == "none" {
            return Some(Self {
                value: 0.,
                percent: false,
                unit: "",
            });
        }
        // The number ends where its unit starts; an exponent belongs to the number.
        let bytes = text.as_bytes();
        let mut end = 0;
        while end < bytes.len() {
            let sign_or_digit = match bytes[end] {
                b'0'..=b'9' | b'.' => true,
                b'+' | b'-' => end == 0 || bytes[end - 1] == b'e',
                b'e' => {
                    let rest = &bytes[end + 1..];
                    let rest = rest
                        .strip_prefix(b"-")
                        .or(rest.strip_prefix(b"+"))
                        .unwrap_or(rest);
                    end > 0 && rest.first().is_some_and(u8::is_ascii_digit)
                }
                _ => false,
            };
            if !sign_or_digit {
                break;
            }
            end += 1;
        }
        let value: f64 = text[..end].parse().ok()?;
        let unit = &text[end..];
        let named = unit == "°" || unit.bytes().all(|b| b.is_ascii_lowercase());
        (value.is_finite() && (unit == "%" || named)).then_some(Self {
            value,
            percent: unit == "%",
            unit: if unit == "%" { "" } else { unit },
        })
    }
    /// A plain number, or a percentage of `whole`.
    fn number(self, whole: f64) -> Option<f64> {
        self.unit.is_empty().then_some(if self.percent {
            self.value / 100. * whole
        } else {
            self.value
        })
    }
    /// A percentage written with or without its sign, as 0..1: CSS reads `50` as 50% here.
    fn share(self) -> Option<f64> {
        self.unit.is_empty().then_some(self.value / 100.)
    }
    fn degrees(self) -> Option<f64> {
        if self.percent {
            return None;
        }
        Some(
            self.value
                * match self.unit {
                    "" | "deg" | "°" => 1.,
                    "grad" => 0.9,
                    "rad" => 180. / std::f64::consts::PI,
                    "turn" => 360.,
                    _ => return None,
                },
        )
    }
}

type Triple = [f64; 3];
type Matrix = [Triple; 3];
fn times(m: &Matrix, v: Triple) -> Triple {
    m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
}
// Matrices from CSS Color 4. XYZ is relative to D65 unless it says D50.
const P3: Matrix = [
    [0.4865709486482162, 0.26566769316909306, 0.1982172852343625],
    [0.2289745640697488, 0.6917385218365064, 0.079286914093745],
    [0., 0.04511338185890264, 1.043944368900976],
];
const A98: Matrix = [
    [0.5766690429101305, 0.1855582379065463, 0.1882286462349947],
    [0.29734497525053605, 0.6273635662554661, 0.07529145849399788],
    [0.02703136138641234, 0.07068885253582723, 0.9913375368376388],
];
const PROPHOTO_D50: Matrix = [
    [0.7977666449006423, 0.13518129740053308, 0.0313477341283922],
    [0.2880748288194013, 0.711835234241873, 0.00008993693872564],
    [0., 0., 0.8251046025104602],
];
const D50_TO_D65: Matrix = [
    [
        0.9554734527042182,
        -0.023098536874261423,
        0.0632593086610217,
    ],
    [
        -0.028369706963208136,
        1.0099954580058226,
        0.021041398966943008,
    ],
    [
        0.012314001688319899,
        -0.020507696433477912,
        1.3303659366080753,
    ],
];
const XYZ_TO_SRGB: Matrix = [
    [3.2409699419045226, -1.537383177570094, -0.4986107602930034],
    [-0.9692436362808796, 1.8759675015077202, 0.04155505740717559],
    [
        0.05563007969699366,
        -0.20397695888897652,
        1.0569715142428786,
    ],
];

fn signed(v: f64, f: impl Fn(f64) -> f64) -> f64 {
    if v < 0. { -f(-v) } else { f(v) }
}
fn to_linear(v: f64) -> f64 {
    signed(v, |a| {
        if a <= 0.04045 {
            a / 12.92
        } else {
            ((a + 0.055) / 1.055).powf(2.4)
        }
    })
}
fn to_srgb(v: f64) -> f64 {
    signed(v, |a| {
        if a <= 0.003_130_8 {
            12.92 * a
        } else {
            1.055 * a.powf(1. / 2.4) - 0.055
        }
    })
}
fn lab_to_linear(l: f64, a: f64, b: f64) -> Triple {
    let (k, e) = (24389. / 27., 216. / 24389.);
    let fy = (l + 16.) / 116.;
    let cube = |f: f64| {
        let c: f64 = f * f * f;
        if c > e { c } else { (116. * f - 16.) / k }
    };
    let y = if l > k * e { fy * fy * fy } else { l / k };
    let xyz = [
        cube(fy + a / 500.) * (0.3457 / 0.3585),
        y,
        cube(fy - b / 200.) * ((1. - 0.3457 - 0.3585) / 0.3585),
    ];
    times(&XYZ_TO_SRGB, times(&D50_TO_D65, xyz))
}
fn in_space(space: &str, c: Triple) -> Option<Triple> {
    Some(match space {
        "srgb" => c.map(to_linear),
        "srgb-linear" => c,
        "display-p3" => times(&XYZ_TO_SRGB, times(&P3, c.map(to_linear))),
        "a98-rgb" => {
            let light = c.map(|v| signed(v, |a| a.powf(563. / 256.)));
            times(&XYZ_TO_SRGB, times(&A98, light))
        }
        "prophoto-rgb" => {
            let light = c.map(|v| {
                signed(v, |a| {
                    if a <= 16. / 512. {
                        a / 16.
                    } else {
                        a.powf(1.8)
                    }
                })
            });
            times(
                &XYZ_TO_SRGB,
                times(&D50_TO_D65, times(&PROPHOTO_D50, light)),
            )
        }
        "xyz" | "xyz-d65" => times(&XYZ_TO_SRGB, c),
        "xyz-d50" => times(&XYZ_TO_SRGB, times(&D50_TO_D65, c)),
        _ => return None,
    })
}

fn byte(v: f64) -> u8 {
    (v.clamp(0., 1.) * 255.).round() as u8
}
fn rgb(c: Triple) -> Color {
    Color(byte(c[0]), byte(c[1]), byte(c[2]))
}
struct Read {
    color: Color,
    clipped: bool,
    meant: Option<(String, Color)>,
}
impl From<Color> for Read {
    fn from(color: Color) -> Self {
        Self {
            color,
            clipped: false,
            meant: None,
        }
    }
}
/// An OKLab color as sRGB, saying whether it had to give up chroma. Closer to the edge of sRGB than
/// half a step of an 8-bit channel is rounding, not a color outside it.
fn mapped(lab: Triple) -> Read {
    let (l, chroma) = (lab[0], lab[1].hypot(lab[2]));
    if l >= 1. || l <= 0. {
        let end = if l >= 1. { 255 } else { 0 };
        return Color(end, end, end).into();
    }
    let edge = 0.5 / 255.;
    let clipped = !Color::oklab_linear(lab)
        .map(to_srgb)
        .iter()
        .all(|v| (-edge..=1. + edge).contains(v));
    let color = if clipped {
        Color::from_oklch_mapped(l, chroma, lab[2].atan2(lab[1]).to_degrees())
    } else {
        Color::from_oklab(lab)
    };
    Read {
        color,
        clipped,
        meant: None,
    }
}
fn polar(l: f64, c: f64, h: f64) -> Triple {
    let (s, co) = h.to_radians().sin_cos();
    [l, c.max(0.) * co, c.max(0.) * s]
}
fn hsv(h: f64, s: f64, v: f64) -> Triple {
    let (s, v) = (s.clamp(0., 1.), v.clamp(0., 1.));
    let h = h.rem_euclid(360.) / 60.;
    let c = v * s;
    let x = c * (1. - (h % 2. - 1.).abs());
    let [r, g, b] = match h as u8 {
        0 => [c, x, 0.],
        1 => [x, c, 0.],
        2 => [0., c, x],
        3 => [0., x, c],
        4 => [x, 0., c],
        _ => [c, 0., x],
    };
    [r + v - c, g + v - c, b + v - c]
}
fn hsl(h: f64, s: f64, l: f64) -> Triple {
    let (s, l) = (s.clamp(0., 1.), l.clamp(0., 1.));
    // The same color as HSV: V = L + S·min(L, 1 − L).
    let v = l + s * l.min(1. - l);
    hsv(h, if v == 0. { 0. } else { 2. * (1. - l / v) }, v)
}
/// Values from 0 to 1 where CSS expects 0 to 100 or 255: a habit from code, not from CSS.
fn fractions(p: &[Part]) -> bool {
    p.iter()
        .all(|x| !x.percent && (0.0..=1.0).contains(&x.value))
        && p.iter().any(|x| x.value > 0. && x.value < 1.)
}
/// A number for a suggested rewrite: at most four decimals, without trailing zeros.
fn short(v: f64) -> String {
    let text = format!("{v:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn function(name: &str, p: &[Part], raw: &[&str]) -> Option<Read> {
    Some(match name {
        "rgb" | "rgba" => {
            let c = [p[0].number(255.)?, p[1].number(255.)?, p[2].number(255.)?];
            let meant = fractions(p).then(|| {
                let whole = [p[0].value, p[1].value, p[2].value].map(|v| byte(v).to_string());
                (
                    format!("rgb({})", whole.join(" ")),
                    rgb([p[0].value, p[1].value, p[2].value]),
                )
            });
            Read {
                meant,
                ..rgb(c.map(|v| v / 255.)).into()
            }
        }
        "hsl" | "hsla" => {
            let h = p[0].degrees()?;
            let meant = fractions(&p[1..]).then(|| {
                let (s, l) = (p[1].value, p[2].value);
                (
                    format!("hsl({} {}% {}%)", raw[0], short(s * 100.), short(l * 100.)),
                    rgb(hsl(h, s, l)),
                )
            });
            Read {
                meant,
                ..rgb(hsl(h, p[1].share()?, p[2].share()?)).into()
            }
        }
        "hsv" | "hsva" | "hsb" => rgb(hsv(p[0].degrees()?, p[1].share()?, p[2].share()?)).into(),
        "hwb" => {
            let h = p[0].degrees()?;
            let (w, b) = (p[1].share()?.clamp(0., 1.), p[2].share()?.clamp(0., 1.));
            if w + b >= 1. {
                return Some(rgb([w / (w + b); 3]).into());
            }
            rgb(hsl(h, 1., 0.5).map(|v| v * (1. - w - b) + w)).into()
        }
        "lab" => linear(lab_to_linear(
            p[0].number(100.)?,
            p[1].number(125.)?,
            p[2].number(125.)?,
        )),
        "lch" => {
            let [l, a, b] = polar(p[0].number(100.)?, p[1].number(150.)?, p[2].degrees()?);
            linear(lab_to_linear(l, a, b))
        }
        "oklab" | "oklch" => {
            let at = |l: f64| {
                Some(mapped(if name == "oklab" {
                    [l, p[1].number(0.4)?, p[2].number(0.4)?]
                } else {
                    polar(l, p[1].number(0.4)?, p[2].degrees()?)
                }))
            };
            let read = at(p[0].number(1.)?)?;
            // Lightness runs from 0 to 1 here, so 70 is white; almost everyone means 70%.
            if p[0].percent || p[0].value <= 1. || p[0].value > 100. {
                return Some(read);
            }
            Read {
                meant: Some((
                    format!("{name}({}% {} {})", raw[0], raw[1], raw[2]),
                    at(p[0].value / 100.)?.color,
                )),
                ..read
            }
        }
        "cmyk" | "device-cmyk" => {
            let mut ink = [0.; 4];
            for (ink, part) in ink.iter_mut().zip(p) {
                *ink = part.share()?.clamp(0., 1.);
            }
            let [c, m, y, k] = ink;
            rgb([c, m, y].map(|v| (1. - v) * (1. - k))).into()
        }
        _ => return None,
    })
}
fn linear(c: Triple) -> Read {
    mapped(Color::linear_oklab(c))
}

/// Reads a color, or returns `None` when the text is not one.
pub fn read(input: &str) -> Option<CssColor> {
    let text = input.trim();
    let text = text.strip_suffix(';').unwrap_or(text).trim();
    let lower = text.to_lowercase();
    let opaque = |color| CssColor {
        color,
        alpha: 1.,
        clipped: false,
        meant: None,
    };
    if lower == "transparent" {
        return Some(CssColor {
            alpha: 0.,
            ..opaque(Color(0, 0, 0))
        });
    }
    if let Ok(i) = NAMES.binary_search_by(|(name, _)| (*name).cmp(lower.as_str())) {
        return Some(opaque(Color::unpack(NAMES[i].1)));
    }
    let digits = lower.strip_prefix('#').unwrap_or(&lower);
    if matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        let full: String = if digits.len() < 6 {
            digits.chars().flat_map(|c| [c, c]).collect()
        } else {
            digits.to_string()
        };
        let color = Color::unpack(u32::from_str_radix(&full[..6], 16).ok()?);
        let alpha = match full.get(6..8) {
            Some(a) => f64::from(u8::from_str_radix(a, 16).ok()?) / 255.,
            None => 1.,
        };
        return Some(CssColor {
            alpha,
            ..opaque(color)
        });
    }

    let call = lower.strip_suffix(')').and_then(|s| s.split_once('('));
    let (name, inner) = match call {
        Some((name, inner))
            if !inner.contains(['(', ')'])
                && name.starts_with(|c: char| c.is_ascii_lowercase())
                && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') =>
        {
            (name, inner)
        }
        Some(_) => return None,
        // Text this app copies has no function name: "210°, 67%, 60%" is HSV and four percentages
        // are CMYK.
        None => {
            let loose: Vec<&str> = lower.split(',').map(str::trim).collect();
            let shares = |list: &[&str]| list.iter().all(|s| s.ends_with('%'));
            match loose.len() {
                3 if loose[0].ends_with('°') && shares(&loose[1..]) => ("hsv", lower.as_str()),
                4 if shares(&loose) => ("cmyk", lower.as_str()),
                _ => return None,
            }
        }
    };
    let (main, mut opacity) = match inner.split_once('/') {
        Some((main, alpha)) => (main, Some(alpha)),
        None => (inner, None),
    };
    let mut raw: Vec<&str> = if main.contains(',') {
        main.split(',').map(str::trim).collect()
    } else {
        main.split_whitespace().collect()
    };
    let space = if name == "color" {
        if raw.is_empty() {
            return None;
        }
        Some(raw.remove(0))
    } else {
        None
    };
    let channels = if matches!(name, "cmyk" | "device-cmyk") {
        4
    } else {
        3
    };
    if opacity.is_none() && raw.len() == channels + 1 {
        opacity = raw.pop();
    }
    let parts: Vec<Part> = raw.iter().map(|s| Part::read(s)).collect::<Option<_>>()?;
    if parts.len() != channels {
        return None;
    }
    let alpha = match opacity {
        Some(a) => Part::read(a)?.number(1.)?.clamp(0., 1.),
        None => 1.,
    };
    let found = match space {
        Some(space) => {
            let c = [
                parts[0].number(1.)?,
                parts[1].number(1.)?,
                parts[2].number(1.)?,
            ];
            linear(in_space(space, c)?)
        }
        None => function(name, &parts, &raw)?,
    };
    Some(CssColor {
        color: found.color,
        alpha,
        clipped: found.clipped,
        meant: found.meant,
    })
}

/// The CSS named colors, in order.
const NAMES: [(&str, u32); 148] = [
    ("aliceblue", 0xF0F8FF),
    ("antiquewhite", 0xFAEBD7),
    ("aqua", 0x00FFFF),
    ("aquamarine", 0x7FFFD4),
    ("azure", 0xF0FFFF),
    ("beige", 0xF5F5DC),
    ("bisque", 0xFFE4C4),
    ("black", 0x000000),
    ("blanchedalmond", 0xFFEBCD),
    ("blue", 0x0000FF),
    ("blueviolet", 0x8A2BE2),
    ("brown", 0xA52A2A),
    ("burlywood", 0xDEB887),
    ("cadetblue", 0x5F9EA0),
    ("chartreuse", 0x7FFF00),
    ("chocolate", 0xD2691E),
    ("coral", 0xFF7F50),
    ("cornflowerblue", 0x6495ED),
    ("cornsilk", 0xFFF8DC),
    ("crimson", 0xDC143C),
    ("cyan", 0x00FFFF),
    ("darkblue", 0x00008B),
    ("darkcyan", 0x008B8B),
    ("darkgoldenrod", 0xB8860B),
    ("darkgray", 0xA9A9A9),
    ("darkgreen", 0x006400),
    ("darkgrey", 0xA9A9A9),
    ("darkkhaki", 0xBDB76B),
    ("darkmagenta", 0x8B008B),
    ("darkolivegreen", 0x556B2F),
    ("darkorange", 0xFF8C00),
    ("darkorchid", 0x9932CC),
    ("darkred", 0x8B0000),
    ("darksalmon", 0xE9967A),
    ("darkseagreen", 0x8FBC8F),
    ("darkslateblue", 0x483D8B),
    ("darkslategray", 0x2F4F4F),
    ("darkslategrey", 0x2F4F4F),
    ("darkturquoise", 0x00CED1),
    ("darkviolet", 0x9400D3),
    ("deeppink", 0xFF1493),
    ("deepskyblue", 0x00BFFF),
    ("dimgray", 0x696969),
    ("dimgrey", 0x696969),
    ("dodgerblue", 0x1E90FF),
    ("firebrick", 0xB22222),
    ("floralwhite", 0xFFFAF0),
    ("forestgreen", 0x228B22),
    ("fuchsia", 0xFF00FF),
    ("gainsboro", 0xDCDCDC),
    ("ghostwhite", 0xF8F8FF),
    ("gold", 0xFFD700),
    ("goldenrod", 0xDAA520),
    ("gray", 0x808080),
    ("green", 0x008000),
    ("greenyellow", 0xADFF2F),
    ("grey", 0x808080),
    ("honeydew", 0xF0FFF0),
    ("hotpink", 0xFF69B4),
    ("indianred", 0xCD5C5C),
    ("indigo", 0x4B0082),
    ("ivory", 0xFFFFF0),
    ("khaki", 0xF0E68C),
    ("lavender", 0xE6E6FA),
    ("lavenderblush", 0xFFF0F5),
    ("lawngreen", 0x7CFC00),
    ("lemonchiffon", 0xFFFACD),
    ("lightblue", 0xADD8E6),
    ("lightcoral", 0xF08080),
    ("lightcyan", 0xE0FFFF),
    ("lightgoldenrodyellow", 0xFAFAD2),
    ("lightgray", 0xD3D3D3),
    ("lightgreen", 0x90EE90),
    ("lightgrey", 0xD3D3D3),
    ("lightpink", 0xFFB6C1),
    ("lightsalmon", 0xFFA07A),
    ("lightseagreen", 0x20B2AA),
    ("lightskyblue", 0x87CEFA),
    ("lightslategray", 0x778899),
    ("lightslategrey", 0x778899),
    ("lightsteelblue", 0xB0C4DE),
    ("lightyellow", 0xFFFFE0),
    ("lime", 0x00FF00),
    ("limegreen", 0x32CD32),
    ("linen", 0xFAF0E6),
    ("magenta", 0xFF00FF),
    ("maroon", 0x800000),
    ("mediumaquamarine", 0x66CDAA),
    ("mediumblue", 0x0000CD),
    ("mediumorchid", 0xBA55D3),
    ("mediumpurple", 0x9370DB),
    ("mediumseagreen", 0x3CB371),
    ("mediumslateblue", 0x7B68EE),
    ("mediumspringgreen", 0x00FA9A),
    ("mediumturquoise", 0x48D1CC),
    ("mediumvioletred", 0xC71585),
    ("midnightblue", 0x191970),
    ("mintcream", 0xF5FFFA),
    ("mistyrose", 0xFFE4E1),
    ("moccasin", 0xFFE4B5),
    ("navajowhite", 0xFFDEAD),
    ("navy", 0x000080),
    ("oldlace", 0xFDF5E6),
    ("olive", 0x808000),
    ("olivedrab", 0x6B8E23),
    ("orange", 0xFFA500),
    ("orangered", 0xFF4500),
    ("orchid", 0xDA70D6),
    ("palegoldenrod", 0xEEE8AA),
    ("palegreen", 0x98FB98),
    ("paleturquoise", 0xAFEEEE),
    ("palevioletred", 0xDB7093),
    ("papayawhip", 0xFFEFD5),
    ("peachpuff", 0xFFDAB9),
    ("peru", 0xCD853F),
    ("pink", 0xFFC0CB),
    ("plum", 0xDDA0DD),
    ("powderblue", 0xB0E0E6),
    ("purple", 0x800080),
    ("rebeccapurple", 0x663399),
    ("red", 0xFF0000),
    ("rosybrown", 0xBC8F8F),
    ("royalblue", 0x4169E1),
    ("saddlebrown", 0x8B4513),
    ("salmon", 0xFA8072),
    ("sandybrown", 0xF4A460),
    ("seagreen", 0x2E8B57),
    ("seashell", 0xFFF5EE),
    ("sienna", 0xA0522D),
    ("silver", 0xC0C0C0),
    ("skyblue", 0x87CEEB),
    ("slateblue", 0x6A5ACD),
    ("slategray", 0x708090),
    ("slategrey", 0x708090),
    ("snow", 0xFFFAFA),
    ("springgreen", 0x00FF7F),
    ("steelblue", 0x4682B4),
    ("tan", 0xD2B48C),
    ("teal", 0x008080),
    ("thistle", 0xD8BFD8),
    ("tomato", 0xFF6347),
    ("turquoise", 0x40E0D0),
    ("violet", 0xEE82EE),
    ("wheat", 0xF5DEB3),
    ("white", 0xFFFFFF),
    ("whitesmoke", 0xF5F5F5),
    ("yellow", 0xFFFF00),
    ("yellowgreen", 0x9ACD32),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn colors_are_read_as_the_interface_reads_them() {
        let table: Value =
            serde_json::from_str(include_str!("../tests/fixtures/css-colors.json")).unwrap();
        for row in table["valid"].as_array().unwrap() {
            let text = row["text"].as_str().unwrap();
            let c = read(text).unwrap_or_else(|| panic!("{text} was refused"));
            assert_eq!(c.color.hex(), row["hex"].as_str().unwrap(), "{text}");
            let alpha = row["alpha"].as_f64().unwrap();
            assert!((c.alpha - alpha).abs() < 1e-4, "{text}: alpha {}", c.alpha);
            assert_eq!(
                c.clipped,
                row["clipped"].as_bool().unwrap_or(false),
                "{text}"
            );
            let meant = c
                .meant
                .map(|(text, color)| serde_json::json!({"text": text, "hex": color.hex()}));
            assert_eq!(meant.unwrap_or(Value::Null), row["meant"], "{text}");
        }
        for text in table["invalid"].as_array().unwrap() {
            assert_eq!(read(text.as_str().unwrap()), None, "{text}");
        }
    }
    #[test]
    fn the_names_are_the_interfaces_names() {
        let names: std::collections::BTreeMap<String, String> =
            serde_json::from_str(include_str!("../ui/src/lib/css-names.json")).unwrap();
        assert_eq!(names.len(), NAMES.len());
        for (name, value) in NAMES {
            assert_eq!(names[name], Color::unpack(value).hex());
        }
    }
}
