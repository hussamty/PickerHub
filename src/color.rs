//! Opaque sRGB colors. Hue is expressed in degrees, saturation and lightness in 0..1.
use serde_json::{Value, json};

/// The steps of an OKLCH lightness scale, 50 (lightest) to 950: the `scale.css` export and Theme
/// Forge's shades both use these, so a shade in a theme is a shade in the exported scale.
pub const TONE_STEPS: [(u16, f64); 11] = [
    (50, 0.97),
    (100, 0.94),
    (200, 0.88),
    (300, 0.80),
    (400, 0.72),
    (500, 0.63),
    (600, 0.54),
    (700, 0.45),
    (800, 0.36),
    (900, 0.27),
    (950, 0.18),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub u8, pub u8, pub u8);

/// The most chroma sRGB can show at an OKLCH lightness and hue.
pub fn max_chroma(l: f64, h: f64) -> f64 {
    let (s, co) = h.to_radians().sin_cos();
    let (mut low, mut high) = (0., 0.4);
    for _ in 0..24 {
        let mid = (low + high) / 2.;
        if Color::oklab_linear([l, mid * co, mid * s])
            .iter()
            .all(|v| (-1e-6..=1. + 1e-6).contains(v))
        {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

impl Color {
    pub fn unpack(n: u32) -> Self {
        Self((n >> 16) as u8, (n >> 8) as u8, n as u8)
    }
    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }
    fn channels(self) -> [f64; 3] {
        [self.0, self.1, self.2].map(|c| c as f64 / 255.)
    }
    pub fn hs(self) -> (f64, f64, f64, f64, f64) {
        let [r, g, b] = self.channels();
        let hi = r.max(g).max(b);
        let lo = r.min(g).min(b);
        let d = hi - lo;
        let l = (hi + lo) / 2.;
        if d == 0. {
            return (0., 0., l, 0., hi);
        }
        let h = if hi == r {
            (g - b) / d
        } else if hi == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        (
            (h * 60.).rem_euclid(360.),
            d / (1. - (2. * l - 1.).abs()),
            l,
            d / hi,
            hi,
        )
    }
    pub fn from_hsl(h: f64, s: f64, l: f64) -> Self {
        let c = (1. - (2. * l - 1.).abs()) * s;
        let h = h.rem_euclid(360.) / 60.;
        let x = c * (1. - (h % 2. - 1.).abs());
        let channels = match h as u8 {
            0 => [c, x, 0.],
            1 => [x, c, 0.],
            2 => [0., c, x],
            3 => [0., x, c],
            4 => [x, 0., c],
            _ => [c, 0., x],
        };
        let [r, g, b] = channels.map(|v| ((v + l - c / 2.) * 255.).round() as u8);
        Self(r, g, b)
    }
    pub fn luminance(self) -> f64 {
        let [r, g, b] = self.channels().map(|v| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    /// OKLab coordinates: equal distances look about equally different, which RGB distances do not.
    pub fn oklab(self) -> [f64; 3] {
        Self::linear_oklab(self.channels().map(|v| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }))
    }
    /// OKLab from linear-light sRGB; channels outside 0..1 are colors outside sRGB.
    pub(crate) fn linear_oklab([r, g, b]: [f64; 3]) -> [f64; 3] {
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        [
            0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
            1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
            0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
        ]
    }
    /// Linear-light sRGB channels for OKLab coordinates, before any clipping: a channel outside
    /// 0..1 means the color lies outside sRGB.
    pub(crate) fn oklab_linear([l, a, b]: [f64; 3]) -> [f64; 3] {
        let l_ = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
        let m_ = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
        let s_ = l - 0.089_484_177_5 * a - 1.291_485_548 * b;
        let (l3, m3, s3) = (l_.powi(3), m_.powi(3), s_.powi(3));
        [
            4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3,
            -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3,
            -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701 * s3,
        ]
    }
    /// The sRGB color nearest to OKLab coordinates, clipping anything outside sRGB.
    pub fn from_oklab(lab: [f64; 3]) -> Self {
        let linear = Self::oklab_linear(lab);
        let [r, g, b] = linear.map(|v| {
            let v = v.clamp(0., 1.);
            let srgb = if v <= 0.003_130_8 {
                12.92 * v
            } else {
                1.055 * v.powf(1. / 2.4) - 0.055
            };
            (srgb * 255.).round().clamp(0., 255.) as u8
        });
        Self(r, g, b)
    }
    pub fn from_oklch(l: f64, c: f64, h: f64) -> Self {
        let (s, co) = h.to_radians().sin_cos();
        Self::from_oklab([l, c * co, c * s])
    }
    /// The sRGB color for OKLCH coordinates, keeping lightness and hue and giving up only as much
    /// chroma as sRGB requires (the CSS Color 4 reduction), where `from_oklch` would clip channels
    /// and shift the hue.
    pub fn from_oklch_mapped(l: f64, c: f64, h: f64) -> Self {
        let l = l.clamp(0., 1.);
        let c = c.max(0.);
        let (s, co) = h.to_radians().sin_cos();
        let inside = |c: f64| {
            Self::oklab_linear([l, c * co, c * s])
                .iter()
                .all(|v| (-1e-6..=1. + 1e-6).contains(v))
        };
        if inside(c) {
            return Self::from_oklch(l, c, h);
        }
        let (mut low, mut high) = (0., c);
        for _ in 0..24 {
            let mid = (low + high) / 2.;
            if inside(mid) {
                low = mid;
            } else {
                high = mid;
            }
        }
        Self::from_oklch(l, low, h)
    }
    /// How different two colors look: the distance between them in OKLab. About 0.02 is the
    /// smallest difference a person notices side by side.
    pub fn delta_e(self, other: Self) -> f64 {
        let (a, b) = (self.oklab(), other.oklab());
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }
    /// APCA W3 0.0.98G-4g lightness contrast (Lc) of text `fg` on background `bg`: positive for dark
    /// text on a light background, negative for light text on a dark one. The same constants as the
    /// interface's `contrastAPCA` (ui/src/lib/color-tools.ts); tests/fixtures/contrast.json keeps them in step.
    pub fn apca(bg: Self, fg: Self) -> f64 {
        let screen = |c: Self| {
            let [r, g, b] = c.channels().map(|v| v.powf(2.4));
            let y = r * 0.212_672_9 + g * 0.715_152_2 + b * 0.072_175;
            if y >= 0.022 {
                y
            } else {
                y + (0.022 - y).powf(1.414)
            }
        };
        let (back, text) = (screen(bg), screen(fg));
        if (back - text).abs() < 0.0005 {
            return 0.;
        }
        let c = if back > text {
            (back.powf(0.56) - text.powf(0.57)) * 1.14
        } else {
            (back.powf(0.65) - text.powf(0.62)) * 1.14
        };
        if c.abs() < 0.1 {
            return 0.;
        }
        (if c > 0. { c - 0.027 } else { c + 0.027 }) * 100.
    }
    pub fn ratio(self, other: Self) -> f64 {
        let a = self.luminance();
        let b = other.luminance();
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    pub fn ink(self) -> Self {
        if self.ratio(Self(0, 0, 0)) >= self.ratio(Self(255, 255, 255)) {
            Self(0, 0, 0)
        } else {
            Self(255, 255, 255)
        }
    }
    pub fn mix(self, other: Self, t: f64) -> Self {
        let f = |a: u8, b: u8| (a as f64 * (1. - t) + b as f64 * t).round() as u8;
        Self(f(self.0, other.0), f(self.1, other.1), f(self.2, other.2))
    }
    pub fn suggestion(self, bg: Self) -> Self {
        if self.ratio(bg) >= 4.5 {
            return self;
        }
        let end = bg.ink();
        (1..=255)
            .map(|step| self.mix(end, step as f64 / 255.))
            .find(|c| c.ratio(bg) >= 4.5)
            .unwrap_or(end)
    }
    /// `hsl()` with one decimal where it is needed: the least that gives the same color back, for every one
    /// of them. The interface writes it the same way (`formatsForHex` in ui/src/lib/color-tools.ts).
    pub fn hsl_text(self) -> String {
        let (h, s, l, _, _) = self.hs();
        let tenth = |v: f64| {
            let n = (v * 10.).round() / 10.;
            if n.fract() == 0. {
                format!("{n:.0}")
            } else {
                format!("{n:.1}")
            }
        };
        let hue = tenth(h);
        let hue = if hue == "360" { "0" } else { &hue };
        format!("hsl({hue}, {}%, {}%)", tenth(s * 100.), tenth(l * 100.))
    }
    pub fn describe(self) -> Value {
        let (h, _, _, sv, v) = self.hs();
        let h = h.round() as i32 % 360;
        let pct = |a: f64| (100. * a).round() as i32;
        let [r, g, b] = self.channels();
        let cmy = |a: f64| if v == 0. { 0 } else { pct(1. - a / v) };
        let hsv = format!("{h}°, {}%, {}%", pct(sv), pct(v));
        // Name, family and shade all come from the one perceptual classifier, in OKLCH.
        let name = crate::names::name(self);
        let previous = crate::names::previous(self);
        let (ok_l, chroma, hue) = crate::names::oklch(self);
        let shade = if ok_l < 0.42 {
            "داكن"
        } else if ok_l >= 0.70 {
            "فاتح"
        } else {
            "متوسط السطوع"
        };
        let tone = match name.tone {
            crate::names::Tone::Neutral => "neutral",
            crate::names::Tone::Tinted => "tinted",
            crate::names::Tone::Chromatic => "chromatic",
        };
        let oklch = format!("oklch({:.2}% {:.5} {:.2})", ok_l * 100., chroma, hue);
        json!({"hex":self.hex(),"name":name.arabic,"english":name.english,"reference":Color::unpack(name.reference).hex(),
        "base":name.family.arabic(),"family":name.family.english(),"tone":tone,"previous":{"name":previous.0,"english":previous.1},"shade":shade,"hue":h,
        "ink":self.ink().hex(),"formats":{"HEX":self.hex(),"RGB":format!("rgb({}, {}, {})",self.0,self.1,self.2),
        "RGBA":format!("rgba({}, {}, {}, 1)",self.0,self.1,self.2),"HSL":self.hsl_text(),
        "HSV":hsv,"HSB":hsv,"OKLCH":oklch,"CMYK":format!("{}%, {}%, {}%, {}%",cmy(r),cmy(g),cmy(b),pct(1.-v))}})
    }
    /// Colors that go with this one. The hue turns in OKLCH, where a turn keeps the lightness people see:
    /// turned in HSL, a yellow and its blue have the same number and nothing like the same brightness.
    pub fn harmonies(self, kind: u32) -> Vec<String> {
        let (l, c, h) = crate::names::oklch(self);
        let rot = |angle: f64| Self::from_oklch_mapped(l, c, h + angle);
        let colors = match kind {
            0 => vec![rot(-60.), rot(-30.), self, rot(30.), rot(60.)],
            1 => vec![self, rot(180.)],
            2 => vec![self, rot(120.), rot(240.)],
            3 => vec![self, rot(150.), rot(210.)],
            4 => vec![
                self.mix(Self(0, 0, 0), 0.55),
                self.mix(Self(0, 0, 0), 0.28),
                self,
                self.mix(Self(255, 255, 255), 0.32),
                self.mix(Self(255, 255, 255), 0.65),
            ],
            6 => vec![self, rot(90.), rot(180.), rot(270.)],
            7 => vec![self, rot(60.), rot(180.), rot(240.)],
            _ => vec![self, self.ink(), self.suggestion(self)],
        };
        colors.into_iter().map(|c| c.hex()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(s: &str) -> Color {
        Color::unpack(u32::from_str_radix(&s[1..], 16).unwrap())
    }
    #[test]
    fn copied_hsl_converts_back_to_the_same_color() {
        for r in (0..=255).step_by(3) {
            for g in (0..=255).step_by(5) {
                for b in 0..=255 {
                    let c = Color(r, g, b);
                    let text = c.hsl_text();
                    let back = crate::css_color::read(&text).map(|x| x.color);
                    assert_eq!(back, Some(c), "{} as {text}", c.hex());
                }
            }
        }
        assert_eq!(hex("#336699").hsl_text(), "hsl(210, 50%, 40%)");
        assert_eq!(hex("#87CEEB").hsl_text(), "hsl(197.4, 71.4%, 72.5%)");
        assert_eq!(hex("#FF0001").hsl_text(), "hsl(359.8, 100%, 50%)");
    }
    #[test]
    fn contrast_matches_the_interface_reference() {
        // The same table the interface's tests read (ui/src/lib/color-tools.test.ts).
        let table: Value =
            serde_json::from_str(include_str!("../tests/fixtures/contrast.json")).unwrap();
        for row in table["pairs"].as_array().unwrap() {
            let (bg, fg) = (
                hex(row["background"].as_str().unwrap()),
                hex(row["foreground"].as_str().unwrap()),
            );
            let wcag = row["wcag"].as_f64().unwrap();
            let lc = row["apca"].as_f64().unwrap();
            assert!(
                (bg.ratio(fg) - wcag).abs() < 1e-5,
                "{row}: WCAG {}",
                bg.ratio(fg)
            );
            assert!(
                (Color::apca(bg, fg) - lc).abs() < 1e-5,
                "{row}: APCA {}",
                Color::apca(bg, fg)
            );
        }
    }
    #[test]
    fn mapped_oklch_keeps_lightness_and_hue_inside_srgb() {
        for h in (0..360).step_by(15) {
            for l in [0.15, 0.3, 0.55, 0.8, 0.97] {
                let c = Color::from_oklch_mapped(l, 0.4, h as f64);
                let (ml, mc, mh) = crate::names::oklch(c);
                // An 8-bit result moves lightness by well under 0.01.
                assert!((ml - l).abs() < 0.012, "lightness {l} at hue {h}: {ml}");
                if mc > 0.03 {
                    let turn = (mh - h as f64).rem_euclid(360.);
                    assert!(turn.min(360. - turn) < 4., "hue {h} at {l} became {mh}");
                }
            }
        }
        // Colors already inside sRGB are untouched.
        let sky = hex("#87CEEB");
        let (l, c, h) = crate::names::oklch(sky);
        assert_eq!(Color::from_oklch_mapped(l, c, h), sky);
        assert_eq!(
            Color::from_oklch_mapped(1.2, 0.3, 40.),
            Color(255, 255, 255)
        );
    }
    #[test]
    fn delta_e_is_a_distance() {
        let (a, b) = (hex("#336699"), hex("#336699"));
        assert_eq!(a.delta_e(b), 0.);
        assert!((Color(0, 0, 0).delta_e(Color(255, 255, 255)) - 1.).abs() < 1e-3);
        assert!(hex("#336699").delta_e(hex("#33669A")) < 0.01);
    }
}
