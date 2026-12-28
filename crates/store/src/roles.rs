//! One set of roles. A palette's roles are a theme: the thirteen Theme Forge knows, in light and dark, with its
//! checks, repairs and exports. The palette names its theme in `theme`, a field older versions keep without
//! knowing it, and its own seven roles go on mirroring the theme, so those versions still show them.
//!
//! Palettes from before have only the seven. They become a theme when their roles are first opened or changed
//! here (`link`); until then nothing about them changes. The library is copied aside once before that can
//! happen (`persist.rs`, `before_roles_copy`).
use crate::StoreError;
use crate::model::{MAX_THEMES, Palette, ROLES, Workspace};
use pickerhub::forge::{self, Source, ThemeDocument, parse_hex, rules::SourceColor};
use serde_json::Value;
use std::collections::BTreeMap;

const THEME: &str = "theme";
/// The mode the seven mirror: the one they were made for.
const MODE: &str = "themeMode";
/// The theme's last change the seven were brought in line with.
const SEEN: &str = "themeSeen";

/// The id of the theme that holds a palette's roles.
pub fn theme_id(p: &Palette) -> Option<&str> {
    p.extra.get(THEME).and_then(Value::as_str)
}
fn mode_of(p: &Palette) -> &str {
    match p.extra.get(MODE).and_then(Value::as_str) {
        Some("dark") => "dark",
        _ => "light",
    }
}
/// The palettes whose roles are in this theme: an edit to it changes them too.
pub fn palettes_of(w: &Workspace, theme: &str) -> Vec<String> {
    w.palettes
        .iter()
        .filter(|p| theme_id(p) == Some(theme))
        .map(|p| p.id.clone())
        .collect()
}
/// What the interface needs of a palette after an edit to its theme.
pub fn card(p: &Palette) -> Value {
    serde_json::json!({"id": p.id, "roles": p.roles, "theme": theme_id(p), "themeMode": p.extra.get(MODE)})
}
/// A copy of a palette keeps its roles' colors, and not the theme of the one it was copied from.
pub fn unlink(p: &mut Palette) {
    for key in [THEME, MODE, SEEN] {
        p.extra.remove(key);
    }
}

/// The seven were made for a dark background or a light one; without a background they are light.
fn made_for(roles: &BTreeMap<String, String>) -> &'static str {
    let dark = roles
        .get("background")
        .and_then(|h| parse_hex(h))
        .is_some_and(|c| c.luminance() < 0.18);
    if dark { "dark" } else { "light" }
}
/// What the theme is made from: the palette's colors, and the roles' own where they aren't among them. A
/// role's color weighs more, so the theme is built around what the palette already says.
fn sources(p: &Palette) -> Vec<SourceColor> {
    let weight = |role: &str| match role {
        "background" => 40.,
        "primary" => 30.,
        "accent" => 15.,
        _ => 5.,
    };
    let mut out: Vec<SourceColor> = Vec::new();
    let mut add = |hex: &str, percent: f64| {
        let hex = hex.to_ascii_uppercase();
        if let Some(c) = out.iter_mut().find(|c| c.hex == hex) {
            c.percent = c.percent.max(percent);
        } else if out.len() < 16 {
            out.push(SourceColor { hex, percent });
        }
    };
    for role in ["background", "primary", "accent", "text"] {
        if let Some(hex) = p.roles.get(role) {
            add(hex, weight(role));
        }
    }
    for c in &p.colors {
        add(&c.hex, 5.);
    }
    out
}

/// Points a palette that came with its theme from a file at that theme, under the id it has here.
pub(crate) fn relink(p: &mut Palette, theme: &str) {
    p.extra.insert(THEME.into(), theme.into());
}

/// Gives a palette its theme: a new one with id `id`, in which the roles the palette already has keep their
/// exact colors and the rest are derived. A palette that has one keeps it.
pub fn link(w: &mut Workspace, palette: &str, id: &str, now: &str) -> Result<(), StoreError> {
    let at = w
        .palettes
        .iter()
        .position(|p| p.id == palette)
        .ok_or_else(StoreError::invalid_library)?;
    if theme_id(&w.palettes[at]).is_some_and(|t| w.themes.iter().any(|x| x.id == t)) {
        return Ok(());
    }
    if w.themes.len() >= MAX_THEMES {
        return Err(StoreError::invalid(
            "too_many_themes",
            "وصلت إلى الحد الأقصى للمظاهر.",
        ));
    }
    if w.themes.iter().any(|t| t.id == id) {
        return Err(StoreError::invalid_library());
    }
    let p = &w.palettes[at];
    let mode = made_for(&p.roles);
    let source = Source {
        kind: "palette".into(),
        label: p.name.clone(),
        ..Source::default()
    };
    let mut doc = forge::ops::create(id, &p.name, now, source, &sources(p))?;
    for (role, hex) in &p.roles {
        if doc.token(mode, role).is_some_and(|t| t.hex != *hex) {
            forge::ops::set_value(&mut doc, mode, role, hex, now)?;
        }
    }
    // Where the theme came from is one change, not seven edits the user never made.
    doc.changes.clear();
    w.themes.insert(0, doc);
    let p = &mut w.palettes[at];
    p.extra.insert(THEME.into(), id.into());
    p.extra.insert(MODE.into(), mode.into());
    Ok(())
}
/// Sets some of a palette's roles: in its theme when it has one, or in its own seven.
pub fn set(
    w: &mut Workspace,
    palette: &str,
    roles: BTreeMap<String, String>,
    now: &str,
) -> Result<(), StoreError> {
    let p = w
        .palettes
        .iter_mut()
        .find(|p| p.id == palette)
        .ok_or_else(StoreError::invalid_library)?;
    let theme = theme_id(p).and_then(|t| w.themes.iter_mut().find(|x| x.id == t));
    let Some(doc) = theme else {
        p.roles = roles;
        return Ok(());
    };
    for (role, hex) in changed(p, doc, &roles) {
        forge::ops::set_value(doc, mode_of(p), &role, &hex, now)?;
    }
    Ok(())
}
/// The roles that differ from the theme, found before any is changed.
fn changed(
    p: &Palette,
    doc: &ThemeDocument,
    roles: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let other = |role: &str, hex: &str| {
        doc.token(mode_of(p), role)
            .is_some_and(|t| !t.hex.eq_ignore_ascii_case(hex))
    };
    let mut out = roles.clone();
    out.retain(|role, hex| other(role, hex));
    out.into_iter().collect()
}
/// A renamed palette's theme goes by the new name, unless it was given one of its own.
pub fn renamed(w: &mut Workspace, palette: &str, old: &str, now: &str) {
    let Some(p) = w.palettes.iter().find(|p| p.id == palette) else {
        return;
    };
    let theme = theme_id(p).and_then(|t| w.themes.iter_mut().find(|x| x.id == t));
    if let Some(doc) = theme.filter(|t| t.name == old) {
        // A name the library accepted for the palette is one it accepts for the theme.
        let _ = forge::ops::rename(doc, &p.name, now);
    }
}
/// Brings the seven in line with the themes, after any edit, and each theme into its palette's project. A
/// palette whose theme was deleted keeps the colors its roles had.
pub fn mirror(w: &mut Workspace) {
    for p in &w.palettes {
        if let Some(doc) = theme_id(p).and_then(|t| w.themes.iter_mut().find(|x| x.id == t)) {
            crate::projects::put(&mut doc.extra, &p.collection);
        }
    }
    let themes: BTreeMap<&str, &ThemeDocument> =
        w.themes.iter().map(|t| (t.id.as_str(), t)).collect();
    for p in &mut w.palettes {
        let Some(id) = theme_id(p) else { continue };
        let Some(doc) = themes.get(id) else {
            unlink(p);
            continue;
        };
        let mode = mode_of(p).to_string();
        for role in ROLES {
            if let Some(t) = doc.token(&mode, role) {
                p.roles.insert(role.into(), t.hex.clone());
            }
        }
        p.extra.insert(SEEN.into(), doc.updated_at.clone().into());
    }
}
/// Called once as the library is read. An older version knows nothing of the theme behind the seven, so what
/// it changed in them goes into the theme here. Where it changed the theme itself, the theme is the newer.
pub fn adopt(w: &mut Workspace, now: &str) {
    for p in &w.palettes {
        let Some(doc) = theme_id(p).and_then(|t| w.themes.iter_mut().find(|x| x.id == t)) else {
            continue;
        };
        if p.extra.get(SEEN).and_then(Value::as_str) != Some(&doc.updated_at) {
            continue;
        }
        for (role, hex) in changed(p, doc, &p.roles) {
            // A locked role keeps the theme's color, as it does for every other edit.
            let _ = forge::ops::set_value(doc, mode_of(p), &role, &hex, now);
        }
    }
    mirror(w);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Swatch;
    const NOW: &str = "2027-01-02T03:04:05Z";
    fn library(roles: &[(&str, &str)]) -> Workspace {
        let mut w = Workspace::default();
        let p = &mut w.palettes[0];
        p.name = "Brand".into();
        p.colors = ["#1C63C7", "#E7B93F", "#D8497B"]
            .iter()
            .map(|h| Swatch {
                id: crate::model::new_id(),
                name: "x".into(),
                hex: (*h).into(),
                ..Swatch::default()
            })
            .collect();
        p.roles = roles
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        w
    }
    const DARK: [(&str, &str); 7] = [
        ("background", "#101418"),
        ("surface", "#1B2127"),
        ("primary", "#5B93E6"),
        ("accent", "#E7B93F"),
        ("text", "#F2F5F8"),
        ("muted", "#A9B4BF"),
        ("border", "#3A444E"),
    ];

    #[test]
    fn the_seven_become_a_theme_with_the_same_colors() {
        let mut w = library(&DARK);
        let before = w.palettes[0].roles.clone();
        let id = w.palettes[0].id.clone();
        link(&mut w, &id, "t1", NOW).unwrap();
        mirror(&mut w);
        assert_eq!(w.palettes[0].roles, before, "not one color moved");
        let doc = &w.themes[0];
        assert_eq!((doc.name.as_str(), doc.changes.len()), ("Brand", 0));
        for (role, hex) in &before {
            assert_eq!(&doc.token("dark", role).unwrap().hex, hex);
        }
        for mode in forge::MODES {
            for role in forge::ROLES {
                assert!(doc.token(mode, role).is_some(), "{mode} {role}");
            }
        }
        w.validate().unwrap();
        // A second time it is the same theme.
        link(&mut w, &id, "t2", NOW).unwrap();
        assert_eq!(w.themes.len(), 1);
    }
    #[test]
    fn a_palette_without_roles_gets_them_from_its_colors() {
        let mut w = library(&[]);
        let id = w.palettes[0].id.clone();
        link(&mut w, &id, "t1", NOW).unwrap();
        mirror(&mut w);
        assert_eq!(w.palettes[0].roles.len(), ROLES.len());
        w.validate().unwrap();
        let mut empty = Workspace::default();
        empty.palettes[0].colors.clear();
        let id = empty.palettes[0].id.clone();
        assert!(
            link(&mut empty, &id, "t1", NOW).is_err(),
            "there is nothing to make them from"
        );
        assert!(empty.themes.is_empty());
    }
    #[test]
    fn an_edit_on_either_side_reaches_the_other() {
        let mut w = library(&DARK);
        let id = w.palettes[0].id.clone();
        link(&mut w, &id, "t1", NOW).unwrap();
        assert_eq!(palettes_of(&w, "t1"), [id.as_str()]);
        assert!(palettes_of(&w, "t9").is_empty());
        forge::ops::set_value(&mut w.themes[0], "dark", "primary", "#77AAFF", NOW).unwrap();
        mirror(&mut w);
        assert_eq!(w.palettes[0].roles["primary"], "#77AAFF");
        set(
            &mut w,
            &id,
            BTreeMap::from([("text".into(), "#FFFFFF".into())]),
            NOW,
        )
        .unwrap();
        mirror(&mut w);
        assert_eq!(w.themes[0].token("dark", "text").unwrap().hex, "#FFFFFF");
        assert_eq!(w.palettes[0].roles["text"], "#FFFFFF");
        assert_eq!(w.palettes[0].roles["primary"], "#77AAFF", "the others stay");
        w.validate().unwrap();
        w.themes.clear();
        mirror(&mut w);
        assert_eq!(theme_id(&w.palettes[0]), None);
        assert_eq!(
            w.palettes[0].roles["primary"], "#77AAFF",
            "the colors outlive the theme"
        );
        set(
            &mut w,
            &id,
            BTreeMap::from([("text".into(), "#000000".into())]),
            NOW,
        )
        .unwrap();
        assert_eq!(w.palettes[0].roles.len(), 1);
    }
    #[test]
    fn what_an_older_version_changed_is_kept() {
        let mut w = library(&DARK);
        let id = w.palettes[0].id.clone();
        link(&mut w, &id, "t1", NOW).unwrap();
        mirror(&mut w);
        let later = "2027-02-01T00:00:00Z";
        // It changed a role of the palette, and knew no theme to change with it.
        let mut old = w.clone();
        old.palettes[0]
            .roles
            .insert("accent".into(), "#FF7A59".into());
        adopt(&mut old, later);
        assert_eq!(
            old.themes[0].token("dark", "accent").unwrap().hex,
            "#FF7A59"
        );
        assert_eq!(old.palettes[0].roles["accent"], "#FF7A59");
        old.validate().unwrap();
        // It changed the theme, and knew no palette to change with it.
        let mut old = w.clone();
        forge::ops::set_value(&mut old.themes[0], "dark", "accent", "#7AFF59", later).unwrap();
        adopt(&mut old, later);
        assert_eq!(old.palettes[0].roles["accent"], "#7AFF59");
        // It changed nothing.
        let mut old = w.clone();
        adopt(&mut old, later);
        assert_eq!(old, w);
    }
    #[test]
    fn names_go_together_until_one_has_its_own() {
        let mut w = library(&DARK);
        let id = w.palettes[0].id.clone();
        link(&mut w, &id, "t1", NOW).unwrap();
        w.palettes[0].name = "Harbour".into();
        renamed(&mut w, &id, "Brand", NOW);
        assert_eq!(w.themes[0].name, "Harbour");
        w.themes[0].name = "Night".into();
        w.palettes[0].name = "Harbour 2".into();
        renamed(&mut w, &id, "Harbour", NOW);
        assert_eq!(w.themes[0].name, "Night");
        let mut copy = w.palettes[0].clone();
        unlink(&mut copy);
        assert_eq!((theme_id(&copy), copy.roles.len()), (None, ROLES.len()));
    }
    #[test]
    fn an_older_version_still_reads_the_library() {
        let mut w = library(&DARK);
        let id = w.palettes[0].id.clone();
        link(&mut w, &id, "t1", NOW).unwrap();
        mirror(&mut w);
        let json: Value = serde_json::from_str(&w.to_json()).unwrap();
        let p = &json["palettes"][0];
        // What 2.0.1-beta.2 checks: at most seven roles, all of them its own.
        let roles = p["roles"].as_object().unwrap();
        assert!(roles.len() <= 7 && roles.keys().all(|k| ROLES.contains(&k.as_str())));
        assert_eq!(p["theme"], "t1");
        assert_eq!(Workspace::parse(&w.to_json()).unwrap(), w);
    }
}
