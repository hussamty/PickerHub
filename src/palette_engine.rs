//! Palettes of five colors that never change: a light ground, a deep ink, and the lead, second and pop
//! that sit on them. Everything here is a pure function of those five.
//!
//! Light and dark swap the ground and the ink; the other three stay as they were chosen. Contrast is
//! solved around the colors and never by moving them: each has a text color that reads on it, a fill that
//! would fade into its ground gets a border, and only links and quiet text take a derived shade.
//!
//! `problems` holds the checks no palette may skip. The curation script (scripts/palettes.py), the weekly
//! file and the tests all go through it, so a palette that fails one is never published or shown.
use crate::color::{Color, max_chroma};
use crate::names::oklch;
use crate::vision;
use serde::Serialize;

pub const PARTS: [&str; 5] = ["ground", "ink", "lead", "second", "pop"];
pub const GROUND: usize = 0;
pub const INK: usize = 1;
pub const LEAD: usize = 2;
pub const SECOND: usize = 3;
pub const POP: usize = 4;

/// WCAG AA for text, and for the outline of a control or a mark in a chart.
const TEXT: f64 = 4.5;
const SHAPE: f64 = 3.;
/// Ground against ink: far enough apart that every text size reads, with room for quiet text between.
pub const GROUND_TO_INK: f64 = 10.;
/// OKLCH chroma from which a color is clearly a color and not a tinted gray.
pub const COLORFUL: f64 = 0.09;
/// The least OKLab distance between two colors of a palette, as most people see them and as the three
/// simulated dichromacies do. About 0.02 is the smallest difference anyone notices.
pub const APART: f64 = 0.09;
pub const APART_SIMULATED: f64 = 0.055;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Five(pub [Color; 5]);

/// A color area and what goes on it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fill {
    pub part: &'static str,
    pub hex: String,
    pub on: String,
    /// The outline a button, a field or a bar needs because the fill is under 3:1 on this background.
    pub border: Option<String>,
}
/// The five colors at work in one mode. `surface`, `muted`, `line`, `link` and the borders are derived.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scheme {
    pub dark: bool,
    pub background: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub line: String,
    pub link: String,
    /// Whether the link had to leave the lead color to stay readable.
    pub link_derived: bool,
    pub fills: Vec<Fill>,
}
/// Two of the five side by side: `use` is `text`, `large` (large text, icons, outlines) or `decoration`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pair {
    pub a: usize,
    pub b: usize,
    pub ratio: f64,
    #[serde(rename = "use")]
    pub fit: &'static str,
}
/// Two colors that come close for someone with a color-vision deficiency.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Alike {
    pub vision: &'static str,
    pub a: usize,
    pub b: usize,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Facts {
    pub pairs: Vec<Pair>,
    pub alike: Vec<Alike>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    pub code: &'static str,
    pub detail: String,
}

/// Everything a page needs to show five colors at work.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    pub colors: [String; 5],
    /// The text color for each of the five as an area.
    pub on: [String; 5],
    pub light: Scheme,
    pub dark: Scheme,
    pub facts: Facts,
}

/// Moves `color` toward `end` in small steps until it reaches `wanted` against every ground.
fn toward(color: Color, end: Color, wanted: f64, grounds: &[Color]) -> Color {
    let reads = |c: Color| grounds.iter().all(|g| c.ratio(*g) >= wanted);
    if reads(color) {
        return color;
    }
    // The hue stays: lightness moves in OKLCH, so a yellow becomes a deeper yellow and not a grey.
    let (l, c, h) = oklch(color);
    let to = oklch(end).0;
    (1..=100)
        .map(|i| Color::from_oklch_mapped(l + (to - l) * f64::from(i) / 100., c, h))
        .find(|c| reads(*c))
        .unwrap_or(end)
}

impl Five {
    pub fn parse<S: AsRef<str>>(hexes: &[S]) -> Option<Self> {
        let read = |s: &str| {
            let digits = s.strip_prefix('#')?;
            (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| u32::from_str_radix(digits, 16).ok().map(Color::unpack))?
        };
        let colors: Vec<Color> = hexes
            .iter()
            .map(|h| read(h.as_ref()))
            .collect::<Option<_>>()?;
        Some(Self(colors.try_into().ok()?))
    }
    pub fn hexes(&self) -> [String; 5] {
        self.0.map(Color::hex)
    }
    /// The text color for an area: the palette's own ground or ink, whichever reads better, and white or
    /// near-black when neither does.
    pub fn on(&self, fill: Color) -> Color {
        let best = |a: Color, b: Color| if a.ratio(fill) >= b.ratio(fill) { a } else { b };
        let own = best(self.0[GROUND], self.0[INK]);
        if own.ratio(fill) >= TEXT {
            return own;
        }
        let plain = best(Color(255, 255, 255), Color(11, 11, 12));
        if plain.ratio(fill) >= TEXT {
            plain
        } else {
            fill.ink()
        }
    }
    pub fn scheme(&self, dark: bool) -> Scheme {
        let [ground, ink, ..] = self.0;
        let (background, text) = if dark { (ink, ground) } else { (ground, ink) };
        let surface = background.mix(text, if dark { 0.08 } else { 0.05 });
        let grounds = [background, surface];
        // Quiet text: as close to the background as stays readable on both grounds.
        let muted = (0..=20)
            .map(|i| text.mix(background, 0.45 - f64::from(i) * 0.02))
            .find(|c| grounds.iter().all(|g| c.ratio(*g) >= TEXT))
            .unwrap_or(text);
        let lead = self.0[LEAD];
        let link = toward(lead, text, TEXT, &grounds);
        Scheme {
            dark,
            background: background.hex(),
            surface: surface.hex(),
            text: text.hex(),
            muted: muted.hex(),
            line: background.mix(text, 0.16).hex(),
            link: link.hex(),
            link_derived: link != lead,
            fills: [LEAD, SECOND, POP]
                .map(|i| {
                    let fill = self.0[i];
                    Fill {
                        part: PARTS[i],
                        hex: fill.hex(),
                        on: self.on(fill).hex(),
                        border: (fill.ratio(background) < SHAPE)
                            .then(|| toward(fill, text, SHAPE, &[background]).hex()),
                    }
                })
                .into(),
        }
    }
    pub fn view(&self) -> View {
        View {
            colors: self.hexes(),
            on: self.0.map(|c| self.on(c).hex()),
            light: self.scheme(false),
            dark: self.scheme(true),
            facts: self.facts(),
        }
    }
    pub fn facts(&self) -> Facts {
        let mut pairs = Vec::new();
        let mut alike = Vec::new();
        let seen = self.0.map(vision::simulate);
        for a in 0..5 {
            for b in a + 1..5 {
                let ratio = self.0[a].ratio(self.0[b]);
                pairs.push(Pair {
                    a,
                    b,
                    ratio,
                    fit: if ratio >= TEXT {
                        "text"
                    } else if ratio >= SHAPE {
                        "large"
                    } else {
                        "decoration"
                    },
                });
                for (kind, name) in ["protan", "deutan", "tritan"].into_iter().enumerate() {
                    // Enough to tell two areas apart side by side, too little for a chart without labels.
                    if seen[a][kind].delta_e(seen[b][kind]) < 0.1 {
                        alike.push(Alike { vision: name, a, b });
                    }
                }
            }
        }
        pairs.sort_by(|x, y| y.ratio.total_cmp(&x.ratio));
        Facts { pairs, alike }
    }
    /// What keeps this palette from being published. Empty is a pass.
    pub fn problems(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        let mut say = |code, detail| out.push(Problem { code, detail });
        let [ground, ink, ..] = self.0;
        let (light, deep) = (oklch(ground).0, oklch(ink).0);
        if light < 0.9 {
            say("ground_dark", format!("ground lightness {light:.2}"));
        }
        if deep > 0.38 {
            say("ink_light", format!("ink lightness {deep:.2}"));
        }
        let ratio = ground.ratio(ink);
        if ratio < GROUND_TO_INK {
            say("contrast", format!("ground on ink {ratio:.2}"));
        }
        for (part, color) in PARTS.iter().zip(self.0) {
            let ratio = self.on(color).ratio(color);
            if ratio < TEXT {
                say("text", format!("no text color for {part} ({ratio:.2})"));
            }
        }
        let vivid = [LEAD, SECOND, POP]
            .iter()
            .filter(|i| oklch(self.0[**i]).1 >= COLORFUL)
            .count();
        if vivid < 2 {
            say("dull", format!("{vivid} of 3 accents are colorful"));
        }
        let seen = self.0.map(vision::simulate);
        for a in 0..5 {
            for b in a + 1..5 {
                let normal = self.0[a].delta_e(self.0[b]);
                if normal < APART {
                    say(
                        "close",
                        format!("{} and {} {normal:.3}", PARTS[a], PARTS[b]),
                    );
                    continue;
                }
                for (kind, name) in ["protan", "deutan", "tritan"].into_iter().enumerate() {
                    let d = seen[a][kind].delta_e(seen[b][kind]);
                    if d < APART_SIMULATED {
                        say(
                            "close_simulated",
                            format!("{} and {} {name} {d:.3}", PARTS[a], PARTS[b]),
                        );
                    }
                }
            }
        }
        out
    }
    /// The whole palette warmer or cooler, deeper or lighter, livelier or calmer. Each runs from -1 to 1,
    /// and at zero the colors are exactly the ones given.
    pub fn adjust(&self, warmth: f64, depth: f64, energy: f64) -> Self {
        let [warmth, depth, energy] =
            [warmth, depth, energy].map(|v| if v.is_finite() { v.clamp(-1., 1.) } else { 0. });
        if warmth == 0. && depth == 0. && energy == 0. {
            return *self;
        }
        // Amber and sky blue: the warmest and coolest hues.
        let pole: f64 = if warmth > 0. { 62. } else { 242. };
        let mut out = *self;
        for (i, color) in out.0.iter_mut().enumerate() {
            let (mut l, mut c, mut h) = oklch(*color);
            let neutral = i == GROUND || i == INK;
            if neutral {
                // A ground has little hue to turn, so its tint moves toward the pole instead.
                let (s, co) = h.to_radians().sin_cos();
                let (ps, pco) = pole.to_radians().sin_cos();
                let push = 0.022 * warmth.abs();
                let (a, b) = (c * co + push * pco, c * s + push * ps);
                c = a.hypot(b);
                h = b.atan2(a).to_degrees().rem_euclid(360.);
                l -= depth * if i == GROUND { 0.045 } else { 0.05 };
                c *= 1. + 0.5 * energy;
            } else {
                let way = (pole - h + 540.).rem_euclid(360.) - 180.;
                let most = 26. * warmth.abs();
                h += way.clamp(-most, most);
                l -= depth * 0.13;
                c *= if energy > 0. {
                    1. + 0.5 * energy
                } else {
                    1. + 0.62 * energy
                };
            }
            let l = if i == GROUND {
                l.clamp(0.9, 0.99)
            } else if i == INK {
                l.clamp(0.1, 0.36)
            } else {
                l.clamp(0.3, 0.94)
            };
            *color = Color::from_oklch_mapped(l, c, h);
        }
        out.settled()
    }
    /// Deepens the ink until the ground reads on it.
    fn settled(mut self) -> Self {
        let (mut l, c, h) = oklch(self.0[INK]);
        while self.0[GROUND].ratio(self.0[INK]) < GROUND_TO_INK && l > 0.04 {
            l -= 0.01;
            self.0[INK] = Color::from_oklch_mapped(l, c, h);
        }
        self
    }
}

/// Any palette's colors as the five parts, so that it can be shown at work like the curated ones. The
/// lightest and the deepest color become the ground and the ink when they are light and deep enough. A part
/// the palette has no color for is made from its lead, and marked: those are ours, not the user's.
pub fn assign(colors: &[Color]) -> (Five, [bool; 5]) {
    let mut left: Vec<Color> = Vec::new();
    for c in colors {
        if !left.contains(c) {
            left.push(*c);
        }
    }
    let mut made = [false; 5];
    let light = |c: &Color| oklch(*c).0;
    let vivid = |c: &Color| {
        let (l, chroma, _) = oklch(*c);
        chroma * (1. - (l - 0.62).abs() * 0.6)
    };
    let take = |left: &mut Vec<Color>, score: &dyn Fn(&Color) -> f64| -> Option<Color> {
        let at = (0..left.len()).max_by(|a, b| score(&left[*a]).total_cmp(&score(&left[*b])))?;
        Some(left.remove(at))
    };
    let is_ground = |c: &Color| light(c) >= 0.9 && oklch(*c).1 < 0.08;
    let ground = left
        .iter()
        .any(is_ground)
        .then(|| take(&mut left, &|c| if is_ground(c) { light(c) } else { -1. }))
        .flatten();
    let dark = |c: &Color| light(c) <= 0.38;
    let ink = left
        .iter()
        .any(dark)
        .then(|| take(&mut left, &|c| -light(c)))
        .flatten();
    // One dark color alone is a lead before it is an ink.
    let (ink, lead) = match take(&mut left, &vivid) {
        Some(lead) => (ink, lead),
        None => (None, ink.or(ground).unwrap_or(Color(0x5B, 0x7F, 0xD6))),
    };
    let (_, chroma, hue) = oklch(lead);
    let tint = |most: f64| (chroma * 0.18).min(most);
    let ground = ground.unwrap_or_else(|| {
        made[GROUND] = true;
        Color::from_oklch_mapped(0.965, tint(0.022), hue)
    });
    let ink = ink
        .filter(|i| i.ratio(ground) >= GROUND_TO_INK)
        .unwrap_or_else(|| {
            made[INK] = true;
            Color::from_oklch_mapped(0.22, tint(0.05), hue)
        });
    let mut chosen = vec![ground, ink, lead];
    for (part, turn) in [(SECOND, 150.), (POP, -110.)] {
        let far = |c: &Color| {
            let nearest = chosen.iter().map(|x| x.delta_e(*c)).fold(1., f64::min);
            nearest + vivid(c) * 0.6
        };
        let next = take(&mut left, &far).unwrap_or_else(|| {
            made[part] = true;
            Color::from_oklch_mapped(0.72, chroma.clamp(0.1, 0.17), hue + turn)
        });
        chosen.push(next);
    }
    (Five(chosen.try_into().expect("five parts")).settled(), made)
}

/// How different two palettes look: the distances between their colors, part by part, weighted by the area
/// each part covers. A shared cream ground doesn't make two palettes alike; a shared lead and second do.
pub fn between(a: &Five, b: &Five) -> f64 {
    const AREA: [f64; 5] = [0.08, 0.07, 0.4, 0.27, 0.18];
    (0..5).map(|i| a.0[i].delta_e(b.0[i]) * AREA[i]).sum()
}

/// A small generator, the same on every platform, so a seed always gives the same palette.
struct Dice(u64);
impl Dice {
    /// SplitMix64, by Sebastiano Vigna (public domain).
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) as f64 / u64::MAX as f64
    }
}
fn turned(color: Color, by: f64) -> Color {
    let (l, c, h) = oklch(color);
    if by == 0. {
        return color;
    }
    // The share of the chroma sRGB allows is what makes a color look vivid, and it differs by hue.
    let share = c / max_chroma(l, h).max(1e-6);
    let to = h + by;
    let chroma = (share * max_chroma(l, to)).min(c * 1.35 + 0.01);
    Color::from_oklch_mapped(l, chroma, to)
}

/// New colors for every part that isn't locked. Chance alone makes poor palettes, so the relations come
/// from the curated ones: each model is turned around the hue wheel until it meets the locked colors, and
/// one of the best fits that passes every check gives the rest. The same seed gives the same palette.
pub fn shuffle(from: &Five, locked: [bool; 5], models: &[Five], seed: u64) -> Five {
    if locked.iter().all(|l| *l) || models.is_empty() {
        return *from;
    }
    let mut dice = Dice(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) ^ 0x5069_636b);
    let hue = |c: Color| {
        let (_, chroma, h) = oklch(c);
        (chroma >= 0.04).then_some(h)
    };
    let mut tries: Vec<(f64, Five)> = models
        .iter()
        .map(|model| {
            let chance = dice.next();
            let turns: Vec<f64> = (LEAD..=POP)
                .filter(|i| locked[*i])
                .filter_map(|i| {
                    Some((hue(from.0[i])? - hue(model.0[i])? + 540.).rem_euclid(360.) - 180.)
                })
                .collect();
            let turn = if turns.is_empty() {
                (dice.next() - 0.5) * 44.
            } else {
                turns.iter().sum::<f64>() / turns.len() as f64
            };
            let mut five = Five(model.0.map(|c| turned(c, turn)));
            let mut miss = 0.;
            for (i, color) in five.0.iter_mut().enumerate().filter(|(i, _)| locked[*i]) {
                miss += color.delta_e(from.0[i]);
                *color = from.0[i];
            }
            (miss + turn.abs() / 400. + chance * 0.35, five)
        })
        .collect();
    tries.sort_by(|a, b| a.0.total_cmp(&b.0));
    let fresh = |five: &Five| {
        let moved: f64 = (0..5).map(|i| five.0[i].delta_e(from.0[i])).sum();
        moved / locked.iter().filter(|l| !**l).count() as f64 >= 0.06
    };
    tries
        .iter()
        .find(|(_, five)| fresh(five) && five.problems().is_empty())
        .or_else(|| {
            tries
                .iter()
                .filter(|(_, five)| fresh(five))
                .min_by_key(|(_, five)| five.problems().len())
        })
        .map_or(*from, |(_, five)| *five)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn five(hexes: [&str; 5]) -> Five {
        Five::parse(&hexes).unwrap()
    }
    fn moss() -> Five {
        five(["#F2EBDC", "#2E2118", "#5F6F52", "#C8743C", "#E9B44C"])
    }
    fn codes(p: &Five) -> Vec<&'static str> {
        p.problems().into_iter().map(|p| p.code).collect()
    }
    fn color(hex: &str) -> Color {
        Color::unpack(u32::from_str_radix(&hex[1..], 16).unwrap())
    }

    #[test]
    fn light_and_dark_keep_the_five_colors() {
        for entry in &crate::collection::bundled().palettes {
            let p = entry.five();
            let (light, dark) = (p.scheme(false), p.scheme(true));
            assert_eq!(
                (&light.background, &light.text),
                (&dark.text, &dark.background)
            );
            for scheme in [light, dark] {
                let ground = [&scheme.background, &scheme.surface].map(|h| color(h));
                for (i, fill) in scheme.fills.iter().enumerate() {
                    assert_eq!(fill.hex, entry.colors[i + 2], "{} moved a color", entry.id);
                    let area = color(&fill.hex);
                    assert!(color(&fill.on).ratio(area) >= 4.5, "{} text", entry.id);
                    match &fill.border {
                        Some(border) => assert!(color(border).ratio(ground[0]) >= 3.),
                        None => assert!(area.ratio(ground[0]) >= 3., "{} fades", entry.id),
                    }
                }
                for text in [&scheme.text, &scheme.muted, &scheme.link] {
                    for g in ground {
                        assert!(color(text).ratio(g) >= 4.5, "{} {text}", entry.id);
                    }
                }
                assert_eq!(scheme.link_derived, scheme.link != entry.colors[LEAD]);
            }
        }
    }
    #[test]
    fn text_uses_the_palettes_own_colors_first() {
        let p = moss();
        assert_eq!(p.on(p.0[POP]), p.0[INK]);
        assert_eq!(p.on(p.0[INK]), p.0[GROUND]);
        // A mid-grey that neither the ground nor the ink reads on falls back to white or near-black.
        let grey = five(["#F6F1E7", "#3A3024", "#767676", "#C8743C", "#E9B44C"]);
        assert!(grey.on(grey.0[LEAD]).ratio(grey.0[LEAD]) >= 4.5);
    }
    #[test]
    fn a_text_color_exists_for_every_color() {
        let p = moss();
        for r in (0..=255).step_by(5) {
            for g in (0..=255).step_by(5) {
                for b in (0..=255).step_by(5) {
                    let c = Color(r, g, b);
                    assert!(p.on(c).ratio(c) >= 4.5, "{}", c.hex());
                }
            }
        }
    }
    #[test]
    fn each_check_catches_its_own_fault() {
        assert!(codes(&moss()).is_empty(), "{:?}", moss().problems());
        let with = |i: usize, hex: &str| {
            let mut p = moss();
            p.0[i] = color(hex);
            codes(&p)
        };
        assert!(with(GROUND, "#B9B09E").contains(&"ground_dark"));
        assert!(with(INK, "#7A6A58").contains(&"contrast"));
        assert!(with(INK, "#7A6A58").contains(&"ink_light"));
        assert!(with(SECOND, "#667760").contains(&"close"));
        // The archive's palettes failed here: greys beside one color.
        let dull = five(["#F4F3F0", "#1D1C1A", "#8A8781", "#B9B4AB", "#C8743C"]);
        assert!(codes(&dull).contains(&"dull"));
        // A red and a green of one lightness, alike without red-green vision.
        let twins = five(["#F6F1E7", "#1D1C1A", "#C4553B", "#7C8A2E", "#3C6FD0"]);
        assert!(
            codes(&twins).contains(&"close_simulated"),
            "{:?}",
            twins.problems()
        );
    }
    #[test]
    fn facts_name_every_pair_once() {
        let facts = moss().facts();
        assert_eq!(facts.pairs.len(), 10);
        assert!(facts.pairs.windows(2).all(|w| w[0].ratio >= w[1].ratio));
        assert_eq!(
            (facts.pairs[0].a, facts.pairs[0].b, facts.pairs[0].fit),
            (0, 1, "text")
        );
        for pair in &facts.pairs {
            assert_eq!(pair.fit == "text", pair.ratio >= 4.5);
        }
    }
    #[test]
    fn adjusting_nothing_changes_nothing_and_each_slider_does_its_job() {
        let p = moss();
        assert_eq!(p.adjust(0., 0., 0.), p);
        assert_eq!(p.adjust(f64::NAN, 0., 0.), p);
        let sum = |p: &Five, f: fn((f64, f64, f64)) -> f64| {
            (LEAD..=POP).map(|i| f(oklch(p.0[i]))).sum::<f64>()
        };
        assert!(sum(&p.adjust(0., 1., 0.), |c| c.0) < sum(&p, |c| c.0) - 0.2);
        assert!(sum(&p.adjust(0., -1., 0.), |c| c.0) > sum(&p, |c| c.0) + 0.1);
        assert!(sum(&p.adjust(0., 0., 1.), |c| c.1) > sum(&p, |c| c.1) + 0.03);
        assert!(sum(&p.adjust(0., 0., -1.), |c| c.1) < sum(&p, |c| c.1) - 0.1);
        let warmer = |p: &Five| p.0.iter().map(|c| c.oklab()[2]).sum::<f64>();
        assert!(
            warmer(&p.adjust(1., 0., 0.)) > warmer(&p)
                && warmer(&p.adjust(-1., 0., 0.)) < warmer(&p)
        );
        for entry in &crate::collection::bundled().palettes {
            for (w, d, e) in [
                (1., 1., 1.),
                (-1., -1., -1.),
                (1., -1., 0.5),
                (-0.4, 0.9, -1.),
            ] {
                let q = entry.five().adjust(w, d, e);
                assert!(q.0[GROUND].ratio(q.0[INK]) >= GROUND_TO_INK, "{}", entry.id);
            }
        }
    }
    #[test]
    fn any_palette_can_be_shown_at_work() {
        let colors = |list: &[&str]| list.iter().map(|h| color(h)).collect::<Vec<_>>();
        // A curated palette in any order finds its own parts again.
        let (five, made) = assign(&colors(&[
            "#E9B44C", "#2E2118", "#C8743C", "#F2EBDC", "#5F6F52",
        ]));
        assert_eq!(
            (five.0[GROUND], five.0[INK]),
            (color("#F2EBDC"), color("#2E2118"))
        );
        assert_eq!(made, [false; 5]);
        for list in [
            &[][..],
            &["#808080"],
            &["#2856B4"],
            &["#101010", "#FFFFFF"],
            &["#FF0000", "#00FF00"],
            &["#111111", "#222222", "#333333"],
            &[
                "#FFFFFF", "#FFFFFE", "#FFFFFD", "#FFFFFC", "#FFFFFB", "#FFFFFA",
            ],
        ] {
            let given = colors(list);
            let (five, made) = assign(&given);
            assert!(
                five.0[GROUND].ratio(five.0[INK]) >= GROUND_TO_INK,
                "{list:?}"
            );
            let kept = five
                .0
                .iter()
                .zip(made)
                .filter(|(c, m)| !m && given.contains(c))
                .count();
            assert!(
                kept + made.iter().filter(|m| **m).count() >= 4,
                "{list:?} {:?}",
                five.hexes()
            );
            five.scheme(true);
        }
    }
    #[test]
    fn shuffling_keeps_the_locks_and_passes_the_checks() {
        let models: Vec<Five> = crate::collection::bundled()
            .palettes
            .iter()
            .map(|e| e.five())
            .collect();
        let mut clean = 0;
        let mut seen = std::collections::HashSet::new();
        for (n, from) in models.iter().enumerate() {
            for (k, locks) in [
                [false; 5],
                [false, false, true, false, false],
                [true, true, false, false, false],
            ]
            .into_iter()
            .enumerate()
            {
                let seed = (n * 3 + k) as u64;
                let q = shuffle(from, locks, &models, seed);
                assert_eq!(
                    q,
                    shuffle(from, locks, &models, seed),
                    "the same seed, the same palette"
                );
                for (i, lock) in locks.iter().enumerate() {
                    assert!(!lock || q.0[i] == from.0[i], "a locked color moved");
                }
                assert_ne!(q, *from);
                clean += usize::from(q.problems().is_empty());
                seen.insert(q.hexes());
            }
        }
        assert_eq!(clean, models.len() * 3, "every shuffle passes the checks");
        assert!(
            seen.len() * 10 >= models.len() * 27,
            "only {} different results",
            seen.len()
        );
        assert_eq!(shuffle(&models[0], [true; 5], &models, 1), models[0]);
    }
}
