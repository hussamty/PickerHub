//! What a font file says about itself. Nothing here is taken on trust for licensing.
use crate::shape::Font;
use crate::text::Script;
use serde::{Deserialize, Serialize};
use skrifa::raw::model::Format;
use skrifa::raw::model::attribute::Style;
use skrifa::raw::types::NameId;

/// The largest font file read, and the most faces taken from one collection.
pub const MAX_FILE: u64 = 64 * 1024 * 1024;
pub const MAX_FACES: u32 = 64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Axis {
    pub tag: String,
    pub min: f32,
    pub default: f32,
    pub max: f32,
}
impl Axis {
    pub fn bytes(&self) -> Option<[u8; 4]> {
        self.tag.as_bytes().try_into().ok()
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Named {
    pub name: String,
    pub coords: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Face {
    /// The family people choose in a menu: the typographic family when the file names one.
    pub family: String,
    pub style: String,
    pub full: String,
    pub postscript: String,
    /// Other names the same face goes by, localized ones included.
    pub aliases: Vec<String>,
    pub version: String,
    pub index: u32,
    pub weight: f32,
    /// Percent of the normal width.
    pub width: f32,
    pub italic: bool,
    pub monospaced: bool,
    /// Letters end in serifs, as far as the file says.
    #[serde(default)]
    pub serif: bool,
    pub axes: Vec<Axis>,
    pub instances: Vec<Named>,
    pub scripts: Vec<Script>,
    pub characters: u32,
    pub copyright: String,
}

const LATIN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const ARABIC: &str = "ابتثجحخدذرزسشصضطظعغفقكلمنهوي";

fn tidy(text: &str) -> String {
    let mut out: String = text
        .chars()
        .filter(|c| !c.is_control() && !crate::text::invisible(*c))
        .take(200)
        .collect();
    out.truncate(out.trim_end().len());
    out.trim_start().to_string()
}

/// What the OS/2 table says of the design, else what the family's name does.
fn serifs(font: &Font, family: &str) -> bool {
    use skrifa::raw::TableProvider;
    let name = family.to_lowercase();
    let says = |word: &str| name.split(' ').any(|w| w == word);
    if says("sans") {
        return false;
    }
    let told = font.tables().os2().ok().and_then(|os2| {
        let panose = os2.panose_10();
        match (os2.s_family_class() >> 8, panose.first(), panose.get(1)) {
            (1..=5 | 7, ..) => Some(true),
            (8, ..) => Some(false),
            // PANOSE: Latin text, then the serif style; 11 to 15 are the kinds without serifs.
            (_, Some(2), Some(2..=10)) => Some(true),
            (_, Some(2), Some(11..=15)) => Some(false),
            _ => None,
        }
    });
    told.unwrap_or_else(|| says("serif"))
}

/// How many faces a file holds, or `None` when it is no font this engine reads.
pub fn count(data: &[u8]) -> Option<u32> {
    let format = Format::new(data)?;
    format.is_sfnt().then(|| format.num_fonts())
}

pub fn read(font: &Font, index: u32) -> Option<Face> {
    let map = font.charmap();
    let has = |set: &str| {
        set.chars()
            .all(|c| map.map_unicode(c).is_some_and(|g| g.to_u32() != 0))
    };
    // Symbol fonts map letters to pictures: they never draw text.
    if map.unicode_is_symbol() {
        return None;
    }
    let mut scripts = Vec::new();
    if has(LATIN) {
        scripts.push(Script::Latin);
    }
    if has(ARABIC) {
        scripts.push(Script::Arabic);
    }
    if scripts.is_empty() || font.units_per_em() < 16 {
        return None;
    }
    let names = font.names();
    let name = |id: NameId| {
        names
            .get(id)
            .and_then(|n| n.english_or_first())
            .map(|n| tidy(&n.name().chars().collect::<String>()))
            .filter(|n| !n.is_empty())
    };
    let family = name(NameId::TYPOGRAPHIC_FAMILY_NAME).or_else(|| name(NameId::FAMILY_NAME))?;
    let style = name(NameId::TYPOGRAPHIC_SUBFAMILY_NAME)
        .or_else(|| name(NameId::SUBFAMILY_NAME))
        .unwrap_or_else(|| "Regular".into());
    let full = name(NameId::FULL_NAME).unwrap_or_else(|| format!("{family} {style}"));
    let mut aliases: Vec<String> = Vec::new();
    for id in [
        NameId::FAMILY_NAME,
        NameId::TYPOGRAPHIC_FAMILY_NAME,
        NameId::FULL_NAME,
        NameId::POSTSCRIPT_NAME,
    ] {
        for n in names.get(id).into_iter().flat_map(|n| n.iter()) {
            let n = tidy(&n.name().chars().collect::<String>());
            if !n.is_empty() && n != family && !aliases.contains(&n) && aliases.len() < 24 {
                aliases.push(n);
            }
        }
    }
    let base = font.default_attributes();
    let post = {
        use skrifa::raw::TableProvider;
        font.tables()
            .post()
            .ok()
            .map(|p| (p.is_fixed_pitch() != 0, p.italic_angle().to_f64()))
    };
    let lower = style.to_lowercase();
    Some(Face {
        weight: base.weight.value(),
        width: base.width.percentage(),
        italic: !matches!(base.style, Style::Normal)
            || lower.contains("italic")
            || lower.contains("oblique"),
        monospaced: post.is_some_and(|p| p.0),
        serif: serifs(font, &family),
        axes: font
            .axes()
            .iter()
            .take(32)
            .map(|a| Axis {
                tag: a.tag().to_string(),
                min: a.min_value(),
                default: a.default_value(),
                max: a.max_value(),
            })
            .collect(),
        instances: font
            .named_instances()
            .iter()
            .take(64)
            .map(|n| Named {
                name: name(n.subfamily_name()).unwrap_or_default(),
                coords: n.user_coords().collect(),
            })
            .collect(),
        characters: map.unicodes().take(200_000).count() as u32,
        copyright: name(NameId::COPYRIGHT_NOTICE).unwrap_or_default(),
        version: name(NameId::VERSION_STRING).unwrap_or_default(),
        postscript: name(NameId::POSTSCRIPT_NAME).unwrap_or_default(),
        family,
        style,
        full,
        aliases,
        index,
        scripts,
    })
}

/// The style name for a weight on the usual scale.
pub fn weight_name(weight: f32) -> &'static str {
    match weight as i32 {
        ..=149 => "Thin",
        150..=249 => "ExtraLight",
        250..=349 => "Light",
        350..=449 => "Regular",
        450..=549 => "Medium",
        550..=649 => "SemiBold",
        650..=749 => "Bold",
        750..=849 => "ExtraBold",
        _ => "Black",
    }
}
