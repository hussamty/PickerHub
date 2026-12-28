//! Changes to the library, as small named operations. The interface never sends a whole library:
//! it says what the user did, and Rust applies it, validates the result and records it for undo.
use pickerhub::clock::now;
use pickerhub::forge::{self, ThemeDocument, rules::SourceColor};
use pickerhub_store::boards::{Board, MAX_BOARDS};
use pickerhub_store::model::{
    MAX_COLORS, MAX_DISCOVERIES, MAX_PALETTES, MAX_THEMES, is_hex, roles_valid,
};
use pickerhub_store::{Discovery, Gradient, Palette, StoreError, Swatch, Workspace};
use pickerhub_store::{projects, roles};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// Settings the interface may change, by their names in `workspace.json`.
/// `fullGlass` and `minimizeToTray` are new in 2.0; they are kept with the other unknown fields and
/// ignored by 1.x.
#[derive(Deserialize, Debug)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Op {
    SetColor {
        hex: String,
    },
    Remember {
        hex: String,
    },
    Forget {
        hex: String,
    },
    ClearHistory,
    Setting {
        key: String,
        value: Value,
    },
    AddPalette {
        name: String,
        colors: Vec<String>,
    },
    RenamePalette {
        id: String,
        name: String,
    },
    DeletePalette {
        id: String,
    },
    /// Puts a palette, theme, gradient or moodboard in a project, by its name; an empty one takes it out.
    SetProject {
        kind: String,
        id: String,
        project: String,
    },
    RenameProject {
        from: String,
        to: String,
    },
    /// Takes a project apart or, with `contents`, deletes what is in it too.
    DeleteProject {
        name: String,
        contents: bool,
    },
    SetRoles {
        id: String,
        roles: BTreeMap<String, String>,
    },
    AddColors {
        palette: String,
        hexes: Vec<String>,
    },
    RenameColor {
        palette: String,
        id: String,
        name: String,
    },
    DeleteColors {
        palette: String,
        ids: Vec<String>,
    },
    Favorite {
        palette: String,
        id: String,
        value: bool,
    },
    MoveColor {
        palette: String,
        id: String,
        to: usize,
    },
    MoveColorsTo {
        from: String,
        to: String,
        ids: Vec<String>,
    },
    Dedupe {
        palette: String,
    },
    Import {
        palette: Palette,
        into: Option<String>,
    },
    SaveGradient {
        gradient: Gradient,
    },
    DeleteGradient {
        id: String,
    },
    /// Gives a palette's roles their theme, made from the roles and colors it has (`pickerhub_store::roles`).
    PaletteTheme {
        palette: String,
        id: String,
    },
    /// A new board, or a changed one in its place.
    SaveBoard {
        board: Box<Board>,
    },
    DeleteBoard {
        id: String,
    },
    Archive {
        discovery: Discovery,
    },
    BrandLock {
        role: String,
        hex: Option<String>,
    },
    // Theme Forge (src/forge). Each names its theme by `id`; the engine checks everything else.
    /// A new theme from an image's colors. `id` comes from the interface so it can open the theme
    /// at once; an empty one is made here.
    CreateTheme {
        id: String,
        name: String,
        source: forge::Source,
        colors: Vec<SourceColor>,
    },
    RenameTheme {
        id: String,
        name: String,
    },
    DeleteTheme {
        id: String,
    },
    SetThemeRole {
        id: String,
        mode: String,
        role: String,
        hex: String,
    },
    /// Points a role at a primitive, or back at the rule's own choice with an empty `primitive`.
    AssignThemeRole {
        id: String,
        role: String,
        primitive: String,
    },
    LockThemeRole {
        id: String,
        mode: String,
        role: String,
        value: bool,
    },
    ResetThemeRole {
        id: String,
        mode: String,
        role: String,
    },
    /// `hex` is the repair the designer saw; a stale one is refused.
    RepairTheme {
        id: String,
        mode: String,
        pair: String,
        hex: String,
    },
    RepairThemeAll {
        id: String,
        mode: Option<String>,
    },
    RevertThemeChange {
        id: String,
        change: String,
    },
    /// Saves a mode's roles as a library palette, its legacy roles assigned, for the other tools.
    ThemeToPalette {
        id: String,
        mode: String,
    },
    /// The font of a text role ("heading" or "body") in one script ("latin" or "arabic"), or none.
    SetThemeFont {
        id: String,
        role: String,
        script: String,
        font: Option<Box<forge::typography::ThemeFont>>,
    },
    /// Remembers the last export's format and file name.
    NoteThemeExport {
        id: String,
        format: String,
        file: String,
    },
}

impl Op {
    /// The operation's name as the interface sends it, kept with its undo step.
    pub fn name(&self) -> &'static str {
        match self {
            Op::SetColor { .. } => "setColor",
            Op::Remember { .. } => "remember",
            Op::Forget { .. } => "forget",
            Op::ClearHistory => "clearHistory",
            Op::Setting { .. } => "setting",
            Op::AddPalette { .. } => "addPalette",
            Op::RenamePalette { .. } => "renamePalette",
            Op::DeletePalette { .. } => "deletePalette",
            Op::SetProject { .. } => "setProject",
            Op::RenameProject { .. } => "renameProject",
            Op::DeleteProject { .. } => "deleteProject",
            Op::SetRoles { .. } => "setRoles",
            Op::AddColors { .. } => "addColors",
            Op::RenameColor { .. } => "renameColor",
            Op::DeleteColors { .. } => "deleteColors",
            Op::Favorite { .. } => "favorite",
            Op::MoveColor { .. } => "moveColor",
            Op::MoveColorsTo { .. } => "moveColorsTo",
            Op::Dedupe { .. } => "dedupe",
            Op::Import { .. } => "import",
            Op::SaveGradient { .. } => "saveGradient",
            Op::DeleteGradient { .. } => "deleteGradient",
            Op::PaletteTheme { .. } => "paletteTheme",
            Op::SaveBoard { .. } => "saveBoard",
            Op::DeleteBoard { .. } => "deleteBoard",
            Op::Archive { .. } => "archive",
            Op::BrandLock { .. } => "brandLock",
            Op::CreateTheme { .. } => "createTheme",
            Op::RenameTheme { .. } => "renameTheme",
            Op::DeleteTheme { .. } => "deleteTheme",
            Op::SetThemeRole { .. } => "setThemeRole",
            Op::AssignThemeRole { .. } => "assignThemeRole",
            Op::LockThemeRole { .. } => "lockThemeRole",
            Op::ResetThemeRole { .. } => "resetThemeRole",
            Op::RepairTheme { .. } => "repairTheme",
            Op::RepairThemeAll { .. } => "repairThemeAll",
            Op::RevertThemeChange { .. } => "revertThemeChange",
            Op::ThemeToPalette { .. } => "themeToPalette",
            Op::SetThemeFont { .. } => "setThemeFont",
            Op::NoteThemeExport { .. } => "noteThemeExport",
        }
    }
    /// Preferences and automatic daily discoveries survive content undo; so does the note of the
    /// last export, which is no edit to the theme.
    pub fn recorded(&self) -> bool {
        !matches!(
            self,
            Op::Archive { .. } | Op::Setting { .. } | Op::NoteThemeExport { .. }
        )
    }
    /// The theme an operation changes and nothing else, so its reply can carry just that theme.
    pub fn theme(&self) -> Option<&str> {
        match self {
            Op::CreateTheme { id, .. }
            | Op::RenameTheme { id, .. }
            | Op::DeleteTheme { id }
            | Op::SetThemeRole { id, .. }
            | Op::AssignThemeRole { id, .. }
            | Op::LockThemeRole { id, .. }
            | Op::ResetThemeRole { id, .. }
            | Op::RepairTheme { id, .. }
            | Op::RepairThemeAll { id, .. }
            | Op::RevertThemeChange { id, .. }
            | Op::SetThemeFont { id, .. }
            | Op::NoteThemeExport { id, .. } => Some(id),
            _ => None,
        }
    }
}

fn bad() -> StoreError {
    StoreError::invalid_library()
}
fn palette_mut<'a>(w: &'a mut Workspace, id: &str) -> Result<&'a mut Palette, StoreError> {
    w.palettes.iter_mut().find(|p| p.id == id).ok_or_else(bad)
}
fn upper(hex: &str) -> Result<String, StoreError> {
    if is_hex(hex) {
        Ok(hex.to_ascii_uppercase())
    } else {
        Err(StoreError::invalid("invalid_hex", "أدخل ست خانات HEX."))
    }
}
fn theme_mut<'a>(w: &'a mut Workspace, id: &str) -> Result<&'a mut ThemeDocument, StoreError> {
    w.themes.iter_mut().find(|t| t.id == id).ok_or_else(bad)
}
fn full(p: &Palette, adding: usize) -> Result<(), StoreError> {
    if p.colors.len() + adding > MAX_COLORS {
        return Err(StoreError::invalid("palette_full", "اللوحة ممتلئة."));
    }
    Ok(())
}

pub fn apply(w: &mut Workspace, op: Op) -> Result<(), StoreError> {
    match op {
        // 1.x `Select`: the chosen color also goes to the front of the history.
        Op::SetColor { hex } => {
            let hex = upper(&hex)?;
            w.remember(&hex);
            w.color = hex;
        }
        Op::Remember { hex } => w.remember(&upper(&hex)?),
        Op::Forget { hex } => w.history.retain(|h| !h.eq_ignore_ascii_case(&hex)),
        Op::ClearHistory => w.history.clear(),
        Op::Setting { key, value } => {
            match key.as_str() {
                "theme" => w.theme = serde_json::from_value(value).map_err(|_| bad())?,
                "language" => w.language = serde_json::from_value(value).map_err(|_| bad())?,
                "reduceMotion" => {
                    w.reduce_motion = serde_json::from_value(value).map_err(|_| bad())?
                }
                "reduceTransparency" => {
                    w.reduce_transparency = serde_json::from_value(value).map_err(|_| bad())?
                }
                "followSystemTheme" => {
                    w.follow_system_theme = serde_json::from_value(value).map_err(|_| bad())?
                }
                "autoCopy" => w.auto_copy = serde_json::from_value(value).map_err(|_| bad())?,
                "copyFormat" => w.copy_format = serde_json::from_value(value).map_err(|_| bad())?,
                "hexUppercase" => {
                    w.hex_uppercase = serde_json::from_value(value).map_err(|_| bad())?
                }
                "hexPrefix" => w.hex_prefix = serde_json::from_value(value).map_err(|_| bad())?,
                "globalShortcut" => {
                    w.global_shortcut = serde_json::from_value(value).map_err(|_| bad())?
                }
                "quickPick" => w.quick_pick = serde_json::from_value(value).map_err(|_| bad())?,
                "shortcut" => w.shortcut = serde_json::from_value(value).map_err(|_| bad())?,
                "libraryView" => {
                    w.library_view = serde_json::from_value(value).map_err(|_| bad())?
                }
                "useWaylandScreenSharing" => {
                    w.use_wayland_screen_sharing =
                        serde_json::from_value(value).map_err(|_| bad())?
                }
                "diagnosticsEnabled" => {
                    w.diagnostics_enabled = serde_json::from_value(value).map_err(|_| bad())?
                }
                "limit" => w.limit = serde_json::from_value(value).map_err(|_| bad())?,
                "fullGlass" | "minimizeToTray" | "systemCursor" | "customCursor"
                | "neutralCanvas" | "pinnedNavigation" | "comfortableText"
                    if value.is_boolean() =>
                {
                    w.extra.insert(key, value);
                }
                "dailyEnvelope" if value.is_boolean() => {
                    w.extra.insert(key, value);
                }
                "weeklyPalettes" if matches!(value.as_str(), Some("on" | "off")) => {
                    w.extra.insert(key, value);
                }
                "dailyTaste" if crate::palettes::is_taste(&value) => {
                    w.extra.insert(key, value);
                }
                _ => return Err(bad()),
            }
            w.history.truncate(w.limit.clamp(1, 256) as usize);
        }
        Op::AddPalette { name, colors } => {
            if w.palettes.len() >= MAX_PALETTES {
                return Err(StoreError::invalid(
                    "too_many_palettes",
                    "وصلت إلى الحد الأقصى للوحات.",
                ));
            }
            let colors = colors
                .iter()
                .map(|h| upper(h).map(|h| Swatch::from_hex(&h)))
                .collect::<Result<Vec<_>, _>>()?;
            w.palettes.push(Palette {
                name: name.trim().to_string(),
                colors,
                ..Palette::default()
            });
        }
        Op::RenamePalette { id, name } => {
            let name = name.trim().to_string();
            let old = std::mem::replace(&mut palette_mut(w, &id)?.name, name);
            // The new name is checked with the whole library, after this.
            roles::renamed(w, &id, &old, &now());
        }
        Op::DeletePalette { id } => {
            if w.palettes.len() <= 1 {
                return Err(StoreError::invalid("last_palette", "لا يمكن حذف آخر لوحة."));
            }
            w.palettes.retain(|p| p.id != id);
        }
        Op::SetProject { kind, id, project } => projects::set(w, &kind, &id, &project)?,
        Op::RenameProject { from, to } => projects::rename(w, &from, &to)?,
        Op::DeleteProject { name, contents } => projects::remove(w, &name, contents)?,
        Op::SetRoles { id, roles } => {
            if !roles_valid(&roles) {
                return Err(bad());
            }
            let roles = roles
                .into_iter()
                .map(|(k, v)| (k, v.to_ascii_uppercase()))
                .collect();
            roles::set(w, &id, roles, &now())?;
        }
        Op::AddColors { palette, hexes } => {
            let p = palette_mut(w, &palette)?;
            full(p, hexes.len())?;
            for h in hexes {
                p.colors.push(Swatch::from_hex(&upper(&h)?));
            }
        }
        Op::RenameColor { palette, id, name } => {
            palette_mut(w, &palette)?
                .colors
                .iter_mut()
                .find(|c| c.id == id)
                .ok_or_else(bad)?
                .name = name.trim().to_string()
        }
        Op::DeleteColors { palette, ids } => palette_mut(w, &palette)?
            .colors
            .retain(|c| !ids.contains(&c.id)),
        Op::Favorite { palette, id, value } => {
            palette_mut(w, &palette)?
                .colors
                .iter_mut()
                .find(|c| c.id == id)
                .ok_or_else(bad)?
                .favorite = value
        }
        Op::MoveColor { palette, id, to } => {
            let p = palette_mut(w, &palette)?;
            let from = p.colors.iter().position(|c| c.id == id).ok_or_else(bad)?;
            let c = p.colors.remove(from);
            p.colors.insert(to.min(p.colors.len()), c);
        }
        Op::MoveColorsTo { from, to, ids } => {
            if from == to {
                return Ok(());
            }
            let moving: Vec<Swatch> = palette_mut(w, &from)?
                .colors
                .iter()
                .filter(|c| ids.contains(&c.id))
                .cloned()
                .collect();
            let target = palette_mut(w, &to)?;
            full(target, moving.len())?;
            target.colors.extend(moving);
            palette_mut(w, &from)?
                .colors
                .retain(|c| !ids.contains(&c.id));
        }
        Op::Dedupe { palette } => {
            let mut seen = std::collections::HashSet::new();
            palette_mut(w, &palette)?
                .colors
                .retain(|c| seen.insert(c.hex.to_ascii_uppercase()));
        }
        Op::Import { mut palette, into } => match into {
            None => {
                roles::unlink(&mut palette);
                if w.palettes.len() >= MAX_PALETTES {
                    return Err(StoreError::invalid(
                        "too_many_palettes",
                        "وصلت إلى الحد الأقصى للوحات.",
                    ));
                }
                w.palettes.push(Palette {
                    id: pickerhub_store::model::new_id(),
                    ..palette
                });
            }
            Some(id) => {
                let target = palette_mut(w, &id)?;
                let unique = pickerhub_store::import::unique_against(&palette, &target.colors);
                full(target, unique.len())?;
                target.colors.extend(unique.into_iter().map(|c| Swatch {
                    id: pickerhub_store::model::new_id(),
                    ..c
                }));
            }
        },
        Op::SaveGradient { gradient } => match w.gradients.iter_mut().find(|g| g.id == gradient.id)
        {
            Some(g) => *g = gradient,
            None => w.gradients.push(gradient),
        },
        Op::DeleteGradient { id } => w.gradients.retain(|g| g.id != id),
        Op::PaletteTheme { palette, id } => roles::link(w, &palette, &id, &now())?,
        Op::SaveBoard { board } => {
            if !board.valid() {
                return Err(bad());
            }
            match w.boards.iter().position(|b| b.id == board.id) {
                Some(at) => w.boards[at] = *board,
                None if w.boards.len() >= MAX_BOARDS => {
                    return Err(StoreError::invalid(
                        "too_many_boards",
                        "وصلت إلى الحد الأقصى للوحات الإلهام.",
                    ));
                }
                None => w.boards.push(*board),
            }
        }
        Op::DeleteBoard { id } => {
            let before = w.boards.len();
            w.boards.retain(|b| b.id != id);
            if w.boards.len() == before {
                return Err(bad());
            }
        }
        Op::Archive { discovery } => {
            if !w.discoveries.iter().any(|d| d.id == discovery.id) {
                w.discoveries.insert(0, discovery);
                w.discoveries.truncate(MAX_DISCOVERIES);
            }
        }
        Op::BrandLock { role, hex } => match hex {
            Some(h) => {
                w.brand_locks.insert(role, upper(&h)?);
            }
            None => {
                w.brand_locks.remove(&role);
            }
        },
        Op::CreateTheme {
            id,
            name,
            source,
            colors,
        } => {
            if w.themes.len() >= MAX_THEMES {
                return Err(StoreError::invalid(
                    "too_many_themes",
                    "وصلت إلى الحد الأقصى للمظاهر.",
                ));
            }
            let id = if id.is_empty() {
                pickerhub_store::model::new_id()
            } else {
                id
            };
            if w.themes.iter().any(|t| t.id == id) {
                return Err(bad());
            }
            let doc = forge::ops::create(&id, &name, &now(), source, &colors)?;
            w.themes.insert(0, doc);
        }
        Op::RenameTheme { id, name } => forge::ops::rename(theme_mut(w, &id)?, &name, &now())?,
        Op::DeleteTheme { id } => {
            theme_mut(w, &id)?;
            w.themes.retain(|t| t.id != id);
        }
        Op::SetThemeRole {
            id,
            mode,
            role,
            hex,
        } => forge::ops::set_value(theme_mut(w, &id)?, &mode, &role, &hex, &now())?,
        Op::AssignThemeRole {
            id,
            role,
            primitive,
        } => forge::ops::assign(theme_mut(w, &id)?, &role, &primitive, &now())?,
        Op::LockThemeRole {
            id,
            mode,
            role,
            value,
        } => forge::ops::lock(theme_mut(w, &id)?, &mode, &role, value, &now())?,
        Op::ResetThemeRole { id, mode, role } => {
            forge::ops::reset(theme_mut(w, &id)?, &mode, &role, &now())?
        }
        Op::RepairTheme {
            id,
            mode,
            pair,
            hex,
        } => forge::ops::repair(theme_mut(w, &id)?, &mode, &pair, &hex, &now())?,
        Op::RepairThemeAll { id, mode } => {
            forge::ops::repair_all(theme_mut(w, &id)?, mode.as_deref(), &now())?;
        }
        Op::RevertThemeChange { id, change } => {
            forge::ops::revert(theme_mut(w, &id)?, &change, &now())?
        }
        Op::ThemeToPalette { id, mode } => {
            if w.palettes.len() >= MAX_PALETTES {
                return Err(StoreError::invalid(
                    "too_many_palettes",
                    "وصلت إلى الحد الأقصى للوحات.",
                ));
            }
            let english = w.language == "en";
            let theme = theme_mut(w, &id)?;
            let roles = theme.modes.get(&mode).ok_or_else(bad)?;
            let label = match (mode.as_str(), english) {
                ("light", true) => "Light",
                ("dark", true) => "Dark",
                ("light", false) => "فاتح",
                _ => "داكن",
            };
            let mut colors: Vec<Swatch> = Vec::new();
            for role in forge::ROLES {
                let hex = &roles[role].hex;
                if !colors.iter().any(|c| &c.hex == hex) {
                    colors.push(Swatch::from_hex(hex));
                }
            }
            let palette = Palette {
                // Cut as the library measures a name, in UTF-16 units.
                name: forge::clip(&format!("{} · {label}", theme.name), 100)
                    .trim()
                    .to_string(),
                roles: forge::PALETTE_ROLES
                    .iter()
                    .map(|r| (r.to_string(), roles[*r].hex.clone()))
                    .collect(),
                colors,
                ..Palette::default()
            };
            w.palettes.push(palette);
        }
        Op::SetThemeFont {
            id,
            role,
            script,
            font,
        } => {
            let font = font.map(|f| *f);
            forge::typography::set_font(theme_mut(w, &id)?, &role, &script, font, &now())?
        }
        Op::NoteThemeExport { id, format, file } => {
            forge::ops::note_export(theme_mut(w, &id)?, &format, &file, &now())
        }
    }
    settle(w);
    Ok(())
}
/// What follows from any edit: palettes and the themes of their roles agree, and the library says which version
/// can read it.
pub fn settle(w: &mut Workspace) {
    roles::mirror(w);
    w.settle();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operations_keep_the_library_valid() {
        let mut w = Workspace::default();
        let id = w.palettes[0].id.clone();
        apply(
            &mut w,
            Op::AddColors {
                palette: id.clone(),
                hexes: vec!["#ff0000".into(), "#FF0000".into(), "#00ff00".into()],
            },
        )
        .unwrap();
        assert_eq!(w.palettes[0].colors[0].hex, "#FF0000");
        assert_eq!(w.palettes[0].colors[0].name, "أحمر");
        apply(
            &mut w,
            Op::Dedupe {
                palette: id.clone(),
            },
        )
        .unwrap();
        assert_eq!(w.palettes[0].colors.len(), 2);
        let second = w.palettes[0].colors[1].id.clone();
        apply(
            &mut w,
            Op::MoveColor {
                palette: id.clone(),
                id: second,
                to: 0,
            },
        )
        .unwrap();
        assert_eq!(w.palettes[0].colors[0].hex, "#00FF00");
        apply(
            &mut w,
            Op::Setting {
                key: "theme".into(),
                value: "light".into(),
            },
        )
        .unwrap();
        assert_eq!(w.theme, "light");
        assert!(
            apply(
                &mut w,
                Op::Setting {
                    key: "version".into(),
                    value: 9.into()
                }
            )
            .is_err()
        );
        assert!(apply(&mut w, Op::DeletePalette { id: id.clone() }).is_err());
        apply(
            &mut w,
            Op::Setting {
                key: "limit".into(),
                value: 1.into(),
            },
        )
        .unwrap();
        apply(
            &mut w,
            Op::Remember {
                hex: "#123456".into(),
            },
        )
        .unwrap();
        apply(
            &mut w,
            Op::Remember {
                hex: "#654321".into(),
            },
        )
        .unwrap();
        assert_eq!(w.history, ["#654321"]);
        w.validate().unwrap();
    }

    fn create(w: &mut Workspace, id: &str) -> Result<(), StoreError> {
        let colors = [("#0E1A2B", 52.), ("#E6EEF5", 20.), ("#3B82F6", 12.)]
            .iter()
            .map(|(hex, percent)| SourceColor {
                hex: hex.to_string(),
                percent: *percent,
            })
            .collect();
        apply(
            w,
            Op::CreateTheme {
                id: id.into(),
                name: "Night".into(),
                source: forge::Source::default(),
                colors,
            },
        )
    }

    #[test]
    fn theme_operations_keep_the_library_valid() {
        let mut w = Workspace::default();
        create(&mut w, "t1").unwrap();
        assert_eq!(w.themes[0].source.kind, "image");
        assert!(create(&mut w, "t1").is_err(), "theme ids are unique");
        create(&mut w, "").unwrap();
        assert_eq!(w.themes.len(), 2);
        assert_eq!(w.themes[1].id, "t1", "the newest theme comes first");
        let refused = apply(
            &mut w,
            Op::SetThemeRole {
                id: "t1".into(),
                mode: "light".into(),
                role: "primary".into(),
                hex: "blue".into(),
            },
        )
        .unwrap_err();
        assert_eq!(refused.code(), "invalid_hex");
        assert!(
            apply(
                &mut w,
                Op::RenameTheme {
                    id: "missing".into(),
                    name: "x".into()
                }
            )
            .is_err()
        );
        apply(
            &mut w,
            Op::RepairThemeAll {
                id: "t1".into(),
                mode: None,
            },
        )
        .unwrap();
        assert_eq!(w.themes[1].problems(), 0);
        w.validate().unwrap();

        // Saved as a palette: every role's color once, the legacy roles assigned.
        let before = w.palettes.len();
        apply(
            &mut w,
            Op::ThemeToPalette {
                id: "t1".into(),
                mode: "dark".into(),
            },
        )
        .unwrap();
        let p = &w.palettes[before];
        assert_eq!(p.name, "Night · داكن");
        assert_eq!(p.roles.len(), 7);
        assert_eq!(
            p.roles["background"],
            w.themes[1].token("dark", "background").unwrap().hex
        );
        let mut hexes: Vec<&str> = p.colors.iter().map(|c| c.hex.as_str()).collect();
        hexes.sort_unstable();
        hexes.dedup();
        assert_eq!(hexes.len(), p.colors.len());
        w.validate().unwrap();

        // A name as long as a theme's may be still makes a palette the library accepts: the cut is
        // by UTF-16 units, so characters outside the basic plane are not counted as one.
        let long = "🎨".repeat(50);
        apply(
            &mut w,
            Op::RenameTheme {
                id: "t1".into(),
                name: long.clone(),
            },
        )
        .unwrap();
        apply(
            &mut w,
            Op::ThemeToPalette {
                id: "t1".into(),
                mode: "light".into(),
            },
        )
        .unwrap();
        assert_eq!(w.palettes.last().unwrap().name, long);
        w.validate().unwrap();

        // The export note is not an edit to undo.
        let note = Op::NoteThemeExport {
            id: "t1".into(),
            format: "css".into(),
            file: "Night.css".into(),
        };
        assert!(!note.recorded());
        assert_eq!(note.theme(), Some("t1"));
        apply(&mut w, note).unwrap();
        assert_eq!(w.themes[1].export.file, "Night.css");
        assert_eq!(
            Op::ThemeToPalette {
                id: "t1".into(),
                mode: "dark".into()
            }
            .theme(),
            None,
            "it changes the palettes too"
        );

        apply(&mut w, Op::DeleteTheme { id: "t1".into() }).unwrap();
        assert!(apply(&mut w, Op::DeleteTheme { id: "t1".into() }).is_err());
        while w.themes.len() < MAX_THEMES {
            let id = format!("n{}", w.themes.len());
            create(&mut w, &id).unwrap();
        }
        assert_eq!(
            create(&mut w, "over").unwrap_err().code(),
            "too_many_themes"
        );
        w.validate().unwrap();
    }

    #[test]
    fn a_themes_fonts_are_edits_and_leave_its_colors_alone() {
        let mut w = Workspace::default();
        create(&mut w, "t1").unwrap();
        let before = w.clone();
        let set = |role: &str, family: Option<&str>| Op::SetThemeFont {
            id: "t1".into(),
            role: role.into(),
            script: "arabic".into(),
            font: family.map(|family| {
                Box::new(forge::typography::ThemeFont {
                    family: family.into(),
                    style: "Bold".into(),
                    weight: 700.,
                    generic: "sans-serif".into(),
                    ..Default::default()
                })
            }),
        };
        assert!(set("heading", Some("Cairo")).recorded(), "it can be undone");
        assert_eq!(set("heading", None).theme(), Some("t1"));
        apply(&mut w, set("heading", Some("Cairo"))).unwrap();
        w.validate().unwrap();
        assert_eq!(w.themes[0].typography["heading"]["arabic"].family, "Cairo");
        assert_eq!(w.themes[0].modes, before.themes[0].modes);
        assert!(apply(&mut w, set("title", Some("Cairo"))).is_err());
        let refused = apply(&mut w, set("body", Some(" "))).unwrap_err();
        assert_eq!(refused.code(), "invalid_font");
        apply(&mut w, set("heading", None)).unwrap();
        w.themes[0].updated_at = before.themes[0].updated_at.clone();
        assert!(w == before, "nothing of it is left");
    }

    #[test]
    fn a_palettes_roles_are_a_theme_from_when_they_are_opened() {
        let mut w = Workspace::default();
        let id = w.palettes[0].id.clone();
        let roles = |primary: &str| {
            [
                ("background", "#FFFFFF"),
                ("text", "#111111"),
                ("primary", primary),
            ]
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .into()
        };
        let set = |primary: &str| Op::SetRoles {
            id: id.clone(),
            roles: roles(primary),
        };
        apply(&mut w, set("#1C63C7")).unwrap();
        assert!(w.themes.is_empty(), "nothing changes until they are opened");
        let open = Op::PaletteTheme {
            palette: id.clone(),
            id: "t1".into(),
        };
        assert!(
            open.recorded() && open.theme().is_none(),
            "the palette changes too"
        );
        apply(&mut w, open).unwrap();
        assert_eq!(
            w.themes[0].token("light", "primary").unwrap().hex,
            "#1C63C7"
        );
        // From the palette, and from Theme Forge.
        apply(&mut w, set("#A8321F")).unwrap();
        assert_eq!(
            w.themes[0].token("light", "primary").unwrap().hex,
            "#A8321F"
        );
        apply(
            &mut w,
            Op::SetThemeRole {
                id: "t1".into(),
                mode: "light".into(),
                role: "text".into(),
                hex: "#222222".into(),
            },
        )
        .unwrap();
        assert_eq!(w.palettes[0].roles["text"], "#222222");
        // A copy keeps the colors and gets a theme of its own when it is opened.
        let copy = w.palettes[0].clone();
        apply(
            &mut w,
            Op::Import {
                palette: copy,
                into: None,
            },
        )
        .unwrap();
        assert_eq!(w.palettes[1].roles, w.palettes[0].roles);
        assert_eq!(pickerhub_store::roles::theme_id(&w.palettes[1]), None);
        apply(&mut w, Op::DeleteTheme { id: "t1".into() }).unwrap();
        assert_eq!(pickerhub_store::roles::theme_id(&w.palettes[0]), None);
        assert_eq!(w.palettes[0].roles["text"], "#222222");
        w.validate().unwrap();
    }
}
