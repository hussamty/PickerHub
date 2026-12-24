//! The support report.
use crate::files;
use crate::state::{AppError, AppState};
use serde_json::json;
use tauri::{AppHandle, State};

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
    files::save(
        &app,
        "PickerHub-diagnostics.json",
        serde_json::to_string_pretty(&report).unwrap(),
    )
}
