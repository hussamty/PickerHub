//! The app's live state: the open library, its undo history and pending save recovery.
use pickerhub::color::Color;
use pickerhub_store::{Backup, EditHistory, ErrorBody, Store, StoreError, Workspace, roles};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// An error as the interface receives it. `message` is Arabic source text, which the interface
/// translates through the English catalog; `detail` is diagnostic text from the system, if any.
#[derive(Serialize, Debug, Clone)]
pub struct AppError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}
impl AppError {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            detail: None,
        }
    }
    pub fn with_detail(mut self, e: impl std::fmt::Display) -> Self {
        self.detail = Some(e.to_string());
        self
    }
}
impl From<&StoreError> for AppError {
    fn from(e: &StoreError) -> Self {
        let b = ErrorBody::from(e);
        match e {
            StoreError::Io(err) => Self::new("io", "تعذّر حفظ المكتبة").with_detail(err),
            _ => Self {
                code: b.code,
                message: b.message,
                detail: None,
            },
        }
    }
}
impl From<StoreError> for AppError {
    fn from(e: StoreError) -> Self {
        (&e).into()
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub workspace: Workspace,
    pub revision: u64,
    pub can_undo: bool,
    pub can_redo: bool,
    /// What undo and redo would take back or do again: an operation's name (edit.rs, `Op::name`).
    pub undo_name: Option<&'static str>,
    pub redo_name: Option<&'static str>,
}

#[derive(Clone, Copy)]
enum Change {
    /// An edit to the library's content, with its name for undo.
    Content(&'static str),
    Preference,
    Travel(bool),
}
struct Unwritten {
    workspace: Workspace,
    action: Change,
}

pub struct AppState {
    revision: AtomicU64,
    unwritten: Mutex<Option<Unwritten>>,
    store: Arc<Mutex<Store>>,
    workspace: Mutex<Workspace>,
    // Held only under the workspace lock. Reuse the last durable bytes for undo and rollback.
    encoded: Mutex<String>,
    history: Mutex<EditHistory>,
    cache: Mutex<HashMap<(u8, u8, u8), Value>>,
    folder: PathBuf,
    pub recovery_notice: Option<String>,
    pub preview: bool,
}

impl AppState {
    pub fn open(folder: PathBuf, preview: bool) -> Result<Self, StoreError> {
        let mut store = Store::open(folder.clone())?;
        let workspace = store.load()?;
        let recovery_notice = store.recovery_notice.map(str::to_string);
        let store = Arc::new(Mutex::new(store));
        Ok(Self {
            store,
            revision: AtomicU64::new(0),
            unwritten: Mutex::new(None),
            encoded: Mutex::new(serde_json::to_string(&workspace).expect("valid workspace")),
            workspace: Mutex::new(workspace),
            history: Mutex::default(),
            cache: Mutex::default(),
            folder,
            recovery_notice,
            preview,
        })
    }
    /// Calls `with` for the library and for every one undo or redo could go back to, as JSON text.
    pub fn every_library(&self, mut with: impl FnMut(&str)) {
        with(&self.workspace().to_json());
        self.history.lock().unwrap().libraries().for_each(with);
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
    pub fn workspace(&self) -> MutexGuard<'_, Workspace> {
        self.workspace.lock().unwrap()
    }
    pub fn snapshot(&self) -> Snapshot {
        let w = self.workspace();
        self.snapshot_of(&w)
    }
    fn snapshot_of(&self, w: &Workspace) -> Snapshot {
        let h = self.history.lock().unwrap();

        Snapshot {
            workspace: w.clone(),
            revision: self.revision.load(Ordering::Relaxed),
            can_undo: h.can_undo(),
            can_redo: h.can_redo(),
            undo_name: h.name(false),
            redo_name: h.name(true),
        }
    }

    pub fn ensure_saved(&self) -> Result<(), AppError> {
        let _workspace = self.workspace();
        self.check_pending()
    }
    fn check_pending(&self) -> Result<(), AppError> {
        if self.unwritten.lock().unwrap().is_some() {
            return Err(AppError::new("io", "تعذّر حفظ المكتبة"));
        }
        Ok(())
    }
    fn publish(&self, w: &mut Workspace, next: Workspace, action: Change) -> Result<(), AppError> {
        let json = serde_json::to_string(&next).expect("workspace serializes");
        if let Err(e) = self.store.lock().unwrap().write_validated(&json) {
            *self.unwritten.lock().unwrap() = Some(Unwritten {
                workspace: next,
                action,
            });
            return Err(e.into());
        }
        let mut encoded = self.encoded.lock().unwrap();
        let previous = std::mem::replace(&mut *encoded, json);
        match action {
            Change::Content(name) => self
                .history
                .lock()
                .unwrap()
                .commit(name, previous, &encoded),
            Change::Travel(forward) => {
                self.history.lock().unwrap().travel(previous, forward);
            }
            Change::Preference => {}
        }
        *w = next;
        self.revision.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
    pub fn recover(&self, discard: bool) -> Result<Snapshot, AppError> {
        let mut w = self.workspace();
        let pending = self.unwritten.lock().unwrap().take();
        if !discard && let Some(p) = pending {
            self.publish(&mut w, p.workspace, p.action)?;
        }
        Ok(self.snapshot_of(&w))
    }
    /// `name` is the edit's name for undo; `None` for a change that undo leaves alone.
    pub fn edit(
        &self,
        name: Option<&'static str>,
        change: impl FnOnce(&mut Workspace) -> Result<(), StoreError>,
    ) -> Result<Snapshot, AppError> {
        self.change(name, change, |w, _| self.snapshot_of(w))
    }
    pub fn change<R>(
        &self,
        name: Option<&'static str>,
        change: impl FnOnce(&mut Workspace) -> Result<(), StoreError>,
        reply: impl FnOnce(&Workspace, u64) -> R,
    ) -> Result<R, AppError> {
        let mut w = self.workspace();
        self.check_pending()?;
        let before = self.revision.load(Ordering::Relaxed);
        let mut next = w.clone();
        change(&mut next)?;
        next.validate()?;
        if next != *w {
            self.publish(
                &mut w,
                next,
                name.map_or(Change::Preference, Change::Content),
            )?;
        }
        Ok(reply(&w, before))
    }
    /// These operations validate their complete input before mutating an already validated
    /// workspace. Keep its compact undo entry, and rebuild the old state only on write failure.
    pub fn edit_small(&self, op: crate::edit::Op, base: u64) -> Result<Value, AppError> {
        use crate::edit::{Op, apply};
        let mut w = self.workspace();
        self.check_pending()?;
        let before_revision = self.revision.load(Ordering::Relaxed);
        let mut encoded = self.encoded.lock().unwrap();
        let name = op.name();
        let fields = match &op {
            Op::Favorite { palette, id, value } => {
                Some(serde_json::json!({"favorite":{"palette":palette,"id":id,"value":value}}))
            }
            Op::SetColor { .. } | Op::Remember { .. } | Op::Forget { .. } | Op::ClearHistory => {
                None
            }
            _ => return Err(StoreError::invalid_library().into()),
        };
        apply(&mut w, op)?;
        let after = serde_json::to_string(&*w).unwrap();
        if after != *encoded {
            if let Err(e) = self.store.lock().unwrap().write_validated(&after) {
                let prior = serde_json::from_str(&encoded)
                    .expect("the current workspace serialized successfully");
                let pending = std::mem::replace(&mut *w, prior);
                *self.unwritten.lock().unwrap() = Some(Unwritten {
                    workspace: pending,
                    action: Change::Content(name),
                });
                return Err(e.into());
            }
            let previous = std::mem::replace(&mut *encoded, after);
            self.history
                .lock()
                .unwrap()
                .commit(name, previous, &encoded);
            self.revision.fetch_add(1, Ordering::Relaxed);
        }
        let changes =
            fields.unwrap_or_else(|| serde_json::json!({"color":w.color,"history":w.history}));
        Ok(self.edit_reply(&w, base, before_revision, Some(changes)))
    }
    /// A Theme Forge operation replies with just the theme it changed, or that the theme is gone, and
    /// the roles of the palettes whose theme it is, so a repair never ships every palette back; a stale
    /// client gets the full snapshot.
    pub fn edit_theme(&self, op: crate::edit::Op, base: u64) -> Result<Value, AppError> {
        let id = op
            .theme()
            .map(str::to_owned)
            .ok_or_else(StoreError::invalid_library)?;
        let name = op.recorded().then(|| op.name());
        let owners = std::cell::RefCell::new(Vec::new());
        self.change(
            name,
            |w| {
                *owners.borrow_mut() = roles::palettes_of(w, &id);
                crate::edit::apply(w, op)
            },
            |w, before| {
                let mut changes = match w.themes.iter().find(|t| t.id == id) {
                    Some(theme) => serde_json::json!({ "theme": theme }),
                    None => serde_json::json!({ "themeDeleted": id }),
                };
                let owners = owners.borrow();
                let of = w.palettes.iter().filter(|p| owners.contains(&p.id));
                let cards: Vec<Value> = of.map(roles::card).collect();
                if !cards.is_empty() {
                    changes["palettes"] = cards.into();
                }
                self.edit_reply(w, base, before, Some(changes))
            },
        )
    }
    /// Settings change one field each (and the history, when the limit trims it). A client at
    /// `base` gets back only those fields, so a theme switch never ships every palette back; a
    /// stale client gets the full snapshot as for any other edit.
    pub fn edit_settings(&self, ops: Vec<crate::edit::Op>, base: u64) -> Result<Value, AppError> {
        use crate::edit::{Op, apply};
        let keys: Vec<String> = ops
            .iter()
            .filter_map(|op| match op {
                Op::Setting { key, .. } => Some(key.clone()),
                _ => None,
            })
            .collect();
        if keys.len() != ops.len() {
            return Err(StoreError::invalid_library().into());
        }
        self.change(
            None,
            |w| ops.into_iter().try_for_each(|op| apply(w, op)),
            |w, before| {
                let fields = serde_json::to_value(w).unwrap_or_default();
                let settings: serde_json::Map<String, Value> = keys
                    .into_iter()
                    .map(|key| {
                        let value = fields.get(&key).cloned().unwrap_or(Value::Null);
                        (key, value)
                    })
                    .collect();
                let changes = serde_json::json!({ "settings": settings, "history": w.history });
                self.edit_reply(w, base, before, Some(changes))
            },
        )
    }
    pub fn edit_reply(
        &self,
        w: &Workspace,
        base: u64,
        before: u64,
        changes: Option<Value>,
    ) -> Value {
        let revision = self.revision.load(Ordering::Relaxed);
        if base == before
            && let Some(changes) = changes
        {
            let h = self.history.lock().unwrap();

            return serde_json::json!({"revision":revision,"base":base,"changes":changes,"canUndo":h.can_undo(),"canRedo":h.can_redo(),"undoName":h.name(false),"redoName":h.name(true)});
        }
        serde_json::to_value(self.snapshot_of(w)).unwrap()
    }
    pub fn travel(&self, forward: bool) -> Result<Snapshot, AppError> {
        {
            let mut w = self.workspace();
            self.check_pending()?;
            let next = self
                .history
                .lock()
                .unwrap()
                .peek(forward)
                .map(str::to_owned);
            if let Some(next) = next {
                let mut restored = Workspace::parse(&next)?;
                // Undo edits to content while keeping the current preferences and daily archive.
                restored.extra.clone_from(&w.extra);
                restored.discoveries.clone_from(&w.discoveries);
                restored.limit.clone_from(&w.limit);
                restored
                    .use_wayland_screen_sharing
                    .clone_from(&w.use_wayland_screen_sharing);
                restored.reduce_motion.clone_from(&w.reduce_motion);
                restored
                    .diagnostics_enabled
                    .clone_from(&w.diagnostics_enabled);
                restored.language.clone_from(&w.language);
                restored
                    .reduce_transparency
                    .clone_from(&w.reduce_transparency);
                restored.library_view.clone_from(&w.library_view);
                restored
                    .follow_system_theme
                    .clone_from(&w.follow_system_theme);
                restored.auto_copy.clone_from(&w.auto_copy);
                restored.copy_format.clone_from(&w.copy_format);
                restored.hex_uppercase.clone_from(&w.hex_uppercase);
                restored.hex_prefix.clone_from(&w.hex_prefix);
                restored.global_shortcut.clone_from(&w.global_shortcut);
                restored.quick_pick.clone_from(&w.quick_pick);
                restored.shortcut.clone_from(&w.shortcut);
                restored.theme.clone_from(&w.theme);
                // So does the note of a theme's last export, which is no edit to the theme.
                for theme in &mut restored.themes {
                    if let Some(current) = w.themes.iter().find(|t| t.id == theme.id) {
                        theme.export.clone_from(&current.export);
                    }
                }
                restored.history.truncate(restored.limit as usize);
                self.publish(&mut w, restored, Change::Travel(forward))?;
            }
        }
        Ok(self.snapshot())
    }

    pub fn export_backup(&self) -> Result<String, AppError> {
        let w = self.workspace();
        let unwritten = self.unwritten.lock().unwrap();
        let export = unwritten.as_ref().map(|p| &p.workspace).unwrap_or(&w);
        Ok(self.store.lock().unwrap().export_backup(export)?)
    }

    pub fn restore(&self, backup: &Backup) -> Result<Snapshot, AppError> {
        let mut w = self.workspace();
        self.check_pending()?;
        self.store.lock().unwrap().restore(backup)?;
        self.revision.fetch_add(1, Ordering::Relaxed);
        *w = backup.workspace.clone();
        *self.encoded.lock().unwrap() = serde_json::to_string(&*w).expect("validated backup");
        self.history.lock().unwrap().clear();
        drop(w);
        Ok(self.snapshot())
    }

    /// Color descriptions are pure; a bounded cache keeps grids and drags cheap.
    pub fn describe_cached(&self, c: Color, make: impl FnOnce() -> Value) -> Value {
        let key = (c.0, c.1, c.2);
        let mut cache = self.cache.lock().unwrap();
        if let Some(v) = cache.get(&key) {
            return v.clone();
        }
        let v = make();
        if cache.len() >= 512 {
            cache.clear();
        }
        cache.insert(key, v.clone());
        v
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;

    #[test]
    fn rejected_save_can_be_exported_retried_or_discarded() {
        let dir = std::env::temp_dir().join(pickerhub_store::model::new_id());
        let state = AppState::open(dir.clone(), false).unwrap();
        let initial = state.snapshot();
        let path = dir.join("workspace.json");
        std::fs::create_dir(&path).unwrap();
        let change = |hex: &'static str| {
            move |w: &mut Workspace| {
                w.color = hex.into();
                Ok(())
            }
        };
        assert!(state.edit(Some("setColor"), change("#123456")).is_err());
        assert!(state.ensure_saved().is_err());
        assert_eq!(state.snapshot().workspace.color, initial.workspace.color);
        assert_eq!(
            Backup::parse(&state.export_backup().unwrap())
                .unwrap()
                .workspace
                .color,
            "#123456"
        );
        assert!(state.recover(false).is_err());
        state.recover(true).unwrap();
        state.ensure_saved().unwrap();
        assert!(!state.snapshot().can_undo);
        assert!(state.edit(Some("setColor"), change("#654321")).is_err());
        std::fs::remove_dir(&path).unwrap();
        let saved = state.recover(false).unwrap();
        assert_eq!(saved.revision, 1);
        assert_eq!(
            Workspace::parse(&std::fs::read_to_string(path).unwrap())
                .unwrap()
                .color,
            "#654321"
        );
        assert_eq!(
            state.travel(false).unwrap().workspace.color,
            initial.workspace.color
        );
        drop(state);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn settings_reply_with_only_the_changed_fields() {
        use crate::edit::Op;
        let dir = std::env::temp_dir().join(pickerhub_store::model::new_id());
        let state = AppState::open(dir.clone(), false).unwrap();
        let base = state.snapshot().revision;
        let setting = |key: &str, value: Value| Op::Setting {
            key: key.into(),
            value,
        };
        let reply = state
            .edit_settings(
                vec![
                    setting("theme", "light".into()),
                    setting("fullGlass", true.into()),
                ],
                base,
            )
            .unwrap();
        assert_eq!(reply["base"], base);
        assert_eq!(reply["changes"]["settings"]["theme"], "light");
        assert_eq!(reply["changes"]["settings"]["fullGlass"], true);
        assert!(reply.get("workspace").is_none());
        assert!(!reply["canUndo"].as_bool().unwrap());
        // A client that missed an edit gets the whole library instead.
        let stale = state
            .edit_settings(vec![setting("theme", "dark".into())], base)
            .unwrap();
        assert_eq!(stale["workspace"]["theme"], "dark");
        // Anything but settings, or an unknown setting, is refused without a change.
        assert!(state.edit_settings(vec![Op::ClearHistory], base).is_err());
        assert!(
            state
                .edit_settings(vec![setting("version", 9.into())], base)
                .is_err()
        );
        assert_eq!(state.snapshot().workspace.theme, "dark");
        drop(state);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_theme_is_made_repaired_edited_undone_and_reopened() {
        use crate::edit::Op;
        use pickerhub::forge::{Source, rules::SourceColor};
        let dir = std::env::temp_dir().join(pickerhub_store::model::new_id());
        let state = AppState::open(dir.clone(), false).unwrap();
        let colors = [
            ("#F3EBDD", 46.),
            ("#2B211C", 18.),
            ("#C8553D", 14.),
            ("#E8B04B", 9.),
        ]
        .iter()
        .map(|(hex, percent)| SourceColor {
            hex: hex.to_string(),
            percent: *percent,
        })
        .collect();
        let source = Source {
            kind: "image".into(),
            label: "sunset".into(),
            ..Default::default()
        };
        let base = state.snapshot().revision;
        let reply = state
            .edit_theme(
                Op::CreateTheme {
                    id: "t1".into(),
                    name: "غروب".into(),
                    source,
                    colors,
                },
                base,
            )
            .unwrap();
        // Only the theme comes back, not the library.
        assert_eq!(reply["changes"]["theme"]["id"], "t1");
        assert!(reply.get("workspace").is_none());
        assert!(reply["canUndo"].as_bool().unwrap());
        let made = state.snapshot().workspace.themes[0].clone();

        // A repair the designer saw is applied; the same one again is stale and changes nothing.
        let hex = made
            .findings
            .iter()
            .find(|f| f.mode == "light" && f.pair == "primary/background")
            .unwrap()
            .suggestions[0]
            .after
            .clone();
        let repair = || Op::RepairTheme {
            id: "t1".into(),
            mode: "light".into(),
            pair: "primary/background".into(),
            hex: hex.clone(),
        };
        let base = reply["revision"].as_u64().unwrap();
        let reply = state.edit_theme(repair(), base).unwrap();
        assert_eq!(
            reply["changes"]["theme"]["modes"]["light"]["primary"]["hex"],
            hex
        );
        let base = reply["revision"].as_u64().unwrap();
        assert_eq!(
            state.edit_theme(repair(), base).unwrap_err().code,
            "repair_stale"
        );
        assert_eq!(state.snapshot().revision, base);

        // An edit, then undo: the theme is back as it was before the edit.
        let reply = state
            .edit_theme(
                Op::SetThemeRole {
                    id: "t1".into(),
                    mode: "dark".into(),
                    role: "accent".into(),
                    hex: "#ffaa00".into(),
                },
                base,
            )
            .unwrap();
        assert_eq!(
            reply["changes"]["theme"]["modes"]["dark"]["accent"]["origin"],
            "edited"
        );
        // Noting an export is no edit: it adds no undo step and survives the undo.
        let base = reply["revision"].as_u64().unwrap();
        state
            .edit_theme(
                Op::NoteThemeExport {
                    id: "t1".into(),
                    format: "css".into(),
                    file: "sunset.css".into(),
                },
                base,
            )
            .unwrap();
        let undone = state.travel(false).unwrap().workspace;
        assert_eq!(
            undone.themes[0].token("dark", "accent"),
            made.token("dark", "accent")
        );
        assert_eq!(undone.themes[0].export.file, "sunset.css");
        assert_eq!(undone.themes[0].token("light", "primary").unwrap().hex, hex);

        // A client that missed an edit gets the whole library.
        let stale = state
            .edit_theme(
                Op::RenameTheme {
                    id: "t1".into(),
                    name: "Sunset".into(),
                },
                0,
            )
            .unwrap();
        assert_eq!(stale["workspace"]["themes"][0]["name"], "Sunset");

        // A failed save keeps the last saved theme, and can be discarded.
        let path = dir.join("workspace.json");
        let saved = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let base = state.snapshot().revision;
        assert!(
            state
                .edit_theme(Op::DeleteTheme { id: "t1".into() }, base)
                .is_err()
        );
        assert_eq!(state.snapshot().workspace.themes.len(), 1);
        state.recover(true).unwrap();
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, &saved).unwrap();
        drop(state);

        // Reopened, the theme is exactly as saved.
        let state = AppState::open(dir.clone(), false).unwrap();
        let reopened = state.snapshot().workspace;
        assert_eq!(reopened.themes, Workspace::parse(&saved).unwrap().themes);
        assert_eq!(reopened.themes[0].name, "Sunset");
        let base = state.snapshot().revision;
        let reply = state
            .edit_theme(Op::DeleteTheme { id: "t1".into() }, base)
            .unwrap();
        assert_eq!(reply["changes"]["themeDeleted"], "t1");
        assert!(state.snapshot().workspace.themes.is_empty());
        drop(state);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn concurrent_reads_edits_and_history_preserve_preferences() {
        let dir = std::env::temp_dir().join(pickerhub_store::model::new_id());
        let state = AppState::open(dir.clone(), false).unwrap();
        std::thread::scope(|group| {
            for worker in 0..3 {
                let state = &state;
                group.spawn(move || {
                    for step in 0..8 {
                        state
                            .edit(Some("setColor"), |w| {
                                w.color = format!("#1234{worker}{step}");
                                Ok(())
                            })
                            .unwrap();
                        state.snapshot().workspace.validate().unwrap();
                    }
                });
            }
        });
        state
            .edit(None, |w| {
                w.language = "en".into();
                Ok(())
            })
            .unwrap();
        for _ in 0..12 {
            assert_eq!(state.travel(false).unwrap().workspace.language, "en");
        }
        drop(state);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
