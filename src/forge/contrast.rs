//! Contrast findings and repairs.
//!
//! Every pair in [`PAIRS`] is measured in every mode with the WCAG 2 ratio (`Color::ratio`, the
//! same as the Contrast tool) and APCA Lc (`Color::apca`). A pair that falls short of its target
//! gets up to three repairs. A repair moves one of the two colors along OKLCH lightness only: hue
//! kept, chroma given up only where sRGB has none left. It moves away from the other color, never
//! through it (that would turn a light page dark), no further than it must (the smallest lightness
//! step that reaches the target), and never touches a locked color. An ink that follows the moved
//! color moves with it, as it will when the repair is applied. Repairs are ranked first by whether
//! they would break another pair that passes now, then by how visible the change is.
use super::rules::{self, INKS};
use super::{Finding, Follow, MODES, PAIRS, PairSpec, Suggestion, ThemeDocument, Token, parse_hex};
use crate::color::Color;
use std::collections::BTreeMap;

/// Ratios are compared exactly as computed: 4.499 is short of 4.5 (WCAG does not round).
pub fn level(kind: &str, ratio: f64) -> &'static str {
    match kind {
        "text" if ratio >= 7. => "AAA",
        "text" if ratio >= 4.5 => "AA",
        "text" if ratio >= 3. => "AA18",
        "ui" if ratio >= 3. => "UI",
        _ => "fail",
    }
}

fn color(t: &Token) -> Color {
    parse_hex(&t.hex).unwrap_or(Color(0, 0, 0))
}

/// One pair in one mode. `dark_ink` is the theme's darker ink, for inks that follow a repair.
pub fn measure(
    roles: &BTreeMap<String, Token>,
    mode: &str,
    spec: &PairSpec,
    dark_ink: Color,
) -> Option<Finding> {
    let (fg, bg) = (roles.get(spec.fg)?, roles.get(spec.bg)?);
    let ratio = color(fg).ratio(color(bg));
    let passes = ratio >= spec.target;
    Some(Finding {
        mode: mode.into(),
        pair: spec.id(),
        foreground: spec.fg.into(),
        background: spec.bg.into(),
        kind: spec.kind.into(),
        ratio,
        apca: Color::apca(color(bg), color(fg)),
        target: spec.target,
        apca_target: spec.apca,
        level: level(spec.kind, ratio).into(),
        passes,
        suggestions: if passes {
            Vec::new()
        } else {
            suggest(roles, mode, spec, dark_ink)
        },
    })
}

/// Works every finding out again. Called after every change and whenever a document is read.
pub fn refresh(doc: &mut ThemeDocument) {
    let ink = rules::dark_ink(&doc.primitives, &doc.assignments);
    doc.findings = MODES
        .iter()
        .filter_map(|m| doc.modes.get(*m).map(|roles| (*m, roles)))
        .flat_map(|(mode, roles)| {
            PAIRS
                .iter()
                .filter_map(move |p| measure(roles, mode, p, ink))
        })
        .collect();
}

/// The ratio of one pair as the document stands.
pub fn ratio(doc: &ThemeDocument, mode: &str, pair: &PairSpec) -> f64 {
    match (doc.token(mode, pair.fg), doc.token(mode, pair.bg)) {
        (Some(fg), Some(bg)) => color(fg).ratio(color(bg)),
        _ => 0.,
    }
}

/// The lightness nearest `from`, moving one way only, at which `at(l)` passes: `from` itself when
/// it already does, `None` when nothing up to black or white does. Steps of 0.01, the last one
/// narrowed down by halving it 14 times (to about 0.000001).
pub fn reach(
    at: &dyn Fn(f64) -> Color,
    from: f64,
    passes: &dyn Fn(Color) -> bool,
    lighter: bool,
) -> Option<f64> {
    if passes(at(from)) {
        return Some(from);
    }
    let mut inside = from;
    for k in 1..=101 {
        let next = if lighter {
            (from + 0.01 * k as f64).min(1.)
        } else {
            (from - 0.01 * k as f64).max(0.)
        };
        if passes(at(next)) {
            let (mut fail, mut pass) = (inside, next);
            for _ in 0..14 {
                let mid = (fail + pass) / 2.;
                if passes(at(mid)) {
                    pass = mid;
                } else {
                    fail = mid;
                }
            }
            return Some(pass);
        }
        if next <= 0. || next >= 1. {
            return None;
        }
        inside = next;
    }
    None
}

/// The color reached by moving `start` along lightness until it has `target` contrast with
/// `other`, or `None` when it already has or no lightness in that direction gets there.
pub fn search(start: Color, other: Color, target: f64, lighter: bool) -> Option<Color> {
    let passes = |x: Color| x.ratio(other) >= target;
    if passes(start) {
        return None;
    }
    let (l, c, h) = crate::names::oklch(start);
    let at = |l: f64| Color::from_oklch_mapped(l, c, h);
    let found = at(reach(&at, l, &passes, lighter)?);
    (found != start && passes(found)).then_some(found)
}

/// Up to three repairs for a failing pair, best first.
pub fn suggest(
    roles: &BTreeMap<String, Token>,
    mode: &str,
    spec: &PairSpec,
    dark_ink: Color,
) -> Vec<Suggestion> {
    let (Some(fg), Some(bg)) = (roles.get(spec.fg), roles.get(spec.bg)) else {
        return Vec::new();
    };
    let now = |role: &str| roles.get(role).map(color);
    let mut found: Vec<Suggestion> = Vec::new();
    // The foreground first: text and marks are cheaper to move than the surface under them.
    for (role, moving, other) in [(spec.fg, fg, bg), (spec.bg, bg, fg)] {
        if moving.locked {
            continue;
        }
        let (start, against) = (color(moving), color(other));
        let (a, b) = (start.luminance(), against.luminance());
        let ways: &[bool] = if a > b {
            &[true]
        } else if a < b {
            &[false]
        } else {
            &[false, true]
        };
        for &lighter in ways {
            let Some(after) = search(start, against, spec.target, lighter) else {
                continue;
            };
            let mut moved: BTreeMap<&str, Color> = BTreeMap::from([(role, after)]);
            let mut follows = Vec::new();
            for (on, of) in INKS {
                let Some(t) = roles.get(on).filter(|t| of == role && rules::following(t)) else {
                    continue;
                };
                let ink = rules::ink(&after.hex(), dark_ink).hex;
                if ink != t.hex {
                    moved.insert(on, parse_hex(&ink).unwrap_or(after));
                    follows.push(Follow {
                        mode: mode.into(),
                        role: on.into(),
                        before: t.hex.clone(),
                        after: ink,
                        origin: t.origin.clone(),
                    });
                }
            }
            let then = |role: &str| moved.get(role).copied().or_else(|| now(role));
            let (Some(fg_after), Some(bg_after)) = (then(spec.fg), then(spec.bg)) else {
                continue;
            };
            let ratio = fg_after.ratio(bg_after);
            if ratio < spec.target {
                continue;
            }
            let breaks = PAIRS
                .iter()
                .filter(|p| {
                    p.id() != spec.id() && (moved.contains_key(p.fg) || moved.contains_key(p.bg))
                })
                .filter(|p| match (now(p.fg), now(p.bg), then(p.fg), then(p.bg)) {
                    (Some(a), Some(b), Some(c), Some(d)) => {
                        a.ratio(b) >= p.target && c.ratio(d) < p.target
                    }
                    _ => false,
                })
                .map(PairSpec::id)
                .collect();
            found.push(Suggestion {
                role: role.into(),
                before: moving.hex.clone(),
                after: after.hex(),
                delta: start.delta_e(after),
                ratio,
                apca: Color::apca(bg_after, fg_after),
                lighter,
                breaks,
                follows,
            });
        }
    }
    found.sort_by(|a, b| {
        a.breaks
            .len()
            .cmp(&b.breaks.len())
            .then(a.delta.total_cmp(&b.delta))
    });
    let mut seen = std::collections::HashSet::new();
    found.retain(|s| seen.insert((s.role.clone(), s.after.clone())));
    found.truncate(3);
    found
}
