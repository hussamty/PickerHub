//! Everything the interface can ask of Rust. Each command validates its input itself.
use crate::edit::{self, Op};
use crate::state::{AppError, AppState, Snapshot};
use pickerhub::color::Color;
use pickerhub_store::model::{is_hex, parse_hex};
use pickerhub_store::{Backup, Workspace, export};
use serde::Serialize;
use serde_json::{Value, json};
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

fn color(hex: &str) -> Result<Color, AppError> {
    parse_hex(hex).ok_or_else(|| AppError::new("invalid_hex", "أدخل ست خانات HEX."))
}

// ---------- Startup ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    #[serde(flatten)]
    snapshot: Snapshot,
    recovery_notice: Option<String>,
    platform: &'static str,
    session: String,
    profile: String,
    version: &'static str,
    preview: bool,
}

#[tauri::command]
pub fn boot(state: State<'_, AppState>) -> Boot {
    crate::support::follow(state.workspace().diagnostics_enabled, state.folder());
    use std::hash::{Hash, Hasher};
    let mut profile = std::collections::hash_map::DefaultHasher::new();
    state.folder().hash(&mut profile);
    Boot {
        profile: format!("{:016x}", profile.finish()),
        snapshot: state.snapshot(),
        recovery_notice: state.recovery_notice.clone(),
        platform: std::env::consts::OS,
        session: std::env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        version: env!("CARGO_PKG_VERSION"),
        preview: state.preview,
    }
}

// ---------- Colors ----------

/// Name, family, formats, ink, and contrast against white and black, for one color.
pub fn info(c: Color) -> Value {
    let mut v = c.describe();
    v["white"] = json!(c.ratio(Color(255, 255, 255)));
    v["black"] = json!(c.ratio(Color(0, 0, 0)));
    v
}

#[tauri::command]
pub fn describe(state: State<'_, AppState>, hex: String) -> Result<Value, AppError> {
    let c = color(&hex)?;
    Ok(state.describe_cached(c, || info(c)))
}

/// Many colors at once, for swatch grids: hex, name in both languages and ink.
#[tauri::command]
pub fn names(state: State<'_, AppState>, hexes: Vec<String>) -> Result<Vec<Value>, AppError> {
    hexes
        .iter()
        .take(4096)
        .map(|h| {
            let c = color(h)?;
            let v = state.describe_cached(c, || info(c));
            let (prev_name, prev_english) = pickerhub::names::previous(c);
            Ok(json!({
                "hex": v["hex"],
                "name": v["name"],
                "english": v["english"],
                "prevName": prev_name,
                "prevEnglish": prev_english,
                "ink": v["ink"],
                "base": v["base"],
                "family": v["family"],
                "shade": v["shade"]
            }))
        })
        .collect()
}

/// Everything one frame of the picker needs, in a single round trip.
#[tauri::command]
pub fn frame(state: State<'_, AppState>, hex: String, kind: u32) -> Result<Value, AppError> {
    let c = color(&hex)?;
    let mut v = state.describe_cached(c, || info(c));
    v["harmony"] = c
        .harmonies(kind)
        .into_iter()
        .map(|h| {
            let ink = parse_hex(&h).map(|c| c.ink().hex()).unwrap_or_default();
            json!({"hex": h, "ink": ink})
        })
        .collect();
    let (h, s, l, sv, val) = c.hs();
    v["hsl"] = json!([h, s, l]);
    v["hsv"] = json!([h, sv, val]);
    Ok(v)
}

#[tauri::command]
pub fn matrix(hexes: Vec<String>) -> Result<Vec<Vec<f64>>, AppError> {
    if hexes.len() > 12 {
        return Err(AppError::new("invalid", "طلب غير صالح."));
    }
    let colors = hexes
        .iter()
        .map(|h| color(h))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(colors
        .iter()
        .map(|fg| colors.iter().map(|bg| fg.ratio(*bg)).collect())
        .collect())
}

/// Protanopia, deuteranopia, tritanopia and achromatopsia previews.
#[tauri::command]
pub fn visions(hexes: Vec<String>) -> Result<Vec<Vec<String>>, AppError> {
    if hexes.len() > 48 {
        return Err(AppError::new("invalid", "طلب غير صالح."));
    }
    hexes.iter().map(|hex| vision(hex)).collect()
}

fn vision(hex: &str) -> Result<Vec<String>, AppError> {
    Ok(pickerhub::vision::simulate(color(hex)?)
        .iter()
        .map(|c| c.hex())
        .collect())
}

/// The value a copy action puts on the clipboard, in the format chosen in Settings.
pub fn copy_value(w: &Workspace, hex: &str) -> String {
    let Some(c) = parse_hex(hex) else {
        return hex.to_string();
    };
    match w.copy_format.as_str() {
        format @ ("OKLCH" | "RGBA") => c.describe()["formats"][format]
            .as_str()
            .unwrap_or(hex)
            .into(),
        "RGB" => format!("rgb({}, {}, {})", c.0, c.1, c.2),
        "HSL" => c.describe()["formats"]["HSL"]
            .as_str()
            .unwrap_or(hex)
            .to_string(),
        _ => {
            let digits = &hex[1..];
            let digits = if w.hex_uppercase {
                digits.to_ascii_uppercase()
            } else {
                digits.to_ascii_lowercase()
            };
            if w.hex_prefix {
                format!("#{digits}")
            } else {
                digits
            }
        }
    }
}

// ---------- Library ----------

#[tauri::command]
pub async fn edit_changes(
    state: State<'_, AppState>,
    ops: Vec<Op>,
    base: u64,
) -> Result<Value, AppError> {
    if ops.len() == 1
        && matches!(
            &ops[0],
            Op::SetColor { .. }
                | Op::Remember { .. }
                | Op::Forget { .. }
                | Op::ClearHistory
                | Op::Favorite { .. }
        )
    {
        return state.edit_small(ops.into_iter().next().unwrap(), base);
    }
    if !ops.is_empty() && ops.iter().all(|op| matches!(op, Op::Setting { .. })) {
        let reply = state.edit_settings(ops, base)?;
        crate::support::follow(state.workspace().diagnostics_enabled, state.folder());
        return Ok(reply);
    }
    if ops.len() == 1 && ops[0].theme().is_some() {
        return state.edit_theme(ops.into_iter().next().unwrap(), base);
    }
    let record = ops.iter().any(Op::recorded);
    state.change(
        record,
        |w| {
            for op in ops {
                edit::apply(w, op)?;
            }
            Ok(())
        },
        |w, before| {
            crate::support::follow(w.diagnostics_enabled, state.folder());
            state.edit_reply(w, base, before, None)
        },
    )
}

#[tauri::command]
pub async fn recover_save(state: State<'_, AppState>, discard: bool) -> Result<Snapshot, AppError> {
    state.recover(discard)
}

#[tauri::command]
pub async fn undo(state: State<'_, AppState>) -> Result<Snapshot, AppError> {
    state.travel(false)
}

#[tauri::command]
pub async fn redo(state: State<'_, AppState>) -> Result<Snapshot, AppError> {
    state.travel(true)
}

#[tauri::command]
pub fn copy(
    app: AppHandle,
    state: State<'_, AppState>,
    text: String,
    raw: Option<bool>,
) -> Result<String, AppError> {
    let value = if raw.unwrap_or(false) || !is_hex(&text) {
        text
    } else {
        copy_value(&state.workspace(), &text)
    };
    app.clipboard()
        .write_text(value.clone())
        .map_err(|e| AppError::new("clipboard", "تعذّر النسخ").with_detail(e))?;
    Ok(value)
}

// ---------- Files: every read and write goes through a system dialog the user answers ----------

pub fn save_dialog(
    app: &AppHandle,
    name: &str,
    text: impl AsRef<[u8]>,
) -> Result<Option<String>, AppError> {
    let ext = name.rsplit('.').next().unwrap_or("txt").to_string();
    if let Some(folder) = crate::shot::saves() {
        return pickerhub_store::atomic_write(&folder.join(name), text.as_ref())
            .map(|()| Some(name.to_string()))
            .map_err(|e| AppError::new("save_failed", "تعذّر حفظ الملف").with_detail(e));
    }
    let Some(path) = app
        .dialog()
        .file()
        .set_file_name(name)
        .add_filter(ext.to_uppercase(), &[&ext])
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = path
        .into_path()
        .map_err(|_| AppError::new("save_failed", "تعذّر حفظ الملف"))?;
    pickerhub_store::atomic_write(&path, text.as_ref())
        .map_err(|e| AppError::new("save_failed", "تعذّر حفظ الملف").with_detail(e))?;
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
}

fn open_dialog(
    app: &AppHandle,
    title: &str,
    exts: &[&str],
    max: u64,
) -> Result<Option<(String, Vec<u8>)>, AppError> {
    let Some(path) = app
        .dialog()
        .file()
        .set_title(title)
        .add_filter("", exts)
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = path
        .into_path()
        .map_err(|_| AppError::new("open_failed", "تعذّر فتح الملف"))?;
    let size = std::fs::metadata(&path)
        .map(|m| m.len())
        .unwrap_or(u64::MAX);
    if size > max {
        return Err(AppError::new("too_large", "الملف أكبر من الحد المسموح."));
    }
    let bytes = std::fs::read(&path)
        .map_err(|e| AppError::new("open_failed", "تعذّر فتح الملف").with_detail(e))?;
    Ok(Some((
        path.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        bytes,
    )))
}

#[tauri::command]
pub async fn export_palette(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    format: String,
) -> Result<Option<String>, AppError> {
    let (name, text) = {
        let w = state.workspace();
        let p = w
            .palettes
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| AppError::from(&pickerhub_store::StoreError::invalid_library()))?;
        (
            export::file_name(p, &format),
            export::palette_bytes(p, &format)?,
        )
    };
    save_dialog(&app, &name, &text)
}

/// Colors that are not a saved palette (the picker's color, a harmony, an image's colors) in any
/// palette format. Each entry is `[name, hex]`.
#[tauri::command]
pub async fn export_colors(
    app: AppHandle,
    name: String,
    colors: Vec<(String, String)>,
    format: String,
) -> Result<Option<String>, AppError> {
    let mut p = pickerhub_store::Palette {
        name: name.trim().chars().take(100).collect(),
        ..Default::default()
    };
    if p.name.trim().is_empty() {
        p.name = "PickerHub".into();
    }
    for (n, hex) in colors.into_iter().take(pickerhub_store::model::MAX_COLORS) {
        color(&hex)?;
        p.colors.push(pickerhub_store::Swatch {
            name: n,
            hex: hex.to_ascii_uppercase(),
            ..Default::default()
        });
    }
    save_dialog(
        &app,
        &export::file_name(&p, &format),
        export::palette_bytes(&p, &format)?,
    )
}

/// Any text the interface built from Rust-made content (semantic CSS, tokens, gradient CSS).
#[tauri::command]
pub async fn export_text(
    app: AppHandle,
    name: String,
    text: String,
) -> Result<Option<String>, AppError> {
    if text.len() > 16 << 20 || name.contains(['/', '\\']) {
        return Err(AppError::new("invalid", "طلب غير صالح."));
    }
    save_dialog(&app, &name, &text)
}

#[tauri::command]
pub fn semantic(kind: String, themes: export::Themes) -> Result<(String, String), AppError> {
    Ok(match kind.as_str() {
        "css" => ("palette.css".into(), export::semantic_css(&themes)?),
        "tailwind" => (
            "palette.theme.css".into(),
            export::semantic_tailwind(&themes)?,
        ),
        "tokens" => (
            "palette.tokens.json".into(),
            export::semantic_tokens(&themes)?,
        ),
        "report" => (
            "palette.contrast.json".into(),
            export::contrast_report(&themes)?,
        ),
        _ => return Err(AppError::new("invalid", "طلب غير صالح.")),
    })
}

/// A theme as CSS, Tailwind or design tokens: the file name to suggest, and the text.
#[tauri::command]
pub fn theme_export(
    state: State<'_, AppState>,
    id: String,
    format: String,
    modes: Vec<String>,
) -> Result<(String, String), AppError> {
    let w = state.workspace();
    let doc = w
        .themes
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(pickerhub_store::StoreError::invalid_library)?;
    Ok((
        pickerhub_store::theme_export::file_name(doc, &format),
        pickerhub_store::theme_export::render(doc, &format, &modes)?,
    ))
}

#[tauri::command]
pub fn contrast_checks(roles: std::collections::BTreeMap<String, String>) -> Vec<Value> {
    export::contrast_checks(&roles)
}

#[derive(Serialize)]
pub struct ImportPreview {
    palette: pickerhub_store::Palette,
    unique: usize,
    duplicates: usize,
}

#[tauri::command]
pub async fn import_palette(
    app: AppHandle,
    state: State<'_, AppState>,
    into: String,
) -> Result<Option<ImportPreview>, AppError> {
    let title = if state.workspace().language == "ar" {
        "استيراد لوحة"
    } else {
        "Import palette"
    };
    let Some((file, bytes)) = open_dialog(&app, title, &["json", "css", "scss", "gpl"], 2 << 20)?
    else {
        return Ok(None);
    };
    let palette = export::import_file(&file, &bytes)?;
    let w = state.workspace();
    let existing = w
        .palettes
        .iter()
        .find(|p| p.id == into)
        .map(|p| p.colors.as_slice())
        .unwrap_or(&[]);
    let unique = export::unique_against(&palette, existing).len();
    Ok(Some(ImportPreview {
        duplicates: palette.colors.len() - unique,
        unique,
        palette,
    }))
}

#[tauri::command]
pub async fn backup_export(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let text = state.export_backup()?;
    save_dialog(&app, "PickerHub-backup.json", &text)
}

#[tauri::command]
pub async fn backup_restore(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Snapshot>, AppError> {
    let Some((_, bytes)) = open_dialog(&app, "نسخة PickerHub", &["json"], 16 << 20)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes)
        .map_err(|_| AppError::from(&pickerhub_store::StoreError::invalid_backup()))?;
    let backup = Backup::parse(&text)?;
    let snapshot = state.restore(&backup)?;
    crate::support::follow(snapshot.workspace.diagnostics_enabled, state.folder());
    Ok(Some(snapshot))
}

// ---------- Palette of the day ----------

#[tauri::command]
pub fn daily(
    state: State<'_, AppState>,
    action: String,
    value: Option<String>,
) -> Result<Value, AppError> {
    // The envelope preview runs in a throwaway library and may seal the envelope again.
    if action == "reset" {
        if !state.preview {
            return Err(AppError::new("invalid", "طلب غير صالح."));
        }
        let _ = std::fs::remove_file(state.folder().join("daily_palette_state.json"));
        return Ok(json!({"state": "sealed"}));
    }
    let request = json!({"dir": state.folder().to_string_lossy(), "action": action, "value": value.unwrap_or_default()});
    let answer = pickerhub::daily::request(&request.to_string());
    if let Some(e) = answer.get("error").and_then(Value::as_str) {
        return Err({
            let mut error = AppError::new("daily", e);
            error.detail = answer["detail"].as_str().map(str::to_owned);
            error
        });
    }
    Ok(answer)
}

// ---------- Support ----------

/// A report a user can attach to a bug: the build, the platform and the shape of the library.
/// It never contains colors, names, images or file paths.
#[tauri::command]
pub async fn support_report(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let w = state.workspace().clone();
    let report = json!({
        "app": "PickerHub",
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "session": std::env::var("XDG_SESSION_TYPE").unwrap_or_default(),
        "capture": format!("{:?}", pickerhub_capture::backend()),
        "library": {
            "schema": w.version,
            "palettes": w.palettes.len(),
            "colors": w.palettes.iter().map(|p| p.colors.len()).sum::<usize>(),
            "gradients": w.gradients.len(),
            "themes": w.themes.len(),
            "history": w.history.len(),
            "discoveries": w.discoveries.len(),
        },
        "settings": {
            "language": w.language, "theme": w.theme, "followSystemTheme": w.follow_system_theme,
            "reduceMotion": w.reduce_motion, "reduceTransparency": w.reduce_transparency,
            "autoCopy": w.auto_copy, "copyFormat": w.copy_format, "globalShortcut": w.global_shortcut,
            "quickPick": w.quick_pick, "useWaylandScreenSharing": w.use_wayland_screen_sharing,
        },
        "recovered": state.recovery_notice.is_some(),
        // This session's timings and error codes, when the user turned the local log on.
        "log": crate::support::recent(),
    });
    save_dialog(
        &app,
        "PickerHub-diagnostics.json",
        serde_json::to_string_pretty(&report).unwrap(),
    )
}
