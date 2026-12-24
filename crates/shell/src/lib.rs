//! What the desktop app (`src-tauri`) and the phone companion (`mobile`) share: the open library with its undo
//! history, every edit to it, and the commands their common interface calls. What only one of them has, such as
//! the eyedropper, the tray and Font Finder, stays there.
pub mod boards;
pub mod body;
pub mod commands;
pub mod edit;
pub mod files;
pub mod images;
pub mod palettes;
pub mod projects;
pub mod shot;
pub mod sources;
pub mod state;
pub mod support;
pub mod weekly;
