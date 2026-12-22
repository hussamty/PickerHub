//! A theme's fonts: what the designer chose for headings and body text, separately for Latin and
//! Arabic. Optional, and apart from the colors in every way: no rule, no contrast check and no
//! color export looks at it, and a theme without fonts is written exactly as it was before fonts
//! existed.
//!
//! A choice names a real face by its family, style and weight, and by its file's digest, so the
//! very file can be found again. The file itself, and where it is on this device, is never stored.
use super::{ForgeError, ThemeDocument, short};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const TEXT_ROLES: [&str; 2] = ["heading", "body"];
pub const SCRIPTS: [&str; 2] = ["latin", "arabic"];
pub const GENERICS: [&str; 4] = ["sans-serif", "serif", "monospace", "cursive"];
const MAX_AXES: usize = 16;

/// Role, then script, to font.
pub type Typography = BTreeMap<String, BTreeMap<String, ThemeFont>>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeFont {
    pub family: String,
    /// The style's own name: "Regular", "SemiBold Italic".
    pub style: String,
    pub weight: f64,
    pub italic: bool,
    /// Places on a variable font's axes; empty for a static one.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub axes: BTreeMap<String, f64>,
    /// The kind of family to fall back on, as CSS names it.
    pub generic: String,
    /// The font file: its SHA-256 and the face's place in it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub index: u32,
    /// For a font of the reviewed open catalog only: its license (SPDX) and its file's real name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub license: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A name a file, a style sheet and source code can carry: one line, no control characters and no
/// invisible direction marks, which could make code read differently from what it does.
fn is_plain(s: &str, max: usize) -> bool {
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    };
    short(s, max) && !s.chars().any(hidden)
}

pub fn is_font(font: &ThemeFont) -> bool {
    !font.family.trim().is_empty()
        && is_plain(&font.family, 120)
        && is_plain(&font.style, 120)
        && (1. ..=1000.).contains(&font.weight)
        && GENERICS.contains(&font.generic.as_str())
        && font.axes.len() <= MAX_AXES
        && font.axes.iter().all(|(tag, value)| {
            let letters = |b: u8| b.is_ascii_alphanumeric() || b == b' ';
            tag.len() == 4 && tag.bytes().all(letters) && value.abs() <= 32767.
        })
        && (font.sha256.is_empty()
            || font.sha256.len() == 64 && font.sha256.bytes().all(|b| b.is_ascii_hexdigit()))
        && is_plain(&font.license, 40)
        && is_plain(&font.file, 160)
        && !font.file.contains(['/', '\\'])
}

pub fn is_typography(typography: &Typography) -> bool {
    typography.iter().all(|(role, scripts)| {
        TEXT_ROLES.contains(&role.as_str())
            && scripts
                .iter()
                .all(|(script, font)| SCRIPTS.contains(&script.as_str()) && is_font(font))
    })
}

/// Sets the font of a role in one script, or removes it with `None`.
pub fn set_font(
    doc: &mut ThemeDocument,
    role: &str,
    script: &str,
    font: Option<ThemeFont>,
    now: &str,
) -> Result<(), ForgeError> {
    if !TEXT_ROLES.contains(&role) || !SCRIPTS.contains(&script) {
        return Err(ForgeError::invalid());
    }
    if font.as_ref().is_some_and(|f| !is_font(f)) {
        return Err(ForgeError::new("invalid_font", "بيانات الخط غير صالحة."));
    }
    let current = doc.typography.get(role).and_then(|r| r.get(script));
    if current == font.as_ref() {
        return Ok(());
    }
    match font {
        Some(font) => {
            let scripts = doc.typography.entry(role.into()).or_default();
            scripts.insert(script.into(), font);
        }
        None => {
            if let Some(scripts) = doc.typography.get_mut(role) {
                scripts.remove(script);
            }
            doc.typography.retain(|_, scripts| !scripts.is_empty());
        }
    }
    doc.updated_at = now.into();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font(family: &str) -> ThemeFont {
        ThemeFont {
            family: family.into(),
            style: "Bold".into(),
            weight: 700.,
            generic: "sans-serif".into(),
            ..Default::default()
        }
    }
    #[test]
    fn a_role_takes_a_font_per_script_and_lets_go_of_it() {
        let mut doc = ThemeDocument::default();
        let plain = serde_json::to_string(&doc).unwrap();
        assert!(!plain.contains("typography"));
        set_font(&mut doc, "heading", "arabic", Some(font("Cairo")), "1").unwrap();
        set_font(&mut doc, "heading", "latin", Some(font("Inter")), "2").unwrap();
        assert_eq!(doc.typography["heading"]["arabic"].family, "Cairo");
        assert_eq!(doc.updated_at, "2");
        // The same choice again changes nothing, not even the time.
        set_font(&mut doc, "heading", "latin", Some(font("Inter")), "3").unwrap();
        assert_eq!(doc.updated_at, "2");
        set_font(&mut doc, "heading", "arabic", None, "4").unwrap();
        set_font(&mut doc, "heading", "latin", None, "5").unwrap();
        doc.updated_at = String::new();
        assert_eq!(serde_json::to_string(&doc).unwrap(), plain);
    }
    #[test]
    fn nonsense_is_refused() {
        let mut doc = ThemeDocument::default();
        for (role, script) in [("title", "latin"), ("body", "greek")] {
            assert!(set_font(&mut doc, role, script, Some(font("A")), "1").is_err());
        }
        let bad = [
            ThemeFont {
                family: " ".into(),
                ..font("A")
            },
            ThemeFont {
                family: "a\nb".into(),
                ..font("A")
            },
            ThemeFont {
                family: "a\u{202e}b".into(),
                ..font("A")
            },
            ThemeFont {
                weight: f64::NAN,
                ..font("A")
            },
            ThemeFont {
                weight: 0.,
                ..font("A")
            },
            ThemeFont {
                generic: "fantasy; }".into(),
                ..font("A")
            },
            ThemeFont {
                sha256: "zz".into(),
                ..font("A")
            },
            ThemeFont {
                file: "../a.ttf".into(),
                ..font("A")
            },
            ThemeFont {
                axes: [("wght\"".to_string(), 1.)].into(),
                ..font("A")
            },
            ThemeFont {
                axes: [("wght".to_string(), f64::INFINITY)].into(),
                ..font("A")
            },
        ];
        for f in bad {
            assert!(!is_font(&f), "{f:?}");
            let refused = set_font(&mut doc, "body", "latin", Some(f), "1").unwrap_err();
            assert_eq!(refused.code, "invalid_font");
        }
        assert!(doc.typography.is_empty());
    }
}
