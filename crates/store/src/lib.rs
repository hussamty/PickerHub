//! PickerHub library storage, shared by the Tauri app and its tests.
//!
//! Workspace, backup and exchange formats retain compatibility with PickerHub 1.x libraries.
pub mod error;
pub mod export;
pub mod history;
pub mod model;
pub mod persist;
pub mod theme_export;
pub mod type_export;
pub mod writer;

pub use error::{ErrorBody, StoreError};
pub use history::EditHistory;
pub use model::{Discovery, Gradient, Palette, Stop, Swatch, Workspace};
pub use persist::{Backup, Store, atomic_write, data_folder};
pub use writer::Writer;
