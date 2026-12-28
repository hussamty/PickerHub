//! Theme Forge: a design system's color foundation, made from the colors of an image.
//!
//! The image's colors come from the same extraction as Image analysis (`crate::locate_sensitive`).
//! From them Theme Forge builds one [`ThemeDocument`]:
//!
//! 1. **Primitives** are the image's colors exactly as extracted. Nothing ever changes them, so the
//!    designer's source palette is always there to go back to.
//! 2. **Roles** (background, text, primary…) are given a color in each mode by fixed, readable
//!    rules ([`rules`]): the lightest neutral becomes the light background, the most vivid color the
//!    primary, and so on. Each token keeps the rule that chose it, the primitive it came from, and
//!    the value the rule produced (`generated`) next to the value in use (`hex`).
//! 3. **Modes** are light and dark. A dark mode is not an inverted light one: every role keeps its
//!    source's hue and moves to the lightness that role needs in that mode.
//! 4. **Findings** are the WCAG 2 and APCA contrast of the pairs that matter ([`PAIRS`]), worked out
//!    again after every change, with up to three repairs for each pair that fails ([`contrast`]).
//! 5. **Changes** record every repair, edit and reset, with the value before and after, so each one
//!    can be explained and reverted on its own; the library's undo covers them as well.
//!
//! Everything here is deterministic: the same colors always give the same theme.
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};

pub mod contrast;
pub mod ops;
pub mod rules;
pub mod typography;

/// The document format. A file written by a newer PickerHub (a higher number) is never opened
/// here: [`migrate`] refuses it rather than lose what it does not understand.
pub const SCHEMA: u64 = 1;
pub const MAX_PRIMITIVES: usize = 16;
pub const MAX_CHANGES: usize = 60;
pub const MAX_NAME: usize = 100;
/// The Design Tokens Community Group format written by the "tokens" export (Color Module 2025.10).
pub const TOKENS_STANDARD: &str = "2025.10";

/// The modes a theme carries, in the order they are shown and exported. A high-contrast mode is a
/// third entry here with its own targets in [`rules::MODE_SPECS`]; nothing else changes shape.
pub const MODES: [&str; 2] = ["light", "dark"];

/// Every role, in the order they are shown and exported.
pub const ROLES: [&str; 13] = [
    "background",
    "surface",
    "border",
    "text",
    "muted",
    "primary",
    "onPrimary",
    "accent",
    "onAccent",
    "focus",
    "success",
    "warning",
    "danger",
];
/// Roles the designer can point at a source color. The others follow one of these: surface and
/// border the background, muted the text, the "on" colors and focus their brand color.
pub const ASSIGNABLE: [&str; 7] = [
    "background",
    "text",
    "primary",
    "accent",
    "success",
    "warning",
    "danger",
];
/// The roles a PickerHub palette has always had, for "Save as palette".
pub const PALETTE_ROLES: [&str; 7] = [
    "background",
    "surface",
    "primary",
    "accent",
    "text",
    "muted",
    "border",
];

pub const ORIGINS: [&str; 4] = ["source", "derived", "repaired", "edited"];
pub const CHANGE_KINDS: [&str; 5] = ["repair", "edit", "assign", "reset", "revert"];

/// A foreground and background that are used together, and how much contrast they need.
/// `kind` is "text" (WCAG 1.4.3: 4.5:1) or "ui" (WCAG 1.4.11, graphics and controls: 3:1).
/// `apca` is the Lc the APCA guidance asks for: 75 for body text, 60 for other text, 30 for
/// non-text. WCAG decides pass or fail; APCA is shown beside it as advice.
#[derive(Clone, Copy, Debug)]
pub struct PairSpec {
    pub fg: &'static str,
    pub bg: &'static str,
    pub kind: &'static str,
    pub target: f64,
    pub apca: f64,
}
const fn pair(fg: &'static str, bg: &'static str, kind: &'static str) -> PairSpec {
    let text = matches!(kind.as_bytes(), b"text");
    PairSpec {
        fg,
        bg,
        kind,
        target: if text { 4.5 } else { 3.0 },
        apca: if text { 60. } else { 30. },
    }
}
pub const PAIRS: [PairSpec; 14] = [
    PairSpec {
        apca: 75.,
        ..pair("text", "background", "text")
    },
    PairSpec {
        apca: 75.,
        ..pair("text", "surface", "text")
    },
    pair("muted", "background", "text"),
    pair("muted", "surface", "text"),
    pair("primary", "background", "text"),
    pair("primary", "surface", "text"),
    pair("onPrimary", "primary", "text"),
    pair("accent", "surface", "ui"),
    pair("onAccent", "accent", "text"),
    pair("focus", "background", "ui"),
    pair("focus", "surface", "ui"),
    pair("success", "surface", "text"),
    pair("warning", "surface", "text"),
    pair("danger", "surface", "text"),
];
impl PairSpec {
    pub fn id(&self) -> String {
        format!("{}/{}", self.fg, self.bg)
    }
}
pub fn pair_spec(id: &str) -> Option<&'static PairSpec> {
    let (fg, bg) = id.split_once('/')?;
    PAIRS.iter().find(|p| p.fg == fg && p.bg == bg)
}

/// A refusal the interface can show. `message` is Arabic source text, translated by the interface
/// like every other label (see `crates/store/src/error.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForgeError {
    pub code: &'static str,
    pub message: &'static str,
}
impl ForgeError {
    pub const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
    pub fn invalid() -> Self {
        Self::new("invalid_theme", "بيانات المظهر غير صالحة.")
    }
}
impl std::fmt::Display for ForgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for ForgeError {}

/// Where the colors came from. The image itself is never kept: only its name, size and a
/// fingerprint of its pixels, so two themes from the same picture can be recognized.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Source {
    /// "image" or "palette".
    pub kind: String,
    pub label: String,
    pub fingerprint: String,
    pub width: u32,
    pub height: u32,
    /// The mode the image itself looks like: "light" when its largest color is light.
    pub natural: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One of the image's colors, exactly as extracted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Primitive {
    /// "p1", "p2"… in the order of extraction (largest share first).
    pub id: String,
    pub hex: String,
    /// The color's name in exports: its family in English, numbered when it repeats ("blue-2").
    pub token: String,
    pub family: String,
    /// "neutral", "tinted" or "chromatic", from the color-name classifier.
    pub tone: String,
    /// Share of the image, in percent.
    pub percent: f64,
    pub oklch: [f64; 3],
    /// Shades at [`crate::color::TONE_STEPS`], 50 to 950.
    pub ramp: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A role's color in one mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Token {
    /// The color in use.
    pub hex: String,
    /// What the rules produced. `hex` differs from it after a repair or an edit.
    pub generated: String,
    /// The primitive the color comes from, or empty for a fixed color (white or near-black ink,
    /// a standard status hue when the image has none).
    pub source: String,
    /// "source" (the primitive exactly), "derived" (the primitive's hue at another lightness),
    /// "repaired" or "edited".
    pub origin: String,
    /// Which rule chose it, by code; the interface explains each code in words.
    pub rule: String,
    /// Repairs never change a locked color, and edits ask for it to be unlocked first.
    pub locked: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A color that moved because another did: the ink on a brand color that was repaired or edited,
/// or a role worked out again when the designer pointed a role at another source color.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Follow {
    pub mode: String,
    pub role: String,
    pub before: String,
    pub after: String,
    /// The color's origin before it moved, so a revert can put it back exactly.
    pub origin: String,
}

/// A way to make a failing pair pass: one role moved along lightness, its hue kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Suggestion {
    pub role: String,
    pub before: String,
    pub after: String,
    /// The perceptual size of the change (OKLab distance).
    pub delta: f64,
    pub ratio: f64,
    pub apca: f64,
    pub lighter: bool,
    /// Pairs in the same mode that pass now and would fail after this repair.
    pub breaks: Vec<String>,
    /// Inks that would follow the moved color (white text on a darkened primary, say).
    pub follows: Vec<Follow>,
}

/// The contrast of one pair in one mode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Finding {
    pub mode: String,
    pub pair: String,
    pub foreground: String,
    pub background: String,
    pub kind: String,
    pub ratio: f64,
    pub apca: f64,
    pub target: f64,
    pub apca_target: f64,
    /// "AAA", "AA", "AA18" (large text only), "UI" (3:1 for graphics) or "fail".
    pub level: String,
    pub passes: bool,
    pub suggestions: Vec<Suggestion>,
}

/// One change the designer made (or asked for, as with a repair), kept so it can be explained and
/// reverted. A change to one color in one mode has that `mode` and its colors in `before` and
/// `after`. An assignment applies to every mode: its `mode` is empty and `before` and `after` are
/// primitive ids, empty for the rule's own choice. Colors that moved with it are in `follows`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Change {
    pub id: String,
    pub at: String,
    /// "repair", "edit", "assign", "reset" or "revert".
    pub kind: String,
    pub mode: String,
    pub role: String,
    pub before: String,
    pub after: String,
    /// The color's origin before the change, so a revert can put it back exactly.
    pub origin: String,
    pub delta: f64,
    /// For a repair: the pair it was made for, and that pair's ratio before and after.
    pub pair: String,
    pub ratio_before: f64,
    pub ratio_after: f64,
    /// For a revert: the change it undid.
    pub reverts: String,
    pub reverted: bool,
    pub follows: Vec<Follow>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The last export: its format, the file name it was given and when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ExportInfo {
    pub format: String,
    pub file: String,
    pub at: String,
    /// The design-token format version written, for "tokens".
    pub standard: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeDocument {
    pub schema: u64,
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub source: Source,
    pub primitives: Vec<Primitive>,
    /// Roles the designer pointed at a source color, overriding the rule's choice.
    pub assignments: BTreeMap<String, String>,
    /// Mode, then role, to token.
    pub modes: BTreeMap<String, BTreeMap<String, Token>>,
    pub findings: Vec<Finding>,
    pub changes: Vec<Change>,
    pub export: ExportInfo,
    /// The fonts chosen for headings and body text, if any ([`typography`]). Absent from a theme that
    /// has none, so color-only themes stay as they were written.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub typography: typography::Typography,
    /// Fields a newer PickerHub added within the same schema, kept and written back unchanged.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for ThemeDocument {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            id: String::new(),
            name: String::new(),
            created_at: String::new(),
            updated_at: String::new(),
            source: Source::default(),
            primitives: Vec::new(),
            assignments: BTreeMap::new(),
            modes: BTreeMap::new(),
            findings: Vec::new(),
            changes: Vec::new(),
            export: ExportInfo::default(),
            typography: BTreeMap::new(),
            extra: Map::new(),
        }
    }
}

impl ThemeDocument {
    pub fn token(&self, mode: &str, role: &str) -> Option<&Token> {
        self.modes.get(mode)?.get(role)
    }
    pub fn primitive(&self, id: &str) -> Option<&Primitive> {
        self.primitives.iter().find(|p| p.id == id)
    }
    /// Failing pairs, across all modes.
    pub fn problems(&self) -> usize {
        self.findings.iter().filter(|f| !f.passes).count()
    }
}

pub fn is_hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
pub fn parse_hex(s: &str) -> Option<crate::color::Color> {
    is_hex(s).then(|| crate::color::Color::unpack(u32::from_str_radix(&s[1..], 16).unwrap()))
}
fn is_name(s: &str) -> bool {
    !s.trim().is_empty() && s.encode_utf16().count() <= MAX_NAME
}
fn short(s: &str, max: usize) -> bool {
    s.encode_utf16().count() <= max
}
/// The start of `s` that fits in `max` UTF-16 units, the way lengths are measured here and in the
/// interface, without splitting a character.
pub fn clip(s: &str, max: usize) -> String {
    let mut used = 0;
    s.chars()
        .take_while(|c| {
            used += c.len_utf16();
            used <= max
        })
        .collect()
}

/// Whether a stored document is well formed. Findings are not checked: they are worked out again
/// whenever a document is read ([`migrate`]) or changed.
pub fn validate(doc: &ThemeDocument) -> bool {
    let id_ok = (1..=64).contains(&doc.id.len())
        && doc
            .id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let mut seen = HashSet::new();
    let primitives_ok = (1..=MAX_PRIMITIVES).contains(&doc.primitives.len())
        && doc.primitives.iter().all(|p| {
            (2..=4).contains(&p.id.len())
                && p.id.starts_with('p')
                && p.id[1..].bytes().all(|b| b.is_ascii_digit())
                && seen.insert(p.id.as_str())
                && is_hex(&p.hex)
                && short(&p.token, 40)
                && short(&p.family, 40)
                && matches!(p.tone.as_str(), "neutral" | "tinted" | "chromatic")
                && p.percent.is_finite()
                && (0. ..=100.).contains(&p.percent)
                && p.oklch.iter().all(|v| v.is_finite())
                && (p.ramp.is_empty() || p.ramp.len() == crate::color::TONE_STEPS.len())
                && p.ramp.iter().all(|h| is_hex(h))
        });
    let known = |id: &str| id.is_empty() || doc.primitive(id).is_some();
    let assignments_ok = doc
        .assignments
        .iter()
        .all(|(role, p)| ASSIGNABLE.contains(&role.as_str()) && !p.is_empty() && known(p));
    let modes_ok = doc.modes.len() == MODES.len()
        && MODES.iter().all(|mode| {
            doc.modes.get(*mode).is_some_and(|roles| {
                roles.len() == ROLES.len()
                    && ROLES.iter().all(|role| {
                        roles.get(*role).is_some_and(|t| {
                            is_hex(&t.hex)
                                && is_hex(&t.generated)
                                && known(&t.source)
                                && ORIGINS.contains(&t.origin.as_str())
                                && short(&t.rule, 40)
                        })
                    })
            })
        });
    let origin_ok = |o: &str| o.is_empty() || ORIGINS.contains(&o);
    let changes_ok = doc.changes.len() <= MAX_CHANGES
        && doc.changes.iter().all(|c| {
            // An assignment (or the revert of one) covers every mode and names primitives.
            let every_mode = c.mode.is_empty()
                && matches!(c.kind.as_str(), "assign" | "revert")
                && ASSIGNABLE.contains(&c.role.as_str())
                && known(&c.before)
                && known(&c.after);
            let one_mode = MODES.contains(&c.mode.as_str())
                && ROLES.contains(&c.role.as_str())
                && is_hex(&c.before)
                && is_hex(&c.after);
            short(&c.id, 16)
                && short(&c.at, 40)
                && CHANGE_KINDS.contains(&c.kind.as_str())
                && (every_mode || one_mode)
                && origin_ok(&c.origin)
                && (c.pair.is_empty() || pair_spec(&c.pair).is_some())
                && short(&c.reverts, 16)
                && [c.delta, c.ratio_before, c.ratio_after]
                    .iter()
                    .all(|v| v.is_finite())
                && c.follows.len() <= ROLES.len() * MODES.len()
                && c.follows.iter().all(|f| {
                    MODES.contains(&f.mode.as_str())
                        && ROLES.contains(&f.role.as_str())
                        && is_hex(&f.before)
                        && is_hex(&f.after)
                        && origin_ok(&f.origin)
                })
        });
    let source_ok = matches!(doc.source.kind.as_str(), "image" | "palette")
        && short(&doc.source.label, MAX_NAME)
        && doc.source.fingerprint.len() <= 32
        && doc
            .source
            .fingerprint
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
        && MODES.contains(&doc.source.natural.as_str());
    let export_ok = short(&doc.export.format, 16)
        && short(&doc.export.file, 255)
        && short(&doc.export.at, 40)
        && short(&doc.export.standard, 16);
    doc.schema == SCHEMA
        && id_ok
        && is_name(&doc.name)
        && short(&doc.created_at, 40)
        && short(&doc.updated_at, 40)
        && primitives_ok
        && assignments_ok
        && modes_ok
        && changes_ok
        && source_ok
        && export_ok
        && typography::is_typography(&doc.typography)
        && doc.findings.len() <= PAIRS.len() * MODES.len() * 2
}

/// Why a stored document could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    /// Written by a newer PickerHub.
    Newer,
    Invalid,
}

/// The schema a stored document declares, when it declares one.
pub fn schema_of(value: &Value) -> Option<u64> {
    value.get("schema").and_then(Value::as_u64)
}

/// Reads a stored document of any schema this version knows, bringing it up to [`SCHEMA`], and
/// works its findings out again. Schema 1 is the first; a later schema adds its step here, so a
/// document from every earlier version keeps opening.
pub fn migrate(value: Value) -> Result<ThemeDocument, Unreadable> {
    match schema_of(&value) {
        Some(n) if n > SCHEMA => Err(Unreadable::Newer),
        Some(1) => {
            let mut doc: ThemeDocument =
                serde_json::from_value(value).map_err(|_| Unreadable::Invalid)?;
            if !validate(&doc) {
                return Err(Unreadable::Invalid);
            }
            contrast::refresh(&mut doc);
            Ok(doc)
        }
        _ => Err(Unreadable::Invalid),
    }
}

#[cfg(test)]
mod tests;
