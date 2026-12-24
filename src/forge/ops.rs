//! Changes to a theme, as the designer makes them. Each one checks what it is given, changes the
//! document, records the change with every color that moved along with it (so it can be explained
//! and reverted on its own) and works the findings out again. The library records each operation
//! for undo as well (crates/shell/src/edit.rs).
use super::rules::{self, SourceColor};
use super::{
    Change, Follow, ForgeError, MAX_CHANGES, MAX_NAME, MODES, ROLES, SCHEMA, Source, ThemeDocument,
    Token, clip, contrast, is_hex, pair_spec, parse_hex,
};
use std::collections::BTreeMap;

type Modes = BTreeMap<String, BTreeMap<String, Token>>;

fn bad() -> ForgeError {
    ForgeError::invalid()
}
fn locked() -> ForgeError {
    ForgeError::new("role_locked", "هذا اللون مقفل. افتح القفل أولاً.")
}
fn changed_since() -> ForgeError {
    ForgeError::new(
        "changed_since",
        "تغيّر هذا اللون بعد ذلك. تراجع عن التغيير الأحدث أولاً.",
    )
}
fn stale() -> ForgeError {
    ForgeError::new(
        "repair_stale",
        "تغيّرت السمة منذ اقتراح هذا الإصلاح. راجع الاقتراحات الجديدة.",
    )
}
fn upper(hex: &str) -> Result<String, ForgeError> {
    let hex = hex.trim().to_ascii_uppercase();
    if is_hex(&hex) {
        Ok(hex)
    } else {
        Err(ForgeError::new("invalid_hex", "أدخل ست خانات HEX."))
    }
}
fn clean_name(name: &str) -> Result<String, ForgeError> {
    let name = name.trim();
    if name.is_empty() || name.encode_utf16().count() > MAX_NAME {
        return Err(ForgeError::new("invalid_name", "أدخل اسماً."));
    }
    Ok(name.to_string())
}

/// A new theme from an image's colors (largest share first, as extraction lists them).
pub fn create(
    id: &str,
    name: &str,
    now: &str,
    mut source: Source,
    colors: &[SourceColor],
) -> Result<ThemeDocument, ForgeError> {
    let primitives = rules::primitives(colors);
    if primitives.is_empty() {
        return Err(ForgeError::new(
            "no_colors",
            "اختر لوناً واحداً على الأقل لتوليد السمة.",
        ));
    }
    if !matches!(source.kind.as_str(), "image" | "palette") {
        source.kind = "image".into();
    }
    source.label = clip(source.label.trim(), MAX_NAME);
    source.fingerprint.retain(|c| c.is_ascii_hexdigit());
    source.fingerprint.truncate(32);
    source.natural = rules::natural(&primitives).into();
    let mut doc = ThemeDocument {
        schema: SCHEMA,
        id: id.into(),
        name: clean_name(name)?,
        created_at: now.into(),
        updated_at: now.into(),
        source,
        modes: rules::generate(&primitives, &Default::default()),
        primitives,
        ..ThemeDocument::default()
    };
    contrast::refresh(&mut doc);
    if !super::validate(&doc) {
        return Err(bad());
    }
    Ok(doc)
}

fn token_mut<'a>(
    doc: &'a mut ThemeDocument,
    mode: &str,
    role: &str,
) -> Result<&'a mut Token, ForgeError> {
    doc.modes
        .get_mut(mode)
        .and_then(|m| m.get_mut(role))
        .ok_or_else(bad)
}
/// "source" when a token's rule value is its primitive exactly, else "derived".
fn generated_origin(doc: &ThemeDocument, t: &Token) -> String {
    match doc.primitive(&t.source) {
        Some(p) if p.hex == t.generated => "source".into(),
        _ => "derived".into(),
    }
}
fn delta(a: &str, b: &str) -> f64 {
    match (parse_hex(a), parse_hex(b)) {
        (Some(a), Some(b)) => a.delta_e(b),
        _ => 0.,
    }
}
fn check(mode: &str, role: &str) -> Result<(), ForgeError> {
    if MODES.contains(&mode) && ROLES.contains(&role) {
        Ok(())
    } else {
        Err(bad())
    }
}

/// Every color that differs between `before` and the document now, except the change's own.
fn moved(before: &Modes, doc: &ThemeDocument, own: Option<(&str, &str)>) -> Vec<Follow> {
    let mut out = Vec::new();
    for mode in MODES {
        for role in ROLES {
            if own == Some((mode, role)) {
                continue;
            }
            let was = before.get(mode).and_then(|m| m.get(role));
            if let (Some(was), Some(is)) = (was, doc.token(mode, role))
                && was.hex != is.hex
            {
                out.push(Follow {
                    mode: mode.into(),
                    role: role.into(),
                    before: was.hex.clone(),
                    after: is.hex.clone(),
                    origin: was.origin.clone(),
                });
            }
        }
    }
    out
}

/// Adds a change to the log (the oldest dropped past [`MAX_CHANGES`]), with the colors that moved
/// along with it since `before`, and works the findings out again.
fn log(doc: &mut ThemeDocument, now: &str, before: &Modes, mut change: Change) {
    let own = (!change.mode.is_empty()).then_some((change.mode.as_str(), change.role.as_str()));
    change.follows = moved(before, doc, own);
    let next = doc
        .changes
        .iter()
        .filter_map(|c| c.id.strip_prefix('c')?.parse::<u64>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    change.id = format!("c{next}");
    change.at = now.into();
    // Four places keep the stored numbers short enough to read back exactly. Ratios are cut, not
    // rounded, so a pair short of its target is never written as reaching it.
    change.delta = (delta(&change.before, &change.after) * 1e4).round() / 1e4;
    change.ratio_before = (change.ratio_before * 1e4).floor() / 1e4;
    change.ratio_after = (change.ratio_after * 1e4).floor() / 1e4;
    doc.changes.push(change);
    if doc.changes.len() > MAX_CHANGES {
        let extra = doc.changes.len() - MAX_CHANGES;
        doc.changes.drain(..extra);
    }
    finish(doc, now);
}
fn finish(doc: &mut ThemeDocument, now: &str) {
    doc.updated_at = now.into();
    contrast::refresh(doc);
}

/// After the color under an ink changed: the ink's rule value is worked out for it, and an ink
/// that still shows its rule value takes the new one. A locked ink, or one set by hand, keeps its
/// color; its rule value still follows, so "Rule color" offers the ink that reads on the color
/// under it now, including once the ink is unlocked.
fn follow_inks(doc: &mut ThemeDocument, mode: &str, base: &str) {
    let dark = rules::dark_ink(&doc.primitives, &doc.assignments);
    for (on, of) in rules::INKS {
        if of != base {
            continue;
        }
        let Some(under) = doc.token(mode, of).map(|t| t.hex.clone()) else {
            continue;
        };
        let fresh = rules::ink(&under, dark).hex;
        if let Ok(t) = token_mut(doc, mode, on) {
            if rules::following(t) {
                t.hex = fresh.clone();
                t.origin = "derived".into();
            }
            t.generated = fresh;
        }
    }
}
fn follow_all_inks(doc: &mut ThemeDocument) {
    for mode in MODES {
        for (_, of) in rules::INKS {
            follow_inks(doc, mode, of);
        }
    }
}

/// Works every color out again from the rules after an assignment. A color whose rule value
/// changed takes the new one, unless it is locked, or the designer set it by hand and it is not
/// `own` (the role that was just pointed elsewhere). Inks are then picked again for the colors
/// under them.
fn regenerate(doc: &mut ThemeDocument, own: &str) {
    let fresh = rules::generate(&doc.primitives, &doc.assignments);
    for mode in MODES {
        for role in ROLES {
            if rules::ink_base(role).is_some() {
                continue;
            }
            let Some(new) = fresh.get(mode).and_then(|m| m.get(role)) else {
                continue;
            };
            let Ok(t) = token_mut(doc, mode, role) else {
                continue;
            };
            let same = t.generated == new.generated && t.source == new.source && t.rule == new.rule;
            if t.locked || same {
                continue;
            }
            if t.origin == "edited" && role != own {
                // The designer's color stays; a reset now gives the new rule value.
                t.generated = new.generated.clone();
                t.source = new.source.clone();
                t.rule = new.rule.clone();
                continue;
            }
            let extra = std::mem::take(&mut t.extra);
            *t = Token {
                extra,
                ..new.clone()
            };
        }
    }
    follow_all_inks(doc);
}

pub fn rename(doc: &mut ThemeDocument, name: &str, now: &str) -> Result<(), ForgeError> {
    doc.name = clean_name(name)?;
    doc.updated_at = now.into();
    Ok(())
}

/// The designer sets a role's color in one mode. Inks on it follow.
pub fn set_value(
    doc: &mut ThemeDocument,
    mode: &str,
    role: &str,
    hex: &str,
    now: &str,
) -> Result<(), ForgeError> {
    check(mode, role)?;
    let hex = upper(hex)?;
    let before = doc.modes.clone();
    let t = token_mut(doc, mode, role)?;
    if t.locked {
        return Err(locked());
    }
    if t.hex == hex {
        return Ok(());
    }
    let old = std::mem::replace(&mut t.hex, hex.clone());
    let old_origin = t.origin.clone();
    let snapshot = t.clone();
    let origin = if hex == snapshot.generated {
        generated_origin(doc, &snapshot)
    } else {
        "edited".into()
    };
    token_mut(doc, mode, role)?.origin = origin;
    follow_inks(doc, mode, role);
    log(
        doc,
        now,
        &before,
        Change {
            kind: "edit".into(),
            mode: mode.into(),
            role: role.into(),
            before: old,
            after: hex,
            origin: old_origin,
            ..Change::default()
        },
    );
    Ok(())
}

/// The designer points a role at another source color, or back at the rule's own choice with an
/// empty `primitive`. Every color the rules derive from that choice is worked out again in every
/// mode, except colors that are locked or that the designer set by hand.
pub fn assign(
    doc: &mut ThemeDocument,
    role: &str,
    primitive: &str,
    now: &str,
) -> Result<(), ForgeError> {
    if !rules::assignable(role) || (!primitive.is_empty() && doc.primitive(primitive).is_none()) {
        return Err(bad());
    }
    if MODES
        .iter()
        .any(|m| doc.token(m, role).is_some_and(|t| t.locked))
    {
        return Err(locked());
    }
    let previous = doc.assignments.get(role).cloned().unwrap_or_default();
    if previous == primitive {
        return Ok(());
    }
    let before = doc.modes.clone();
    point(doc, role, primitive);
    regenerate(doc, role);
    log(
        doc,
        now,
        &before,
        Change {
            kind: "assign".into(),
            role: role.into(),
            before: previous,
            after: primitive.into(),
            ..Change::default()
        },
    );
    Ok(())
}
fn point(doc: &mut ThemeDocument, role: &str, primitive: &str) {
    if primitive.is_empty() {
        doc.assignments.remove(role);
    } else {
        doc.assignments.insert(role.into(), primitive.into());
    }
}

/// Repairs skip a locked color, and edits ask for it to be unlocked first. Locking changes no
/// color, so it is not a change in the log (the library's undo covers it).
pub fn lock(
    doc: &mut ThemeDocument,
    mode: &str,
    role: &str,
    value: bool,
    now: &str,
) -> Result<(), ForgeError> {
    check(mode, role)?;
    token_mut(doc, mode, role)?.locked = value;
    finish(doc, now);
    Ok(())
}

/// Back to the value the rules produce (for an ink, on the color under it now).
pub fn reset(doc: &mut ThemeDocument, mode: &str, role: &str, now: &str) -> Result<(), ForgeError> {
    check(mode, role)?;
    if token_mut(doc, mode, role)?.locked {
        return Err(locked());
    }
    let before = doc.modes.clone();
    if let Some(base) = rules::ink_base(role) {
        let under = doc
            .token(mode, base)
            .map(|t| t.hex.clone())
            .ok_or_else(bad)?;
        let fresh = rules::ink(&under, rules::dark_ink(&doc.primitives, &doc.assignments)).hex;
        token_mut(doc, mode, role)?.generated = fresh;
    }
    let t = token_mut(doc, mode, role)?;
    if t.hex == t.generated && rules::following(t) {
        return Ok(());
    }
    let old = std::mem::replace(&mut t.hex, t.generated.clone());
    let old_origin = t.origin.clone();
    let snapshot = t.clone();
    token_mut(doc, mode, role)?.origin = generated_origin(doc, &snapshot);
    follow_inks(doc, mode, role);
    log(
        doc,
        now,
        &before,
        Change {
            kind: "reset".into(),
            mode: mode.into(),
            role: role.into(),
            before: old,
            after: snapshot.hex,
            origin: old_origin,
            ..Change::default()
        },
    );
    Ok(())
}

/// Applies one of the repairs suggested for a failing pair. `hex` is the repair the designer saw;
/// it is accepted only if it is still one of the suggestions for the theme as it is now, so a
/// stale screen cannot apply a repair to a theme that has changed since.
pub fn repair(
    doc: &mut ThemeDocument,
    mode: &str,
    pair: &str,
    hex: &str,
    now: &str,
) -> Result<(), ForgeError> {
    let hex = upper(hex)?;
    pair_spec(pair).ok_or_else(bad)?;
    contrast::refresh(doc);
    let finding = doc
        .findings
        .iter()
        .find(|f| f.mode == mode && f.pair == pair)
        .cloned()
        .ok_or_else(bad)?;
    let suggestion = finding
        .suggestions
        .iter()
        .find(|s| s.after == hex)
        .cloned()
        .ok_or_else(stale)?;
    apply_repair(doc, mode, pair, &suggestion, now)
}

fn apply_repair(
    doc: &mut ThemeDocument,
    mode: &str,
    pair: &str,
    s: &super::Suggestion,
    now: &str,
) -> Result<(), ForgeError> {
    let spec = pair_spec(pair).ok_or_else(bad)?;
    let ratio_before = contrast::ratio(doc, mode, spec);
    let before = doc.modes.clone();
    let t = token_mut(doc, mode, &s.role)?;
    if t.locked {
        return Err(locked());
    }
    if t.hex != s.before {
        return Err(stale());
    }
    let old_origin = std::mem::replace(&mut t.origin, "repaired".into());
    t.hex = s.after.clone();
    follow_inks(doc, mode, &s.role);
    let ratio_after = contrast::ratio(doc, mode, spec);
    log(
        doc,
        now,
        &before,
        Change {
            kind: "repair".into(),
            mode: mode.into(),
            role: s.role.clone(),
            before: s.before.clone(),
            after: s.after.clone(),
            origin: old_origin,
            pair: pair.into(),
            ratio_before,
            ratio_after,
            ..Change::default()
        },
    );
    Ok(())
}

/// Repairs every failing pair it can, in one mode or in all, each with its best repair that
/// breaks nothing else, and returns how many it repaired. Such a repair makes its pair pass and no
/// passing pair fail, so every step leaves fewer failures and the loop ends.
pub fn repair_all(
    doc: &mut ThemeDocument,
    mode: Option<&str>,
    now: &str,
) -> Result<usize, ForgeError> {
    if mode.is_some_and(|m| !MODES.contains(&m)) {
        return Err(bad());
    }
    let mut applied = 0;
    for _ in 0..super::PAIRS.len() * MODES.len() {
        contrast::refresh(doc);
        let next = doc
            .findings
            .iter()
            .filter(|f| !f.passes && mode.is_none_or(|m| f.mode == m))
            .find_map(|f| {
                f.suggestions
                    .iter()
                    .find(|s| s.breaks.is_empty())
                    .map(|s| (f.mode.clone(), f.pair.clone(), s.clone()))
            });
        let Some((m, pair, suggestion)) = next else {
            break;
        };
        apply_repair(doc, &m, &pair, &suggestion, now)?;
        applied += 1;
    }
    finish(doc, now);
    Ok(applied)
}

/// Undoes one recorded change, if what it changed has not changed again since.
pub fn revert(doc: &mut ThemeDocument, change: &str, now: &str) -> Result<(), ForgeError> {
    let c = doc
        .changes
        .iter()
        .find(|c| c.id == change)
        .cloned()
        .ok_or_else(bad)?;
    if c.reverted || c.kind == "revert" {
        return Err(bad());
    }
    let before = doc.modes.clone();
    let origin_now;
    if c.mode.is_empty() {
        // An assignment: point the role back, and put back the colors it replaced.
        if doc.assignments.get(&c.role).cloned().unwrap_or_default() != c.after {
            return Err(changed_since());
        }
        for f in &c.follows {
            let t = doc.token(&f.mode, &f.role).ok_or_else(bad)?;
            if t.locked {
                return Err(locked());
            }
            if t.hex != f.after {
                return Err(changed_since());
            }
        }
        origin_now = String::new();
        point(doc, &c.role, &c.before);
        regenerate(doc, &c.role);
        for f in &c.follows {
            let t = token_mut(doc, &f.mode, &f.role)?;
            t.hex = f.before.clone();
            if !f.origin.is_empty() {
                t.origin = f.origin.clone();
            }
        }
        follow_all_inks(doc);
    } else {
        let t = token_mut(doc, &c.mode, &c.role)?;
        if t.locked {
            return Err(locked());
        }
        if t.hex != c.after {
            return Err(changed_since());
        }
        t.hex = c.before.clone();
        origin_now = std::mem::take(&mut t.origin);
        let snapshot = t.clone();
        token_mut(doc, &c.mode, &c.role)?.origin = if !c.origin.is_empty() {
            c.origin.clone()
        } else if snapshot.hex == snapshot.generated {
            generated_origin(doc, &snapshot)
        } else {
            "edited".into()
        };
        follow_inks(doc, &c.mode, &c.role);
    }
    if let Some(original) = doc.changes.iter_mut().find(|e| e.id == change) {
        original.reverted = true;
    }
    log(
        doc,
        now,
        &before,
        Change {
            kind: "revert".into(),
            mode: c.mode.clone(),
            role: c.role.clone(),
            before: c.after.clone(),
            after: c.before.clone(),
            origin: origin_now,
            reverts: c.id.clone(),
            pair: c.pair.clone(),
            ratio_before: c.ratio_after,
            ratio_after: c.ratio_before,
            ..Change::default()
        },
    );
    Ok(())
}

/// Remembers the last export (format and file name), for the export sheet's defaults.
pub fn note_export(doc: &mut ThemeDocument, format: &str, file: &str, now: &str) {
    doc.export.format = clip(format, 16);
    let file: String = file.chars().filter(|c| !c.is_control()).collect();
    doc.export.file = clip(&file, 255);
    doc.export.at = now.into();
    doc.export.standard = if format == "tokens" {
        super::TOKENS_STANDARD.into()
    } else {
        String::new()
    };
}
