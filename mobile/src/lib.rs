//! PickerHub's phone companion: the desktop app's library, commands and pages (`crates/shell`, `ui/src`) on a
//! phone, with a page of its own for the camera. It uses the network to look for a newer version of itself, when asked to
//! (`update.rs`), and for nothing else.
mod phone;
mod update;

use pickerhub_shell::{boards, commands, files, images, palettes, projects, shot, sources, state};
use pickerhub_shell::{support, weekly};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    support::launched();
    let builder = tauri::Builder::default();
    #[cfg(feature = "qa")]
    let builder = builder.plugin(shot::plugin());
    builder
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(phone::plugin())
        .plugin(update::plugin())
        .manage(update::Found::default())
        .manage(sources::Sources::default())
        .manage(images::Pixels::default())
        .manage(weekly::Weekly::default())
        .invoke_handler(tauri::generate_handler![
            commands::boot,
            commands::describe,
            commands::names,
            commands::frame,
            commands::matrix,
            commands::visions,
            commands::edit_changes,
            commands::recover_save,
            commands::undo,
            commands::redo,
            commands::copy,
            commands::export_palette,
            commands::export_colors,
            commands::export_text,
            commands::export_png,
            commands::theme_export,
            commands::import_palette,
            commands::palette_code,
            projects::backup_export,
            projects::backup_restore,
            projects::project_export,
            projects::project_open,
            palettes::collection,
            palettes::palette_days,
            palettes::palette_view,
            palettes::palette_tune,
            palettes::palette_shuffle,
            palettes::palette_assign,
            weekly::weekly_supported,
            images::analyze_image,
            images::analyze_image_file,
            images::cancel_image,
            images::image_pixel,
            boards::board_picture_add,
            boards::board_picture,
            boards::board_usage,
            boards::board_tidy,
            support::log_timing,
            shot::qa_report,
            phone::phone_offer,
            phone::phone_share,
            phone::phone_edges,
            phone::phone_camera,
            phone::phone_settings,
            phone::phone_leave,
            phone::camera_code,
            update::update_supported,
            update::update_check,
            update::update_install,
        ])
        .setup(|app| {
            // Tests, in a desktop window, bring a folder of their own as they do for the desktop app.
            let folder = if std::env::var_os("PICKERHUB_DATA_DIR").is_some() {
                pickerhub_store::data_folder()
            } else {
                app.path().app_data_dir()?.join("PickerHub")
            };
            let cache = app
                .path()
                .app_cache_dir()
                .unwrap_or_else(|_| folder.clone());
            app.manage(files::Phone::new(&cache));
            let state = state::AppState::open(folder, false)?;
            if state.recovery_notice.is_none() {
                boards::tidy(&state);
            }
            app.manage(state);
            shot::schedule(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the companion starts");
}
