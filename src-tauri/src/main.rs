//! PickerHub 2: the Tauri shell around the Rust color core and library store.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod capture;
mod fonts;
mod lens;
#[cfg(target_os = "linux")]
mod page;
mod region;
mod report;
mod system;
mod update;

// What the phone companion shares with this app (crates/shell).
use pickerhub_shell::{
    boards, commands, edit, files, images, palettes, projects, shot, state, support, weekly,
};

use state::AppState;
use tauri::{Manager, WindowEvent};

/// What the workbench remembers between sessions: its place, size and maximized state, but not
/// whether it was showing, so a session that ended in the tray still opens to a window.
pub const WINDOW_STATE: tauri_plugin_window_state::StateFlags =
    tauri_plugin_window_state::StateFlags::all()
        .difference(tauri_plugin_window_state::StateFlags::VISIBLE);
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

fn main() {
    support::launched();
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version") {
        println!("PickerHub {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    // The font engine is this same program without a window (src-tauri/src/fonts/host.rs).
    if args.get(1).is_some_and(|a| a == fonts::wire::FLAG) {
        fonts::host::run(&args[2..]);
        return;
    }
    // --preview-envelope opens the palette-of-the-day envelope in a throwaway library.
    let preview = args.iter().any(|a| a == "--preview-envelope");
    if preview && std::env::var_os("PICKERHUB_DATA_DIR").is_none() {
        let dir = std::env::temp_dir().join(format!("pickerhub-preview-{}", std::process::id()));
        // SAFETY: set before any thread is started.
        unsafe { std::env::set_var("PICKERHUB_DATA_DIR", &dir) };
    }

    let builder = tauri::Builder::default();
    // QA builds load the interface's test hooks (crates/shell/src/shot.rs).
    #[cfg(feature = "qa")]
    let builder = builder.plugin(shot::plugin());
    // The updater exists only in builds made with a release key (src-tauri/src/update.rs).
    #[cfg(feature = "updater")]
    let builder = match update::plugin() {
        Some(plugin) => builder.plugin(plugin).manage(update::Pending::default()),
        None => builder,
    };
    builder
        // A second launch only brings the first window forward; it never opens a second library.
        // It also brings back a window that was put away in the tray.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            system::show(app)
        }))
        // Only the workbench remembers its place; the lens windows follow the pointer.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(WINDOW_STATE)
                .with_denylist(
                    &[
                        "lens",
                        "overlay-0",
                        "overlay-1",
                        "overlay-2",
                        "overlay-3",
                        "overlay-4",
                        "overlay-5",
                    ]
                    .into_iter()
                    .chain(region::LABELS)
                    .collect::<Vec<_>>(),
                )
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(system::System::default())
        .manage(fonts::sources::Sources::default())
        .manage(fonts::engine::Engine::default())
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            // Unwritten edits keep the window open, and the interface offers to retry or save a
            // backup. With "Close to tray", closing puts the workbench in the tray instead of
            // quitting, and the tray's item turns to Show at once.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if let Err(error) = window.state::<AppState>().ensure_saved() {
                    use tauri::Emitter;
                    api.prevent_close();
                    let _ = window.emit("save-failed", error);
                } else if system::closes_to_tray(window.app_handle()) {
                    api.prevent_close();
                    system::hide(window.app_handle());
                }
                return;
            }
            system::observe(window, event);
        })
        .manage(lens::Lens::default())
        .manage(weekly::Weekly::default())
        .manage(images::Pixels::default())
        .manage(region::Regions::default())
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
            weekly::weekly_check,
            report::support_report,
            shot::qa_report,
            images::analyze_image,
            images::cancel_image,
            images::image_pixel,
            boards::board_picture_add,
            boards::board_picture_paste,
            boards::board_picture,
            boards::board_usage,
            boards::board_tidy,
            images::analyze_image_file,
            images::paste_image,
            fonts::font_open,
            fonts::font_open_file,
            fonts::font_paste,
            fonts::font_capture,
            region::region_still,
            region::region_done,
            region::region_next,
            fonts::font_adopt,
            fonts::font_release,
            fonts::font_lines,
            fonts::font_crop,
            fonts::font_match,
            fonts::font_cancel,
            fonts::font_draw,
            fonts::font_refresh,
            fonts::font_import,
            fonts::font_remove,
            fonts::font_license,
            fonts::font_save,
            fonts::font_link,
            fonts::font_find,
            fonts::font_portable,
            fonts::font_code,
            fonts::font_close,
            capture::pick,
            capture::pick_many,
            lens::lens_sample,
            lens::lens_backdrop,
            lens::lens_latest,
            lens::lens_done,
            lens::stop_sharing,
            lens::start_sharing,
            support::log_timing,
            update::update_supported,
            update::update_check,
            update::update_install,
            lens::capture_portal,
            lens::sharing,
            system::show_window,
            system::window_canvas,
            system::tray_labels,
            system::tray_available,
            system::apply_shortcut,
        ])
        .setup(move |app| {
            // Full hinting (a GNOME setting) rounds every glyph advance to whole pixels, and WebKit
            // then loses most word spaces in small Latin text. Slight hinting keeps the vertical
            // snapping and the true advances; it applies to this app only.
            #[cfg(target_os = "linux")]
            if let Some(settings) = gtk::Settings::default() {
                use gtk::prelude::GtkSettingsExt;
                settings.set_gtk_xft_hinting(1);
                settings.set_gtk_xft_hintstyle(Some("hintslight"));
            }
            let folder = pickerhub_store::data_folder();
            match AppState::open(folder, preview) {
                Ok(state) => {
                    // Not after a recovery: the library that shows the pictures may be the lost one.
                    if state.recovery_notice.is_none() {
                        boards::tidy(&state);
                    }
                    app.manage(state);
                }
                Err(e) => {
                    // 1.x holds the lock, or the library is from a newer version: say so and stop.
                    app.dialog()
                        .message(e.message())
                        .title("PickerHub")
                        .kind(MessageDialogKind::Error)
                        .blocking_show();
                    std::process::exit(1);
                }
            }
            #[cfg(target_os = "linux")]
            if let Some(window) = app.get_webview_window("main") {
                page::keep(&window);
            }
            // A desktop without a tray host still runs the app; only the menu is missing.
            if let Err(e) = system::tray(app.handle()) {
                eprintln!("PickerHub: no tray icon ({e})");
            }
            shot::schedule(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("PickerHub failed to start")
        .run(|app, event| {
            // macOS: clicking the Dock icon brings back a window that was put away in the tray.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = event
            {
                system::show(app);
            }
            let _ = (app, event);
        });
}
