//! A project is a name that palettes, themes, gradients and moodboards share. There is nothing else to keep: it
//! is there as long as something is in it. Palettes had this name since 1.x (`collection`); on themes and
//! gradients it is a field older versions keep without knowing it.
use crate::StoreError;
use crate::boards::{Board, MAX_BOARDS};
use crate::model::{
    Gradient, MAX_GRADIENTS, MAX_PALETTES, MAX_THEMES, Palette, Workspace, is_name, new_id,
};
use crate::roles;
use pickerhub::forge::{self, ThemeDocument};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

const FIELD: &str = "collection";
pub const KINDS: [&str; 4] = ["palette", "theme", "gradient", "board"];

pub(crate) fn of(extra: &Map<String, Value>) -> &str {
    extra.get(FIELD).and_then(Value::as_str).unwrap_or_default()
}
pub(crate) fn put(extra: &mut Map<String, Value>, name: &str) {
    if name.is_empty() {
        extra.remove(FIELD);
    } else if of(extra) != name {
        extra.insert(FIELD.into(), name.into());
    }
}

/// Everything that can be in a project, on its own: what is in one, or what comes in from a file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contents {
    pub palettes: Vec<Palette>,
    pub themes: Vec<ThemeDocument>,
    pub gradients: Vec<Gradient>,
    pub boards: Vec<Board>,
}
impl Contents {
    pub fn is_empty(&self) -> bool {
        self.palettes.is_empty()
            && self.themes.is_empty()
            && self.gradients.is_empty()
            && self.boards.is_empty()
    }
}
pub fn contents(w: &Workspace, name: &str) -> Contents {
    fn those<T: Clone>(list: &[T], within: impl Fn(&T) -> bool) -> Vec<T> {
        list.iter().filter(|x| within(x)).cloned().collect()
    }
    Contents {
        palettes: those(&w.palettes, |p| p.collection == name),
        themes: those(&w.themes, |t| of(&t.extra) == name),
        gradients: those(&w.gradients, |g| of(&g.extra) == name),
        boards: those(&w.boards, |b| b.collection == name),
    }
}
/// Whether a project of this name is there. Names that differ only in case are the same to a person.
pub fn exists(w: &Workspace, name: &str) -> bool {
    let name = name.to_lowercase();
    let same = |other: &str| !other.is_empty() && other.to_lowercase() == name;
    w.palettes.iter().any(|p| same(&p.collection))
        || w.themes.iter().any(|t| same(of(&t.extra)))
        || w.gradients.iter().any(|g| same(of(&g.extra)))
        || w.boards.iter().any(|b| same(&b.collection))
}
fn clean(name: &str) -> Result<String, StoreError> {
    let name = name.trim();
    if name.is_empty() || is_name(name) {
        Ok(name.into())
    } else {
        Err(StoreError::invalid("invalid_name", "أدخل اسماً."))
    }
}

/// Puts one thing in a project, or in none with an empty name. A palette and the theme of its roles go together.
pub fn set(w: &mut Workspace, kind: &str, id: &str, name: &str) -> Result<(), StoreError> {
    let name = clean(name)?;
    let done = match kind {
        "palette" => w
            .palettes
            .iter_mut()
            .find(|p| p.id == id)
            .map(|p| p.collection = name),
        "theme" => {
            let mut palettes = w
                .palettes
                .iter_mut()
                .filter(|p| roles::theme_id(p) == Some(id));
            match palettes.next() {
                Some(p) => {
                    p.collection.clone_from(&name);
                    palettes.for_each(|p| p.collection.clone_from(&name));
                    Some(())
                }
                None => w
                    .themes
                    .iter_mut()
                    .find(|t| t.id == id)
                    .map(|t| put(&mut t.extra, &name)),
            }
        }
        "gradient" => w
            .gradients
            .iter_mut()
            .find(|g| g.id == id)
            .map(|g| put(&mut g.extra, &name)),
        "board" => w
            .boards
            .iter_mut()
            .find(|b| b.id == id)
            .map(|b| b.collection = name),
        _ => None,
    };
    done.ok_or_else(StoreError::invalid_library)
}
/// Gives a project another name. Everything in it stays together.
pub fn rename(w: &mut Workspace, from: &str, to: &str) -> Result<(), StoreError> {
    let to = clean(to)?;
    if from.is_empty() || to.is_empty() {
        return Err(StoreError::invalid("invalid_name", "أدخل اسماً."));
    }
    if to.to_lowercase() != from.to_lowercase() && exists(w, &to) {
        return Err(StoreError::invalid(
            "project_exists",
            "يوجد مشروع بهذا الاسم. اختر اسماً آخر.",
        ));
    }
    relabel(w, from, &to);
    Ok(())
}
fn relabel(w: &mut Workspace, from: &str, to: &str) {
    for p in w.palettes.iter_mut().filter(|p| p.collection == from) {
        p.collection = to.into();
    }
    for t in w.themes.iter_mut().filter(|t| of(&t.extra) == from) {
        put(&mut t.extra, to);
    }
    for g in w.gradients.iter_mut().filter(|g| of(&g.extra) == from) {
        put(&mut g.extra, to);
    }
    for b in w.boards.iter_mut().filter(|b| b.collection == from) {
        b.collection = to.into();
    }
}
/// Takes a project apart and keeps what was in it or, `with_contents`, deletes that too.
pub fn remove(w: &mut Workspace, name: &str, with_contents: bool) -> Result<(), StoreError> {
    if name.is_empty() {
        return Err(StoreError::invalid_library());
    }
    if !with_contents {
        relabel(w, name, "");
        return Ok(());
    }
    w.palettes.retain(|p| p.collection != name);
    w.themes.retain(|t| of(&t.extra) != name);
    w.gradients.retain(|g| of(&g.extra) != name);
    w.boards.retain(|b| b.collection != name);
    if w.palettes.is_empty() {
        // A library always has a palette to add to.
        w.palettes.push(Palette::default());
    }
    Ok(())
}
/// The first name of this kind that no project has: "Shop", "Shop 2", "Shop 3".
fn free_name(w: &Workspace, name: &str) -> String {
    let numbered = |n: usize| {
        let end = format!(" {n}");
        forge::clip(name, 100 - end.len()).trim_end().to_string() + &end
    };
    std::iter::once(name.to_string())
        .chain((2..).map(numbered))
        .find(|n| !exists(w, n))
        .expect("the numbers don't end")
}
/// Adds a project that came from a file, under its name or the next free one, which it returns. Everything in
/// it is new here, so opening the same file twice never touches what the first time added.
pub fn add(w: &mut Workspace, name: &str, mut new: Contents) -> Result<String, StoreError> {
    let limits = [
        (
            w.palettes.len() + new.palettes.len(),
            MAX_PALETTES,
            "too_many_palettes",
            "وصلت إلى الحد الأقصى للوحات.",
        ),
        (
            w.themes.len() + new.themes.len(),
            MAX_THEMES,
            "too_many_themes",
            "وصلت إلى الحد الأقصى للمظاهر.",
        ),
        (
            w.gradients.len() + new.gradients.len(),
            MAX_GRADIENTS,
            "too_many_gradients",
            "وصلت إلى الحد الأقصى للتدرجات.",
        ),
        (
            w.boards.len() + new.boards.len(),
            MAX_BOARDS,
            "too_many_boards",
            "وصلت إلى الحد الأقصى للوحات الإلهام.",
        ),
    ];
    if let Some((_, _, code, message)) = limits.into_iter().find(|(n, max, ..)| n > max) {
        return Err(StoreError::invalid(code, message));
    }
    let name = clean(name)?;
    let name = free_name(w, if name.is_empty() { "PickerHub" } else { &name });
    let themes: HashMap<String, String> = new
        .themes
        .iter()
        .map(|t| (t.id.clone(), new_id()))
        .collect();
    for t in &mut new.themes {
        t.id.clone_from(&themes[&t.id]);
        put(&mut t.extra, &name);
    }
    for p in &mut new.palettes {
        p.id = new_id();
        p.collection.clone_from(&name);
        match roles::theme_id(p).and_then(|id| themes.get(id)) {
            Some(id) => roles::relink(p, id),
            None => roles::unlink(p),
        }
    }
    for g in &mut new.gradients {
        g.id = new_id();
        put(&mut g.extra, &name);
    }
    for b in &mut new.boards {
        b.id = new_id();
        b.collection.clone_from(&name);
    }
    w.palettes.append(&mut new.palettes);
    w.themes.splice(0..0, new.themes);
    w.gradients.append(&mut new.gradients);
    w.boards.append(&mut new.boards);
    Ok(name)
}
/// The names of every project, each once, in the order the library holds them.
pub fn names(w: &Workspace) -> Vec<String> {
    let mut seen = HashSet::new();
    let all = (w.palettes.iter().map(|p| p.collection.as_str()))
        .chain(w.boards.iter().map(|b| b.collection.as_str()))
        .chain(w.themes.iter().map(|t| of(&t.extra)))
        .chain(w.gradients.iter().map(|g| of(&g.extra)));
    all.filter(|n| !n.is_empty() && seen.insert(n.to_string()))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Swatch;
    use std::collections::BTreeMap;
    const NOW: &str = "2027-01-02T03:04:05Z";

    /// A palette with roles, a gradient and a moodboard, all in one project.
    fn library() -> Workspace {
        let mut w = Workspace::default();
        w.palettes[0].name = "Loose".into();
        let mut brand = Palette {
            name: "Brand".into(),
            colors: ["#1C63C7", "#E7B93F"].map(Swatch::from_hex).into(),
            ..Palette::default()
        };
        brand.roles = BTreeMap::from([("primary".into(), "#1C63C7".into())]);
        let id = brand.id.clone();
        w.palettes.push(brand);
        roles::link(&mut w, &id, "t1", NOW).unwrap();
        w.gradients.push(Gradient {
            id: "g1".into(),
            ..Gradient::default()
        });
        w.boards.push(
            serde_json::from_value(serde_json::json!({"id": "b1", "name": "Ideas", "items": []}))
                .unwrap(),
        );
        for (kind, id) in [
            ("palette", id.as_str()),
            ("gradient", "g1"),
            ("board", "b1"),
        ] {
            set(&mut w, kind, id, " Shop ").unwrap();
        }
        roles::mirror(&mut w);
        w.validate().unwrap();
        w
    }

    #[test]
    fn a_project_is_what_shares_its_name() {
        let mut w = library();
        let c = contents(&w, "Shop");
        assert_eq!(
            (c.palettes.len(), c.gradients.len(), c.boards.len()),
            (1, 1, 1)
        );
        assert_eq!(
            c.themes[0].id, "t1",
            "a palette brings the theme of its roles"
        );
        assert_eq!(names(&w), ["Shop"]);
        // The theme goes where its palette goes, from either end.
        set(&mut w, "theme", "t1", "Other").unwrap();
        roles::mirror(&mut w);
        assert_eq!(w.palettes[1].collection, "Other");
        assert_eq!(contents(&w, "Other").themes.len(), 1);
        assert!(set(&mut w, "theme", "t9", "Shop").is_err());
        assert!(set(&mut w, "planet", "t1", "Shop").is_err());
        assert!(set(&mut w, "board", "b1", &"x".repeat(101)).is_err());
        w.validate().unwrap();
        // An older version reads the palette's project where it always was, and keeps the others.
        let text = w.to_json();
        assert_eq!(Workspace::parse(&text).unwrap(), w);
    }
    #[test]
    fn renaming_and_taking_apart() {
        let mut w = library();
        let loose = w.palettes[0].id.clone();
        set(&mut w, "palette", &loose, "Blog").unwrap();
        assert_eq!(
            rename(&mut w, "Shop", "blog").unwrap_err().code(),
            "project_exists"
        );
        assert!(rename(&mut w, "Shop", " ").is_err());
        rename(&mut w, "Shop", "SHOP").unwrap();
        assert_eq!(names(&w), ["Blog", "SHOP"]);
        let mut apart = w.clone();
        remove(&mut apart, "SHOP", false).unwrap();
        assert_eq!(names(&apart), ["Blog"]);
        assert_eq!((apart.palettes.len(), apart.themes.len()), (2, 1));
        remove(&mut w, "SHOP", true).unwrap();
        assert!(w.themes.is_empty() && w.gradients.is_empty() && w.boards.is_empty());
        remove(&mut w, "Blog", true).unwrap();
        assert_eq!(w.palettes.len(), 1, "there is always a palette");
        w.validate().unwrap();
    }
    #[test]
    fn a_project_from_a_file_is_new_here() {
        let mut w = library();
        let from = contents(&w, "Shop");
        assert_eq!(add(&mut w, "Shop", from.clone()).unwrap(), "Shop 2");
        assert_eq!(add(&mut w, "shop", from.clone()).unwrap(), "shop 3");
        roles::mirror(&mut w);
        w.validate().unwrap();
        let second = contents(&w, "Shop 2");
        assert_ne!(second.themes[0].id, "t1");
        assert_eq!(
            roles::theme_id(&second.palettes[0]),
            Some(second.themes[0].id.as_str())
        );
        // Changing the copy leaves the first alone.
        forge::ops::set_value(&mut w.themes[0], "light", "primary", "#A8321F", NOW).unwrap();
        roles::mirror(&mut w);
        assert_eq!(contents(&w, "Shop").palettes[0].roles["primary"], "#1C63C7");
        // A theme that isn't in the file isn't looked for in the library.
        let alone = Contents {
            themes: vec![],
            ..from
        };
        add(&mut w, "Alone", alone).unwrap();
        assert_eq!(roles::theme_id(&contents(&w, "Alone").palettes[0]), None);
        let many = Contents {
            palettes: vec![Palette::default(); MAX_PALETTES],
            ..Contents::default()
        };
        assert_eq!(
            add(&mut w, "x", many).unwrap_err().code(),
            "too_many_palettes"
        );
    }
}
