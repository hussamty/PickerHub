//! How colors are chosen for roles. Every rule is short enough to say in one sentence, and the
//! interface does say it: each token carries its rule's code (`Token::rule`).
//!
//! Choosing a source:
//! - **Neutral roles** use the image's neutrals (grays, tinted grays, and dark colors as quiet as a
//!   deep navy): its lightest for a light page (`lightestNeutral`), its darkest for a dark one
//!   (`darkestNeutral`), and the other end for text. An image with no neutral lends its largest
//!   color, quieted almost to gray (`quietMainColor`).
//! - **Primary** is the most vivid color, weighted a little by how much of the image it covers, so
//!   a speck does not win over a brand color (`mostColorful`). A colorless image uses its darkest
//!   neutral (`noColor`).
//! - **Accent** is the most vivid remaining color at least 30° of hue from primary (`distinctColor`),
//!   else the next most vivid (`nextColor`), else primary at another lightness (`primaryVariant`).
//! - **Success, warning, danger** take the image's own green, amber or red when it has one that is
//!   not already primary or accent (`imageHue`), else a standard hue (`standardHue`): a status must
//!   not look like a brand action.
//! - **Focus** uses primary's hue (`primaryFocus`), unless primary is close to danger's hue, where a
//!   focused field would look like a field in error; then a standard blue (`standardFocus`).
//! - A role the designer pointed at a color uses that color in every mode (`chosen`).
//!
//! Placing it in a mode: a source color whose lightness already suits the role in that mode is used
//! exactly (origin "source"), and is checked like every other color: a designer's own color is never
//! changed without their say. Otherwise its hue and chroma move to the role's lightness (origin
//! "derived"), giving up only as much chroma as sRGB requires, and on past it just as far as the
//! role's contrast pairs need. The "on" colors are white or near-black, whichever reads better
//! (`bestInk`), and follow the color under them when it is repaired or edited.
use super::{ASSIGNABLE, MODES, PAIRS, Primitive, ROLES, Token};
use crate::color::{Color, TONE_STEPS};
use std::collections::BTreeMap;

/// The lightness (OKLCH L) each role aims for in a mode. `*_band` is the range in which a source
/// color is used exactly as it is.
#[derive(Clone, Copy, Debug)]
pub struct ModeSpec {
    pub id: &'static str,
    pub dark: bool,
    pub background_band: (f64, f64),
    pub background: f64,
    /// Surface sits this far from the background: lighter in dark mode (raised), and in light mode
    /// lighter too unless the background is already white, when cards go a step darker.
    pub surface_step: f64,
    pub border_step: f64,
    pub text_band: (f64, f64),
    pub text: f64,
    pub muted: f64,
    pub primary_band: (f64, f64),
    pub accent_band: (f64, f64),
    pub focus: f64,
    pub status: f64,
}
pub const MODE_SPECS: [ModeSpec; 2] = [
    ModeSpec {
        id: "light",
        dark: false,
        background_band: (0.93, 1.0),
        background: 0.975,
        surface_step: 0.025,
        border_step: 0.13,
        text_band: (0.08, 0.32),
        text: 0.21,
        muted: 0.48,
        primary_band: (0.38, 0.70),
        accent_band: (0.42, 0.78),
        focus: 0.5,
        status: 0.5,
    },
    ModeSpec {
        id: "dark",
        dark: true,
        background_band: (0.1, 0.26),
        background: 0.165,
        surface_step: 0.05,
        border_step: 0.12,
        text_band: (0.88, 1.0),
        text: 0.94,
        muted: 0.74,
        primary_band: (0.6, 0.86),
        accent_band: (0.58, 0.88),
        focus: 0.8,
        status: 0.76,
    },
];
pub fn mode_spec(id: &str) -> Option<&'static ModeSpec> {
    MODE_SPECS.iter().find(|m| m.id == id)
}

/// Chroma limits that keep neutral roles quiet: a tinted gray keeps its tint, a colored source
/// lends only a trace of its hue.
const QUIET: f64 = 0.03;
const QUIETER: f64 = 0.012;
/// A dark color this quiet serves as a neutral even when the name classifier calls it colored: a
/// deep navy or a dark brown reads as a page or as text, not as a brand color.
const DARK_NEUTRAL: (f64, f64) = (0.35, 0.06);
/// A status role, the hue ranges (OKLCH degrees) read as that status, and the standard hue used
/// when the image has none.
type StatusHues = (&'static str, &'static [(f64, f64)], f64);
const STATUS: [StatusHues; 3] = [
    ("success", &[(125., 175.)], 150.),
    ("warning", &[(55., 105.)], 75.),
    ("danger", &[(0., 45.), (350., 360.)], 27.),
];
const STATUS_CHROMA: f64 = 0.16;
/// Focus keeps this far (degrees of hue) from danger, and uses this blue when primary does not.
const FOCUS_APART: f64 = 30.;
const FOCUS_HUE: f64 = 255.;
const FOCUS_CHROMA: f64 = 0.15;
/// Each "on" color and the role it sits on.
pub const INKS: [(&str, &str); 2] = [("onPrimary", "primary"), ("onAccent", "accent")];
/// Every rule code a token can carry, in the order the module comment explains them. The
/// interface explains each in words; a code it does not know (from a newer PickerHub) gets a
/// general explanation.
pub const RULES: [&str; 17] = [
    "lightestNeutral",
    "darkestNeutral",
    "quietMainColor",
    "besideBackground",
    "quietBackground",
    "softerText",
    "mostColorful",
    "noColor",
    "distinctColor",
    "nextColor",
    "primaryVariant",
    "imageHue",
    "standardHue",
    "primaryFocus",
    "standardFocus",
    "chosen",
    "bestInk",
];

/// What the designer gave: a color and its share of the image.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct SourceColor {
    pub hex: String,
    #[serde(default)]
    pub percent: f64,
}

/// The image's colors as primitives: named, measured, with their shades. Duplicates are folded
/// together, largest share first.
pub fn primitives(colors: &[SourceColor]) -> Vec<Primitive> {
    let mut folded: Vec<(Color, String, f64)> = Vec::new();
    for c in colors.iter().take(super::MAX_PRIMITIVES * 4) {
        let Some(color) = super::parse_hex(&c.hex.to_ascii_uppercase()) else {
            continue;
        };
        let share = if c.percent.is_finite() {
            c.percent.clamp(0., 100.)
        } else {
            0.
        };
        match folded.iter_mut().find(|f| f.0 == color) {
            Some(f) => f.2 = (f.2 + share).min(100.),
            None => folded.push((color, color.hex(), share)),
        }
    }
    // Stable: equal shares keep the order they were given in.
    folded.sort_by(|a, b| b.2.total_cmp(&a.2));
    folded.truncate(super::MAX_PRIMITIVES);
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    folded
        .into_iter()
        .enumerate()
        .map(|(i, (color, hex, percent))| {
            let name = crate::names::name(color);
            let (l, c, h) = crate::names::oklch(color);
            let family = name.family.english().to_string();
            let base = family.to_ascii_lowercase();
            let n = used.entry(base.clone()).or_default();
            *n += 1;
            let token = if *n == 1 { base } else { format!("{base}-{n}") };
            Primitive {
                id: format!("p{}", i + 1),
                hex,
                token,
                family,
                tone: match name.tone {
                    crate::names::Tone::Neutral => "neutral",
                    crate::names::Tone::Tinted => "tinted",
                    crate::names::Tone::Chromatic => "chromatic",
                }
                .into(),
                percent: (percent * 100.).round() / 100.,
                oklch: [round(l, 4), round(c, 4), round(h, 2)],
                ramp: ramp(color),
                extra: Default::default(),
            }
        })
        .collect()
}
fn round(v: f64, places: i32) -> f64 {
    let k = 10f64.powi(places);
    (v * k).round() / k
}

/// A color's shades at the fixed steps, its hue kept and its chroma eased toward white and black,
/// where a strong chroma cannot be shown and looks garish when forced.
pub fn ramp(color: Color) -> Vec<String> {
    let (_, c, h) = crate::names::oklch(color);
    TONE_STEPS
        .iter()
        .map(|&(_, l)| {
            let ease = 1. - ((l - 0.6).abs() / 0.45).powi(2) * 0.55;
            Color::from_oklch_mapped(l, c * ease.clamp(0.3, 1.), h).hex()
        })
        .collect()
}

fn lch(p: &Primitive) -> (f64, f64, f64) {
    crate::names::oklch(super::parse_hex(&p.hex).unwrap_or(Color(0, 0, 0)))
}
/// A primitive's place in the extraction ("p3" is 3), for ties.
fn order(p: &Primitive) -> usize {
    p.id[1..].parse().unwrap_or(usize::MAX)
}
fn neutralish(p: &Primitive) -> bool {
    let (l, c, _) = lch(p);
    p.tone != "chromatic" || (l <= DARK_NEUTRAL.0 && c <= DARK_NEUTRAL.1)
}
fn hue_gap(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.);
    d.min(360. - d)
}
/// Vivid first, with a gentle preference for colors that cover more of the image.
fn vividness(p: &Primitive) -> f64 {
    lch(p).1 * (p.percent.max(0.01) / 100.).powf(0.25)
}

/// The source chosen for each role, and why.
#[derive(Clone, Debug)]
pub struct Choices<'a> {
    pub dominant: &'a Primitive,
    /// The two ends of the image's neutrals.
    pub lightest: Option<&'a Primitive>,
    pub darkest: Option<&'a Primitive>,
    /// Neutral roles the designer pointed at a color.
    pub background: Option<&'a Primitive>,
    pub text: Option<&'a Primitive>,
    pub primary: (&'a Primitive, &'static str),
    pub accent: (&'a Primitive, &'static str),
    pub status: [(Option<&'a Primitive>, &'static str); 3],
    pub focus: (Option<&'a Primitive>, &'static str),
}
impl<'a> Choices<'a> {
    /// The page's source: the light end of the neutrals for a light page, the dark end for a dark one.
    pub fn background(&self, dark: bool) -> (&'a Primitive, &'static str) {
        match self.background {
            Some(p) => (p, "chosen"),
            None => self.end(!dark),
        }
    }
    /// Text comes from the other end.
    pub fn text(&self, dark: bool) -> (&'a Primitive, &'static str) {
        match self.text {
            Some(p) => (p, "chosen"),
            None => self.end(dark),
        }
    }
    fn end(&self, light: bool) -> (&'a Primitive, &'static str) {
        let found = if light {
            self.lightest.map(|p| (p, "lightestNeutral"))
        } else {
            self.darkest.map(|p| (p, "darkestNeutral"))
        };
        found.unwrap_or((self.dominant, "quietMainColor"))
    }
    /// The darker ink for text on light brand colors: near-black with the light mode text's tint.
    pub fn dark_ink(&self) -> Color {
        let (_, c, h) = lch(self.text(false).0);
        Color::from_oklch_mapped(0.16, c.min(0.02), h)
    }
}

/// The sources for every role, from the primitives and the roles the designer pointed at one.
/// `None` only for a theme without colors, which is never stored.
pub fn choose<'a>(
    prims: &'a [Primitive],
    assigned: &BTreeMap<String, String>,
) -> Option<Choices<'a>> {
    let dominant = prims.iter().max_by(|a, b| {
        a.percent
            .total_cmp(&b.percent)
            .then(order(b).cmp(&order(a)))
    })?;
    let pick = |role: &str| {
        assigned
            .get(role)
            .and_then(|id| prims.iter().find(|p| &p.id == id))
    };
    let neutrals: Vec<&Primitive> = prims.iter().filter(|p| neutralish(p)).collect();
    let lightest = neutrals
        .iter()
        .copied()
        .max_by(|a, b| lch(a).0.total_cmp(&lch(b).0).then(order(b).cmp(&order(a))));
    let darkest = neutrals
        .iter()
        .copied()
        .min_by(|a, b| lch(a).0.total_cmp(&lch(b).0).then(order(a).cmp(&order(b))));
    let vivid: Vec<&Primitive> = prims.iter().filter(|p| !neutralish(p)).collect();
    let best = |list: &[&'a Primitive]| -> Option<&'a Primitive> {
        list.iter().copied().max_by(|a, b| {
            vividness(a)
                .total_cmp(&vividness(b))
                .then(order(b).cmp(&order(a)))
        })
    };
    let primary = match pick("primary") {
        Some(p) => (p, "chosen"),
        None => match best(&vivid) {
            Some(p) => (p, "mostColorful"),
            None => (darkest.unwrap_or(dominant), "noColor"),
        },
    };
    let accent = match pick("accent") {
        Some(p) => (p, "chosen"),
        None => {
            let rest: Vec<&Primitive> = vivid
                .iter()
                .copied()
                .filter(|p| p.id != primary.0.id)
                .collect();
            let apart: Vec<&Primitive> = rest
                .iter()
                .copied()
                .filter(|p| hue_gap(lch(p).2, lch(primary.0).2) >= 30.)
                .collect();
            match (best(&apart), best(&rest)) {
                (Some(p), _) => (p, "distinctColor"),
                (None, Some(p)) => (p, "nextColor"),
                (None, None) => (primary.0, "primaryVariant"),
            }
        }
    };
    let status = STATUS.map(|(role, ranges, _)| match pick(role) {
        Some(p) => (Some(p), "chosen"),
        None => {
            let fits: Vec<&Primitive> = vivid
                .iter()
                .copied()
                .filter(|p| p.id != primary.0.id && p.id != accent.0.id)
                .filter(|p| {
                    let (_, c, h) = lch(p);
                    c >= 0.07 && ranges.iter().any(|(from, to)| (*from..*to).contains(&h))
                })
                .collect();
            match best(&fits) {
                Some(p) => (Some(p), "imageHue"),
                None => (None, "standardHue"),
            }
        }
    });
    let danger_hue = status[2].0.map_or(STATUS[2].2, |p| lch(p).2);
    let (_, primary_c, primary_h) = lch(primary.0);
    let focus = if primary_c >= 0.04 && hue_gap(primary_h, danger_hue) < FOCUS_APART {
        (None, "standardFocus")
    } else {
        (Some(primary.0), "primaryFocus")
    };
    Some(Choices {
        dominant,
        lightest,
        darkest,
        background: pick("background"),
        text: pick("text"),
        primary,
        accent,
        status,
        focus,
    })
}

fn token(hex: String, source: &str, origin: &str, rule: &str) -> Token {
    Token {
        generated: hex.clone(),
        hex,
        source: source.into(),
        origin: origin.into(),
        rule: rule.into(),
        locked: false,
        extra: Default::default(),
    }
}

/// A hue and chroma that can be placed at any lightness: a primitive's (its chroma capped), or a
/// fixed one (a standard status hue, the standard focus blue).
#[derive(Clone, Copy)]
struct Hue<'a> {
    source: Option<&'a Primitive>,
    chroma: f64,
    hue: f64,
}
impl<'a> Hue<'a> {
    fn of(p: &'a Primitive, max_chroma: f64) -> Self {
        let (_, c, h) = lch(p);
        Self {
            source: Some(p),
            chroma: c.min(max_chroma),
            hue: h,
        }
    }
    fn fixed(chroma: f64, hue: f64) -> Self {
        Self {
            source: None,
            chroma,
            hue,
        }
    }
    fn at(&self, l: f64) -> Color {
        Color::from_oklch_mapped(l, self.chroma, self.hue)
    }
    fn token(&self, l: f64, rule: &str) -> Token {
        let hex = self.at(l).hex();
        match self.source {
            Some(p) => {
                let origin = if hex == p.hex { "source" } else { "derived" };
                token(hex, &p.id, origin, rule)
            }
            None => token(hex, "", "derived", rule),
        }
    }
}
fn quiet(p: &Primitive) -> f64 {
    if neutralish(p) { QUIET } else { QUIETER }
}
fn in_band(p: &Primitive, band: (f64, f64)) -> bool {
    (band.0..=band.1).contains(&lch(p).0)
}
fn lightness(hex: &str) -> f64 {
    crate::names::oklch(super::parse_hex(hex).unwrap_or(Color(0, 0, 0))).0
}
/// A derived color for `role`: `h` at lightness `aim`, moved away from the page (darker on a light
/// one, lighter on a dark one) just as far as the role's pairs with the page need. `page` holds
/// the colors already placed; a pair whose other color is not among them is not considered.
fn readable(
    h: Hue,
    aim: f64,
    rule: &str,
    role: &str,
    page: &BTreeMap<String, Token>,
    spec: &ModeSpec,
) -> Token {
    let against: Vec<(Color, f64)> = PAIRS
        .iter()
        .filter(|p| p.fg == role)
        .filter_map(|p| Some((super::parse_hex(&page.get(p.bg)?.hex)?, p.target)))
        .collect();
    let passes = |c: Color| against.iter().all(|(b, t)| c.ratio(*b) >= *t);
    let l = super::contrast::reach(&|l| h.at(l), aim, &passes, spec.dark).unwrap_or(aim);
    h.token(l, rule)
}
/// A brand role: the primitive itself when its lightness is inside `band`, else its hue moved
/// into the band and on as far as contrast needs.
fn place(
    p: &Primitive,
    band: (f64, f64),
    rule: &str,
    role: &str,
    page: &BTreeMap<String, Token>,
    spec: &ModeSpec,
) -> Token {
    if in_band(p, band) {
        return token(p.hex.clone(), &p.id, "source", rule);
    }
    let aim = lch(p).0.clamp(band.0, band.1);
    readable(Hue::of(p, f64::INFINITY), aim, rule, role, page, spec)
}

/// Whether an "on" color still shows its rule's value, so it follows the color under it.
pub fn following(t: &Token) -> bool {
    !t.locked && matches!(t.origin.as_str(), "source" | "derived")
}
/// The role an "on" color sits on.
pub fn ink_base(role: &str) -> Option<&'static str> {
    INKS.iter().find(|(on, _)| *on == role).map(|(_, of)| *of)
}
/// White or near-black, whichever has more contrast on `on`; pure black or white if even the
/// better of the two falls short of 4.5:1. One of those always reaches it: the two contrasts
/// multiply to 21, so the larger is at least 4.58.
pub fn ink(on: &str, dark_ink: Color) -> Token {
    let on = super::parse_hex(on).unwrap_or(Color(0, 0, 0));
    let white = Color(255, 255, 255);
    let best = if on.ratio(white) >= on.ratio(dark_ink) {
        white
    } else {
        dark_ink
    };
    let best = if on.ratio(best) >= 4.5 {
        best
    } else {
        on.ink()
    };
    token(best.hex(), "", "derived", "bestInk")
}
/// The darker ink for a theme's primitives and choices.
pub fn dark_ink(prims: &[Primitive], assigned: &BTreeMap<String, String>) -> Color {
    choose(prims, assigned).map_or(Color::from_oklch_mapped(0.16, 0., 0.), |c| c.dark_ink())
}

/// All roles for one mode, by the rules above.
pub fn mode_tokens(spec: &ModeSpec, ch: &Choices) -> BTreeMap<String, Token> {
    let mut out: BTreeMap<String, Token> = BTreeMap::new();
    // The page: background, then cards a step lighter (or a step darker on a white page), then
    // borders a step further.
    let (back_src, back_rule) = ch.background(spec.dark);
    let background = if neutralish(back_src) && in_band(back_src, spec.background_band) {
        token(back_src.hex.clone(), &back_src.id, "source", back_rule)
    } else {
        Hue::of(back_src, quiet(back_src)).token(spec.background, back_rule)
    };
    let back_l = lightness(&background.hex);
    let surface_l = if !spec.dark && back_l > 1. - spec.surface_step * 0.6 {
        back_l - spec.surface_step
    } else {
        (back_l + spec.surface_step).min(1.)
    };
    let surface = Hue::of(back_src, quiet(back_src)).token(surface_l, "besideBackground");
    let surface_l = lightness(&surface.hex);
    let border_l = if spec.dark {
        surface_l + spec.border_step
    } else {
        surface_l - spec.border_step
    };
    let border = Hue::of(back_src, quiet(back_src) + 0.005).token(border_l, "quietBackground");
    out.insert("background".into(), background);
    out.insert("surface".into(), surface);
    out.insert("border".into(), border);

    let (text_src, text_rule) = ch.text(spec.dark);
    let text = if neutralish(text_src) && in_band(text_src, spec.text_band) {
        token(text_src.hex.clone(), &text_src.id, "source", text_rule)
    } else {
        let h = Hue::of(text_src, quiet(text_src));
        readable(h, spec.text, text_rule, "text", &out, spec)
    };
    out.insert("text".into(), text);
    let muted_hue = Hue::of(text_src, quiet(text_src) + 0.01);
    let muted = readable(muted_hue, spec.muted, "softerText", "muted", &out, spec);
    out.insert("muted".into(), muted);

    let (primary_src, primary_rule) = ch.primary;
    let primary = place(
        primary_src,
        spec.primary_band,
        primary_rule,
        "primary",
        &out,
        spec,
    );
    let (accent_src, accent_rule) = ch.accent;
    let accent = if accent_rule == "primaryVariant" {
        // Primary's hue, a clear step lighter (light mode) or darker (dark mode).
        let p_l = lightness(&primary.hex);
        let aim = if spec.dark { p_l - 0.14 } else { p_l + 0.16 };
        let aim = aim.clamp(spec.accent_band.0, spec.accent_band.1);
        readable(
            Hue::of(accent_src, f64::INFINITY),
            aim,
            accent_rule,
            "accent",
            &out,
            spec,
        )
    } else {
        place(
            accent_src,
            spec.accent_band,
            accent_rule,
            "accent",
            &out,
            spec,
        )
    };
    let dark_ink = ch.dark_ink();
    out.insert("onPrimary".into(), ink(&primary.hex, dark_ink));
    out.insert("onAccent".into(), ink(&accent.hex, dark_ink));
    out.insert("primary".into(), primary);
    out.insert("accent".into(), accent);

    for ((role, _, hue), (src, rule)) in STATUS.iter().zip(ch.status.iter()) {
        let h = match src {
            Some(p) => Hue::of(p, 0.2),
            None => Hue::fixed(STATUS_CHROMA, *hue),
        };
        let t = readable(h, spec.status, rule, role, &out, spec);
        out.insert((*role).into(), t);
    }
    let focus_hue = match ch.focus.0 {
        Some(p) => Hue::of(p, 0.25),
        None => Hue::fixed(FOCUS_CHROMA, FOCUS_HUE),
    };
    let focus = readable(focus_hue, spec.focus, ch.focus.1, "focus", &out, spec);
    out.insert("focus".into(), focus);
    debug_assert!(ROLES.iter().all(|r| out.contains_key(*r)));
    out
}

/// Every mode's tokens, from the primitives and the designer's choices. Empty for no primitives.
pub fn generate(
    prims: &[Primitive],
    assigned: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeMap<String, Token>> {
    let Some(choices) = choose(prims, assigned) else {
        return BTreeMap::new();
    };
    MODES
        .iter()
        .map(|m| {
            let spec = mode_spec(m).expect("every mode has a spec");
            (m.to_string(), mode_tokens(spec, &choices))
        })
        .collect()
}

pub fn assignable(role: &str) -> bool {
    ASSIGNABLE.contains(&role)
}

/// The mode the image itself looks like: dark when its largest color is dark.
pub fn natural(prims: &[Primitive]) -> &'static str {
    let dominant = prims.iter().max_by(|a, b| a.percent.total_cmp(&b.percent));
    match dominant {
        Some(p) if lch(p).0 < 0.5 => "dark",
        _ => "light",
    }
}
