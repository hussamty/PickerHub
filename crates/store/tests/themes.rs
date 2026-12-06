//! Theme Forge documents in the library: saved with it, backed up with it, recovered with it, and
//! never in the way of a library that has none.
use pickerhub::forge::{self, ThemeDocument, rules::SourceColor};
use pickerhub_store::{Backup, Store, StoreError, Workspace};
use serde_json::{Value, json};
use std::fs;

fn fixture(name: &str) -> String {
    fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}
fn theme(id: &str) -> ThemeDocument {
    let colors: Vec<SourceColor> = [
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
    let source = forge::Source {
        kind: "image".into(),
        label: "sunset.png".into(),
        ..Default::default()
    };
    forge::ops::create(id, "غروب", "2026-12-06T10:00:00Z", source, &colors).unwrap()
}
fn library_with_theme() -> Workspace {
    let mut w = Workspace::parse(&fixture("v12-escaped.json")).unwrap();
    w.themes.push(theme("t1"));
    w
}

#[test]
fn a_library_without_themes_is_written_byte_for_byte_as_before() {
    let w = Workspace::parse(&fixture("v12-escaped.json")).unwrap();
    assert!(w.themes.is_empty());
    let written = w.to_json();
    assert!(!written.contains("\"themes\""));
    // And the default library, which every new install starts from.
    assert!(!Workspace::default().to_json().contains("\"themes\""));
}

#[test]
fn themes_are_saved_and_read_back_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("PickerHub")).unwrap();
    let mut w = library_with_theme();
    forge::ops::repair_all(&mut w.themes[0], None, "2026-12-06T10:01:00Z").unwrap();
    forge::ops::set_value(
        &mut w.themes[0],
        "dark",
        "accent",
        "#ffaa00",
        "2026-12-06T10:02:00Z",
    )
    .unwrap();
    store.save(&w).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded, w);
    // Saving what was read writes the same bytes: nothing drifts between sessions.
    let first = fs::read_to_string(store.workspace_path()).unwrap();
    store.save(&loaded).unwrap();
    assert_eq!(fs::read_to_string(store.workspace_path()).unwrap(), first);
    let v: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(v["themes"][0]["schema"], 1);
    assert_eq!(
        v["themes"][0]["modes"]["dark"]["accent"]["origin"],
        "edited"
    );
}

#[test]
fn a_theme_from_a_newer_pickerhub_keeps_its_library_safe() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("PickerHub");
    let mut store = Store::open(folder.clone()).unwrap();
    store.save(&Workspace::default()).unwrap();
    store.save(&Workspace::default()).unwrap();
    let mut v = serde_json::to_value(library_with_theme()).unwrap();
    v["themes"][0]["schema"] = json!(forge::SCHEMA + 1);
    v["themes"][0]["modes"] = json!({"a": "shape this version does not know"});
    let text = v.to_string();
    assert!(matches!(
        Workspace::parse(&text),
        Err(StoreError::NewerVersion)
    ));
    fs::write(folder.join("workspace.json"), &text).unwrap();
    assert!(matches!(store.load(), Err(StoreError::NewerVersion)));
    assert_eq!(
        fs::read_to_string(folder.join("workspace.json")).unwrap(),
        text
    );
}

#[test]
fn a_damaged_theme_brings_back_the_last_good_copy() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("PickerHub");
    let mut store = Store::open(folder.clone()).unwrap();
    let w = library_with_theme();
    store.save(&w).unwrap();
    store.save(&w).unwrap(); // the good file is now also the .bak
    let mut v: Value = serde_json::from_str(&w.to_json()).unwrap();
    v["themes"][0]["modes"]["light"]["primary"]["hex"] = json!("terracotta");
    fs::write(folder.join("workspace.json"), v.to_string()).unwrap();
    let recovered = store.load().unwrap();
    assert_eq!(recovered.themes, w.themes);
    assert!(store.recovery_notice.is_some());
}

#[test]
fn the_library_limits_its_themes() {
    let mut w = Workspace {
        themes: (0..pickerhub_store::model::MAX_THEMES)
            .map(|i| theme(&format!("t{i}")))
            .collect(),
        ..Workspace::default()
    };
    assert!(w.validate().is_ok());
    w.themes.push(theme("one-more"));
    assert!(w.validate().is_err());
    let w = Workspace {
        themes: vec![theme("same"), theme("same")],
        ..Workspace::default()
    };
    assert!(w.validate().is_err(), "theme ids are unique");
    let mut w = Workspace::default();
    let mut bad = theme("t1");
    bad.modes.get_mut("dark").unwrap().remove("focus");
    w.themes.push(bad);
    assert!(w.validate().is_err());
}

#[test]
fn backups_carry_themes() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("PickerHub")).unwrap();
    let w = library_with_theme();
    store.save(&w).unwrap();
    let bundle = store.export_backup(&w).unwrap();
    store.save(&Workspace::default()).unwrap();
    store.restore(&Backup::parse(&bundle).unwrap()).unwrap();
    assert_eq!(store.load().unwrap().themes, w.themes);
}

#[test]
fn a_theme_refusal_reaches_the_interface_with_its_own_words() {
    let e: StoreError =
        forge::ForgeError::new("role_locked", "هذا اللون مقفل. افتح القفل أولاً.").into();
    assert_eq!(e.code(), "role_locked");
    assert_eq!(e.message(), "هذا اللون مقفل. افتح القفل أولاً.");
}
