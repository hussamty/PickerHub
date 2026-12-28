//! Everything the interface can ask of Rust. Each command validates its input itself.
use crate::edit::{self, Op};
use crate::files;
use crate::state::{AppError, AppState, Snapshot};
use pickerhub::color::Color;
use pickerhub_images::qr;
use pickerhub_store::model::{is_hex, parse_hex};
use pickerhub_store::{Workspace, export, import};
use serde::Serialize;
use serde_json::{Value, json};
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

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
    let name = ops.iter().find(|op| op.recorded()).map(Op::name);
    state.change(
        name,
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

// ---------- Files ----------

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
        let p = export::in_language(p, &w.language);
        (
            export::file_name(&p, &format),
            export::palette_bytes(&p, &format)?,
        )
    };
    files::save(&app, &name, &text)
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
    files::save(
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
    files::save(&app, &name, &text)
}

/// A picture the interface drew (a gradient), saved as it is. The name rides in a header beside its bytes.
#[tauri::command]
pub async fn export_png(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<Option<String>, AppError> {
    let invalid = || AppError::new("invalid", "طلب غير صالح.");
    let bytes = crate::body::bytes(&request)?;
    let name = crate::body::header(&request, "x-name").unwrap_or_default();
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || !name.ends_with(".png")
        || name.contains(['/', '\\'])
    {
        return Err(invalid());
    }
    files::save(&app, &name, bytes)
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

#[derive(Serialize)]
pub struct ImportPreview {
    /// The palette read, and what the file held besides colors.
    #[serde(flatten)]
    found: import::Import,
    unique: usize,
    duplicates: usize,
}

/// A palette also comes in as a picture of its QR code.
const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
fn from_code(bytes: &[u8]) -> Result<import::Import, AppError> {
    let picture = crate::images::decode(bytes)?;
    let (name, colors) = qr::read(&picture)
        .iter()
        .find_map(|text| qr::palette_in(text))
        .ok_or_else(|| {
            AppError::new(
                "no_code",
                "لا يوجد رمز QR للألوان في هذه الصورة. لاستخراج ألوانها افتحها في «ألوان من صورة».",
            )
        })?;
    let mut found = import::Import::default();
    found.palette.name = if name.is_empty() { "QR".into() } else { name };
    found.palette.colors = colors
        .iter()
        .map(|hex| pickerhub_store::Swatch::from_hex(hex))
        .collect();
    Ok(found)
}
/// A small palette as a QR code: how many squares it has each way, the dark ones as an SVG path, and the text
/// a camera reads from it.
#[tauri::command]
pub fn palette_code(name: String, colors: Vec<String>) -> Result<Value, AppError> {
    let too_many = || {
        AppError::new(
            "code_full",
            "يتسع رمز QR لـ24 لوناً فقط. شارك اللوحة كملف بدلاً منه.",
        )
    };
    if colors.len() > qr::MAX_COLORS {
        return Err(too_many());
    }
    for hex in &colors {
        color(hex)?;
    }
    let text = qr::palette_text(&name, &colors);
    let code = qr::write(&text).ok_or_else(too_many)?;
    Ok(json!({"size": code.size, "path": code.path, "text": text}))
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
    let kinds = [&import::EXTENSIONS[..], &PICTURES].concat();
    let Some((file, bytes)) = files::open(&app, title, &kinds, crate::images::MAX_BYTES as u64)?
    else {
        return Ok(None);
    };
    let found = if pickerhub_images::readable(&bytes) {
        tokio::task::block_in_place(|| from_code(&bytes))?
    } else {
        import::import_file(&file, &bytes)?
    };
    let w = state.workspace();
    let existing = w
        .palettes
        .iter()
        .find(|p| p.id == into)
        .map(|p| p.colors.as_slice())
        .unwrap_or(&[]);
    let unique = import::unique_against(&found.palette, existing).len();
    Ok(Some(ImportPreview {
        duplicates: found.palette.colors.len() - unique,
        unique,
        found,
    }))
}
