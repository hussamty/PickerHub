use super::rules::{self, SourceColor};
use super::*;
use crate::color::Color;
use serde_json::json;

const NOW: &str = "2026-12-06T00:00:00Z";
const LATER: &str = "2026-12-06T00:05:00Z";

fn colors(list: &[(&str, f64)]) -> Vec<SourceColor> {
    list.iter()
        .map(|(h, p)| SourceColor {
            hex: h.to_string(),
            percent: *p,
        })
        .collect()
}
fn source() -> Source {
    Source {
        kind: "image".into(),
        label: "fixture".into(),
        fingerprint: "00ff".into(),
        width: 10,
        height: 10,
        ..Source::default()
    }
}
/// Five images' colors, each a case the rules must handle: a warm photo, a dark interface, no
/// color at all, everything mid-gray, and nothing but vivid colors.
fn fixtures() -> Vec<(&'static str, Vec<SourceColor>)> {
    vec![
        (
            "warm",
            colors(&[
                ("#F3EBDD", 46.),
                ("#2B211C", 18.),
                ("#C8553D", 14.),
                ("#E8B04B", 9.),
                ("#8A9A5B", 7.),
                ("#6B4F3F", 6.),
            ]),
        ),
        (
            "cool",
            colors(&[
                ("#0E1A2B", 52.),
                ("#E6EEF5", 20.),
                ("#3B82F6", 12.),
                ("#22D3EE", 9.),
                ("#64748B", 7.),
            ]),
        ),
        (
            "monochrome",
            colors(&[
                ("#FFFFFF", 60.),
                ("#1A1A1A", 25.),
                ("#7A7A7A", 10.),
                ("#C4C4C4", 5.),
            ]),
        ),
        (
            "low-contrast",
            colors(&[
                ("#BFC5CC", 50.),
                ("#A9B0B8", 30.),
                ("#9CA3AF", 15.),
                ("#8FA3C0", 5.),
            ]),
        ),
        (
            "saturated",
            colors(&[
                ("#FF0055", 35.),
                ("#00E5FF", 25.),
                ("#FFE600", 20.),
                ("#7A00FF", 20.),
            ]),
        ),
    ]
}
fn theme(name: &str) -> ThemeDocument {
    let (_, list) = fixtures().into_iter().find(|(n, _)| *n == name).unwrap();
    ops::create("t1", name, NOW, source(), &list).unwrap()
}
fn all() -> Vec<ThemeDocument> {
    fixtures()
        .iter()
        .map(|(n, list)| ops::create("t1", n, NOW, source(), list).unwrap())
        .collect()
}
fn lch(hex: &str) -> (f64, f64, f64) {
    crate::names::oklch(parse_hex(hex).unwrap())
}
fn hue_gap(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.);
    d.min(360. - d)
}
fn hex(doc: &ThemeDocument, mode: &str, role: &str) -> String {
    doc.token(mode, role).unwrap().hex.clone()
}
fn finding<'a>(doc: &'a ThemeDocument, mode: &str, pair: &str) -> &'a Finding {
    doc.findings
        .iter()
        .find(|f| f.mode == mode && f.pair == pair)
        .unwrap()
}
fn ratio(a: &str, b: &str) -> f64 {
    parse_hex(a).unwrap().ratio(parse_hex(b).unwrap())
}

// Generation.

#[test]
fn the_same_colors_always_give_the_same_theme() {
    for (name, list) in fixtures() {
        let a = ops::create("t1", name, NOW, source(), &list).unwrap();
        let b = ops::create("t1", name, NOW, source(), &list).unwrap();
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap(),
            "{name}"
        );
        assert!(validate(&a), "{name}");
    }
}

#[test]
fn primitives_keep_the_image_colors_largest_first() {
    let list = colors(&[
        ("#ff0000", 10.),
        ("#FF0000", 5.),
        ("#00ff00", 20.),
        ("not a color", 50.),
        ("#0000FF", f64::NAN),
    ]);
    let prims = rules::primitives(&list);
    let got: Vec<(&str, &str, f64)> = prims
        .iter()
        .map(|p| (p.id.as_str(), p.hex.as_str(), p.percent))
        .collect();
    assert_eq!(
        got,
        [
            ("p1", "#00FF00", 20.),
            ("p2", "#FF0000", 15.),
            ("p3", "#0000FF", 0.)
        ]
    );
    // Token names come from the color's family, numbered when one repeats.
    let cool = theme("cool");
    let tokens: Vec<&str> = cool.primitives.iter().map(|p| p.token.as_str()).collect();
    assert_eq!(tokens, ["blue", "neutral", "blue-2", "teal", "blue-3"]);
    let warm = theme("warm");
    let hexes: Vec<&str> = warm.primitives.iter().map(|p| p.hex.as_str()).collect();
    assert_eq!(
        hexes,
        [
            "#F3EBDD", "#2B211C", "#C8553D", "#E8B04B", "#8A9A5B", "#6B4F3F"
        ]
    );
}

#[test]
fn every_token_says_where_it_came_from() {
    for doc in all() {
        for mode in MODES {
            for role in ROLES {
                let t = doc.token(mode, role).unwrap();
                assert!(
                    rules::RULES.contains(&t.rule.as_str()),
                    "{} {role}: {}",
                    doc.name,
                    t.rule
                );
                assert_eq!(t.hex, t.generated, "a new theme has no repairs or edits");
                assert!(ORIGINS[..2].contains(&t.origin.as_str()));
                match doc.primitive(&t.source) {
                    Some(p) => assert_eq!(t.origin == "source", t.hex == p.hex),
                    None => assert!(t.source.is_empty() && t.origin == "derived"),
                }
            }
        }
    }
    // The warm photo: its cream is the light page and its near-black the light text, exactly.
    let warm = theme("warm");
    let t = warm.token("light", "background").unwrap();
    assert_eq!(
        (
            t.hex.as_str(),
            t.source.as_str(),
            t.origin.as_str(),
            t.rule.as_str()
        ),
        ("#F3EBDD", "p1", "source", "lightestNeutral")
    );
    let t = warm.token("light", "text").unwrap();
    assert_eq!(
        (t.hex.as_str(), t.rule.as_str()),
        ("#2B211C", "darkestNeutral")
    );
    let t = warm.token("light", "primary").unwrap();
    assert_eq!(
        (t.hex.as_str(), t.rule.as_str()),
        ("#C8553D", "mostColorful")
    );
    // The other end of the neutrals in dark mode.
    assert_eq!(hex(&warm, "dark", "background"), "#2B211C");
    assert_eq!(hex(&warm, "dark", "text"), "#F3EBDD");
}

#[test]
fn a_quiet_dark_color_serves_as_the_dark_page() {
    // The dark interface's navy is "blue" to the name classifier, but it is the page.
    let cool = theme("cool");
    assert_eq!(cool.source.natural, "dark");
    let t = cool.token("dark", "background").unwrap();
    assert_eq!((t.hex.as_str(), t.origin.as_str()), ("#0E1A2B", "source"));
    assert_eq!(hex(&cool, "light", "text"), "#0E1A2B");
    assert_eq!(cool.token("light", "primary").unwrap().source, "p3");
    assert_eq!(theme("warm").source.natural, "light");
}

#[test]
fn ramps_step_down_in_lightness_and_keep_their_hue() {
    for doc in all() {
        for p in &doc.primitives {
            assert_eq!(p.ramp.len(), crate::color::TONE_STEPS.len());
            let ls: Vec<(f64, f64, f64)> = p.ramp.iter().map(|h| lch(h)).collect();
            for (w, (_, aim)) in ls.windows(2).zip(crate::color::TONE_STEPS.iter().skip(1)) {
                assert!(w[1].0 < w[0].0, "{} ramp goes darker", p.hex);
                assert!((w[1].0 - aim).abs() < 0.02, "{} step near {aim}", p.hex);
            }
            if p.oklch[1] > 0.05 {
                for (l, c, h) in &ls[2..9] {
                    if *c > 0.03 {
                        assert!(hue_gap(*h, p.oklch[2]) < 8., "{} at {l}: hue {h}", p.hex);
                    }
                }
            }
        }
    }
}

#[test]
fn dark_mode_moves_roles_rather_than_inverting_them() {
    for doc in all() {
        let l = |m: &str, r: &str| lch(&hex(&doc, m, r)).0;
        assert!(
            l("dark", "background") < 0.3 && l("light", "background") > 0.9,
            "{}",
            doc.name
        );
        assert!(
            l("dark", "text") > 0.85 && l("light", "text") < 0.35,
            "{}",
            doc.name
        );
        assert!(
            l("dark", "surface") > l("dark", "background"),
            "dark cards are raised"
        );
        let (p_light, p_dark) = (
            lch(&hex(&doc, "light", "primary")),
            lch(&hex(&doc, "dark", "primary")),
        );
        if p_light.1 > 0.05 && p_dark.1 > 0.05 {
            assert!(
                hue_gap(p_light.2, p_dark.2) < 6.,
                "{} primary keeps its hue",
                doc.name
            );
        }
    }
}

#[test]
fn colors_the_rules_derive_always_read_on_the_page() {
    // A derived color's lightness is the rules' own choice, so it is chosen to pass. Only a
    // designer's exact color is left as it is and flagged.
    for doc in all() {
        for f in doc.findings.iter().filter(|f| !f.passes) {
            let t = doc.token(&f.mode, &f.foreground).unwrap();
            assert_eq!(t.origin, "source", "{} {} {}", doc.name, f.mode, f.pair);
            assert!(!f.suggestions.is_empty());
        }
    }
    assert_eq!(theme("monochrome").problems(), 0);
    assert_eq!(theme("saturated").problems(), 0);
    // The warm photo's terracotta is kept exactly in light mode, short of 4.5:1 on the cream.
    let warm = theme("warm");
    let f = finding(&warm, "light", "primary/background");
    assert!(!f.passes && (f.ratio - 3.68).abs() < 0.01 && f.level == "AA18");
}

#[test]
fn status_and_focus_never_look_like_something_else() {
    for doc in all() {
        for mode in MODES {
            let brand = [
                doc.token(mode, "primary").unwrap().source.clone(),
                doc.token(mode, "accent").unwrap().source.clone(),
            ];
            for role in ["success", "warning", "danger"] {
                let t = doc.token(mode, role).unwrap();
                assert!(
                    t.source.is_empty() || !brand.contains(&t.source),
                    "{} {role}",
                    doc.name
                );
            }
            let focus = lch(&hex(&doc, mode, "focus"));
            let danger = lch(&hex(&doc, mode, "danger"));
            if focus.1 > 0.04 {
                assert!(
                    hue_gap(focus.2, danger.2) >= 25.,
                    "{} {mode} focus vs danger",
                    doc.name
                );
            }
        }
    }
    // Warm: the terracotta primary is near danger's red, so focus is the standard blue.
    assert_eq!(
        theme("warm").token("light", "focus").unwrap().rule,
        "standardFocus"
    );
    assert_eq!(
        theme("cool").token("light", "focus").unwrap().rule,
        "primaryFocus"
    );
}

// Contrast.

#[test]
fn levels_follow_wcag_exactly() {
    assert_eq!(contrast::level("text", 21.), "AAA");
    assert_eq!(contrast::level("text", 7.), "AAA");
    assert_eq!(contrast::level("text", 4.5), "AA");
    assert_eq!(contrast::level("text", 4.499), "AA18");
    assert_eq!(contrast::level("text", 2.99), "fail");
    assert_eq!(contrast::level("ui", 3.), "UI");
    assert_eq!(contrast::level("ui", 2.999), "fail");
    assert!((ratio("#000000", "#FFFFFF") - 21.).abs() < 1e-9);
    // Every pair is measured in every mode, with APCA beside it.
    let doc = theme("cool");
    assert_eq!(doc.findings.len(), PAIRS.len() * MODES.len());
    let f = finding(&doc, "dark", "text/background");
    assert!(
        f.passes && f.apca < 0.,
        "light text on dark has negative Lc"
    );
    assert_eq!(f.apca_target, 75.);
}

#[test]
fn repairs_reach_the_target_by_lightness_alone() {
    for doc in all() {
        for f in doc.findings.iter().filter(|f| !f.passes) {
            for s in &f.suggestions {
                assert!(s.ratio >= f.target, "{} {}", doc.name, f.pair);
                assert!(s.delta > 0. && s.before != s.after);
                let (before, after) = (lch(&s.before), lch(&s.after));
                if before.1 > 0.05 && after.1 > 0.05 {
                    assert!(hue_gap(before.2, after.2) < 4., "{} hue kept", f.pair);
                }
                // Away from the other color, never through it.
                let role = doc.token(&f.mode, &s.role).unwrap();
                let other = if s.role == f.foreground {
                    &f.background
                } else {
                    &f.foreground
                };
                let other = parse_hex(&hex(&doc, &f.mode, other)).unwrap().luminance();
                let (was, now) = (
                    parse_hex(&role.hex).unwrap().luminance(),
                    parse_hex(&s.after).unwrap().luminance(),
                );
                assert_eq!(was > other, now > other, "{} {}", doc.name, f.pair);
            }
        }
    }
    // Nothing reaches 4.5:1 against mid-gray by getting lighter: white itself falls short.
    let gray = parse_hex("#777777").unwrap();
    assert_eq!(contrast::search(gray, gray, 4.5, true), None);
    assert_eq!(contrast::search(gray, gray, 22., false), None);
    let black = contrast::search(gray, parse_hex("#FFFFFF").unwrap(), 21., false);
    assert_eq!(black, Some(Color(0, 0, 0)));
}

#[test]
fn a_repair_takes_the_ink_on_it_along() {
    let mut doc = theme("warm");
    assert_eq!(hex(&doc, "light", "onPrimary"), "#000000");
    let f = finding(&doc, "light", "primary/background").clone();
    let s = &f.suggestions[0];
    assert_eq!(s.role, "primary");
    assert!(s.breaks.is_empty(), "the ink follows, so it is not broken");
    assert_eq!(s.follows.len(), 1);
    assert_eq!(
        (s.follows[0].role.as_str(), s.follows[0].after.as_str()),
        ("onPrimary", "#FFFFFF")
    );

    ops::repair(&mut doc, "light", "primary/background", &s.after, LATER).unwrap();
    let t = doc.token("light", "primary").unwrap();
    assert_eq!(
        (t.hex.as_str(), t.origin.as_str(), t.generated.as_str()),
        (s.after.as_str(), "repaired", "#C8553D")
    );
    assert_eq!(hex(&doc, "light", "onPrimary"), "#FFFFFF");
    assert!(finding(&doc, "light", "primary/background").passes);
    assert!(finding(&doc, "light", "onPrimary/primary").passes);
    let c = doc.changes.last().unwrap();
    assert_eq!(
        (
            c.kind.as_str(),
            c.mode.as_str(),
            c.role.as_str(),
            c.pair.as_str()
        ),
        ("repair", "light", "primary", "primary/background")
    );
    assert_eq!(
        (c.before.as_str(), c.after.as_str(), c.origin.as_str()),
        ("#C8553D", s.after.as_str(), "source")
    );
    assert!(c.ratio_before <= f.ratio && f.ratio - c.ratio_before < 1e-4);
    assert!(c.ratio_after >= 4.5 && c.delta > 0.);
    assert_eq!(c.follows.len(), 1);
    assert_eq!(
        (c.follows[0].role.as_str(), c.follows[0].before.as_str()),
        ("onPrimary", "#000000")
    );
    assert!(validate(&doc));

    // Reverting it puts back the color, its origin and the ink.
    let before_repair = theme("warm");
    let id = c.id.clone();
    ops::revert(&mut doc, &id, LATER).unwrap();
    assert_eq!(doc.modes, before_repair.modes);
    assert!(doc.changes.iter().find(|c| c.id == id).unwrap().reverted);
    let r = doc.changes.last().unwrap().clone();
    assert_eq!(
        (r.kind.as_str(), r.reverts.as_str(), r.after.as_str()),
        ("revert", id.as_str(), "#C8553D")
    );
    assert_eq!(r.follows[0].after, "#000000");
    // A change is reverted once, and a revert is not itself reverted.
    assert_eq!(
        ops::revert(&mut doc, &id, LATER),
        Err(ForgeError::invalid())
    );
    let rid = r.id.clone();
    assert_eq!(
        ops::revert(&mut doc, &rid, LATER),
        Err(ForgeError::invalid())
    );
}

#[test]
fn fix_all_repairs_everything_it_safely_can() {
    for mut doc in all() {
        let failing = doc.problems();
        let n = ops::repair_all(&mut doc, None, LATER).unwrap();
        assert_eq!(doc.problems(), 0, "{}", doc.name);
        assert!(n <= failing, "one repair can fix more than one pair");
        assert_eq!(doc.changes.iter().filter(|c| c.kind == "repair").count(), n);
        assert!(validate(&doc));
    }
    // One mode at a time.
    let mut doc = theme("cool");
    ops::repair_all(&mut doc, Some("dark"), LATER).unwrap();
    assert!(doc.findings.iter().all(|f| f.passes || f.mode == "light"));
    assert!(doc.problems() > 0);
    assert_eq!(
        ops::repair_all(&mut doc, Some("sepia"), LATER),
        Err(ForgeError::invalid())
    );
}

#[test]
fn a_repair_that_would_break_another_pair_is_flagged_and_not_applied_by_fix_all() {
    // A dark blue primary with white text the designer set: lightening the blue enough to read
    // on the navy page would leave the white text short of 4.5:1.
    let mut doc = theme("cool");
    ops::set_value(&mut doc, "dark", "primary", "#3D5AFE", LATER).unwrap();
    assert_eq!(hex(&doc, "dark", "onPrimary"), "#FFFFFF");
    ops::lock(&mut doc, "dark", "onPrimary", true, LATER).unwrap();
    let f = finding(&doc, "dark", "primary/background");
    assert!(!f.passes);
    assert!(!f.suggestions.is_empty());
    assert!(
        f.suggestions
            .iter()
            .all(|s| s.breaks.contains(&"onPrimary/primary".to_string()))
    );
    ops::repair_all(&mut doc, Some("dark"), LATER).unwrap();
    assert!(!finding(&doc, "dark", "primary/background").passes);
    assert_eq!(hex(&doc, "dark", "primary"), "#3D5AFE");
    assert!(finding(&doc, "dark", "onPrimary/primary").passes);
}

#[test]
fn locked_colors_are_never_changed() {
    let mut doc = theme("warm");
    ops::lock(&mut doc, "light", "primary", true, LATER).unwrap();
    let f = finding(&doc, "light", "primary/background");
    assert!(f.suggestions.iter().all(|s| s.role != "primary"));
    ops::repair_all(&mut doc, None, LATER).unwrap();
    assert_eq!(hex(&doc, "light", "primary"), "#C8553D");
    let locked = ForgeError::new("role_locked", "هذا اللون مقفل. افتح القفل أولاً.");
    assert_eq!(
        ops::set_value(&mut doc, "light", "primary", "#000000", LATER),
        Err(locked)
    );
    assert_eq!(ops::reset(&mut doc, "light", "primary", LATER), Err(locked));
    assert_eq!(ops::assign(&mut doc, "primary", "p4", LATER), Err(locked));
    ops::lock(&mut doc, "light", "primary", false, LATER).unwrap();
    ops::set_value(&mut doc, "light", "primary", "#000000", LATER).unwrap();
    // A locked ink stays as it is when the color under it moves.
    let mut doc = theme("warm");
    ops::lock(&mut doc, "light", "onPrimary", true, LATER).unwrap();
    ops::set_value(&mut doc, "light", "primary", "#1A1A8A", LATER).unwrap();
    assert_eq!(hex(&doc, "light", "onPrimary"), "#000000");
}

#[test]
fn a_stale_repair_is_refused() {
    let mut doc = theme("warm");
    let after = finding(&doc, "light", "primary/background").suggestions[0]
        .after
        .clone();
    let stale = ForgeError::new(
        "repair_stale",
        "تغيّرت السمة منذ اقتراح هذا الإصلاح. راجع الاقتراحات الجديدة.",
    );
    assert_eq!(
        ops::repair(&mut doc, "light", "primary/background", "#123456", LATER),
        Err(stale)
    );
    ops::repair(&mut doc, "light", "primary/background", &after, LATER).unwrap();
    // The same repair again: the pair passes now, so nothing is suggested.
    assert_eq!(
        ops::repair(&mut doc, "light", "primary/background", &after, LATER),
        Err(stale)
    );
    assert_eq!(
        ops::repair(&mut doc, "light", "nope/none", &after, LATER),
        Err(ForgeError::invalid())
    );
}

// Edits.

#[test]
fn an_edit_is_recorded_and_can_be_reset_or_reverted() {
    let mut doc = theme("warm");
    let original = doc.clone();
    ops::set_value(&mut doc, "light", "primary", "#1a1a8a", LATER).unwrap();
    let t = doc.token("light", "primary").unwrap();
    assert_eq!(
        (t.hex.as_str(), t.origin.as_str(), t.generated.as_str()),
        ("#1A1A8A", "edited", "#C8553D")
    );
    assert_eq!(
        hex(&doc, "light", "onPrimary"),
        "#FFFFFF",
        "the ink follows an edit too"
    );
    let c = doc.changes.last().unwrap().clone();
    assert_eq!(
        (
            c.kind.as_str(),
            c.before.as_str(),
            c.after.as_str(),
            c.id.as_str()
        ),
        ("edit", "#C8553D", "#1A1A8A", "c1")
    );
    assert_eq!(doc.updated_at, LATER);
    // The same value again changes nothing.
    ops::set_value(&mut doc, "light", "primary", "#1A1A8A", LATER).unwrap();
    assert_eq!(doc.changes.len(), 1);
    assert_eq!(
        ops::set_value(&mut doc, "light", "primary", "1A1A8A", LATER),
        Err(ForgeError::new("invalid_hex", "أدخل ست خانات HEX."))
    );
    assert_eq!(
        ops::set_value(&mut doc, "sepia", "primary", "#000000", LATER),
        Err(ForgeError::invalid())
    );

    // Reset goes back to the rule's value.
    ops::reset(&mut doc, "light", "primary", LATER).unwrap();
    assert_eq!(doc.modes, original.modes);
    assert_eq!(doc.changes.last().unwrap().kind, "reset");
    ops::reset(&mut doc, "light", "primary", LATER).unwrap();
    assert_eq!(doc.changes.len(), 2, "nothing to reset");

    // The edit cannot be reverted now: the color changed since. Reverting the reset can.
    let changed = ForgeError::new(
        "changed_since",
        "تغيّر هذا اللون بعد ذلك. تراجع عن التغيير الأحدث أولاً.",
    );
    assert_eq!(ops::revert(&mut doc, "c1", LATER), Err(changed));
    ops::revert(&mut doc, "c2", LATER).unwrap();
    let t = doc.token("light", "primary").unwrap();
    assert_eq!((t.hex.as_str(), t.origin.as_str()), ("#1A1A8A", "edited"));
    ops::revert(&mut doc, "c1", LATER).unwrap();
    assert_eq!(doc.modes, original.modes);
    assert!(validate(&doc));
}

#[test]
fn an_ink_set_by_hand_stops_following_until_it_is_reset() {
    let mut doc = theme("warm");
    ops::set_value(&mut doc, "light", "onPrimary", "#FF00FF", LATER).unwrap();
    ops::set_value(&mut doc, "light", "primary", "#1A1A8A", LATER).unwrap();
    assert_eq!(hex(&doc, "light", "onPrimary"), "#FF00FF");
    // Its rule value kept up, so a reset picks the right ink for the color under it now.
    assert_eq!(
        doc.token("light", "onPrimary").unwrap().generated,
        "#FFFFFF"
    );
    ops::reset(&mut doc, "light", "onPrimary", LATER).unwrap();
    let t = doc.token("light", "onPrimary").unwrap();
    assert_eq!((t.hex.as_str(), t.origin.as_str()), ("#FFFFFF", "derived"));
}

#[test]
fn a_locked_ink_keeps_its_color_but_not_a_stale_rule_value() {
    let mut doc = theme("warm");
    let ink = hex(&doc, "light", "onPrimary");
    ops::lock(&mut doc, "light", "onPrimary", true, LATER).unwrap();
    // A pale primary needs a dark ink; the locked one stays as it was.
    ops::set_value(&mut doc, "light", "primary", "#F4E8A8", LATER).unwrap();
    let t = doc.token("light", "onPrimary").unwrap();
    assert_eq!(t.hex, ink);
    assert_ne!(
        t.generated, ink,
        "the rule value follows the color under the ink"
    );
    // Unlocked, it keeps its color until it is reset, and the reset gives the ink that reads.
    ops::lock(&mut doc, "light", "onPrimary", false, LATER).unwrap();
    assert_eq!(hex(&doc, "light", "onPrimary"), ink);
    let generated = doc.token("light", "onPrimary").unwrap().generated.clone();
    ops::reset(&mut doc, "light", "onPrimary", LATER).unwrap();
    assert_eq!(hex(&doc, "light", "onPrimary"), generated);
    assert!(finding(&doc, "light", "onPrimary/primary").passes);
}

#[test]
fn pointing_a_role_at_another_color_changes_it_in_every_mode() {
    let mut doc = theme("cool");
    let original = doc.clone();
    ops::assign(&mut doc, "background", "p3", LATER).unwrap();
    assert_eq!(
        doc.assignments.get("background").map(String::as_str),
        Some("p3")
    );
    for mode in MODES {
        let t = doc.token(mode, "background").unwrap();
        assert_eq!((t.source.as_str(), t.rule.as_str()), ("p3", "chosen"));
        let (_, _, h) = lch(&t.hex);
        assert!(
            hue_gap(h, 260.) < 15.,
            "{mode} background takes the blue's hue"
        );
        assert_eq!(doc.token(mode, "surface").unwrap().source, "p3");
        // Text is its own role: it does not move.
        assert_eq!(doc.token(mode, "text"), original.token(mode, "text"));
    }
    let c = doc.changes.last().unwrap();
    assert_eq!(
        (
            c.kind.as_str(),
            c.mode.as_str(),
            c.before.as_str(),
            c.after.as_str()
        ),
        ("assign", "", "", "p3")
    );
    let moved: Vec<(&str, &str)> = c
        .follows
        .iter()
        .map(|f| (f.mode.as_str(), f.role.as_str()))
        .collect();
    for mode in MODES {
        for role in ["background", "surface", "border"] {
            assert!(moved.contains(&(mode, role)), "{mode} {role} moved");
        }
        assert!(!moved.contains(&(mode, "text")));
    }
    // A derived color that must read on the page may move with it, and says so.
    assert!(
        moved
            .iter()
            .all(|(m, r)| ["background", "surface", "border"].contains(r)
                || doc.token(m, r).unwrap().origin == "derived")
    );
    assert!(validate(&doc));
    // Reverting points it back and puts every color back.
    let id = c.id.clone();
    ops::revert(&mut doc, &id, LATER).unwrap();
    assert!(doc.assignments.is_empty());
    assert_eq!(doc.modes, original.modes);
    // Pointing back at the rule's choice is an assignment too.
    ops::assign(&mut doc, "primary", "p4", LATER).unwrap();
    ops::assign(&mut doc, "primary", "", LATER).unwrap();
    assert_eq!(doc.modes, original.modes);
    assert_eq!(
        ops::assign(&mut doc, "surface", "p1", LATER),
        Err(ForgeError::invalid())
    );
    assert_eq!(
        ops::assign(&mut doc, "primary", "p9", LATER),
        Err(ForgeError::invalid())
    );
}

#[test]
fn an_assignment_keeps_colors_set_by_hand() {
    let mut doc = theme("cool");
    let was = doc.token("light", "surface").unwrap().generated.clone();
    ops::set_value(&mut doc, "light", "surface", "#FAFAFA", LATER).unwrap();
    ops::assign(&mut doc, "background", "p3", LATER).unwrap();
    let t = doc.token("light", "surface").unwrap();
    assert_eq!(
        (t.hex.as_str(), t.origin.as_str(), t.source.as_str()),
        ("#FAFAFA", "edited", "p3")
    );
    assert_ne!(t.generated, was, "a reset now gives the new rule's value");
    // Changing a color the assignment moved blocks reverting it.
    ops::set_value(&mut doc, "dark", "background", "#000000", LATER).unwrap();
    let id = doc
        .changes
        .iter()
        .find(|c| c.kind == "assign")
        .unwrap()
        .id
        .clone();
    assert_eq!(
        ops::revert(&mut doc, &id, LATER).unwrap_err().code,
        "changed_since"
    );
}

#[test]
fn assigning_the_accent_frees_its_color_for_nothing_else() {
    // Warm: the amber is the accent, so warning uses the standard hue. Point accent at the green
    // and the amber is free to be warning.
    let mut doc = theme("warm");
    assert_eq!(doc.token("light", "warning").unwrap().rule, "standardHue");
    ops::assign(&mut doc, "accent", "p5", LATER).unwrap();
    let t = doc.token("light", "warning").unwrap();
    assert_eq!((t.source.as_str(), t.rule.as_str()), ("p4", "imageHue"));
}

#[test]
fn the_change_log_keeps_the_latest_sixty() {
    let mut doc = theme("warm");
    for i in 0..70 {
        let v = format!("#{:02X}{:02X}{:02X}", i * 3, 40, 90);
        ops::set_value(&mut doc, "light", "muted", &v, LATER).unwrap();
    }
    assert_eq!(doc.changes.len(), MAX_CHANGES);
    assert_eq!(doc.changes[0].id, "c11");
    assert_eq!(doc.changes.last().unwrap().id, "c70");
    assert!(validate(&doc));
}

#[test]
fn long_labels_are_cut_to_what_a_document_may_hold() {
    // Lengths are counted in UTF-16 units, as the interface counts them: an emoji takes two.
    let (_, list) = fixtures().into_iter().next().unwrap();
    let mut from = source();
    from.label = "🎨".repeat(80);
    let mut doc = ops::create("t1", "warm", NOW, from, &list).unwrap();
    assert_eq!(doc.source.label, "🎨".repeat(50));
    ops::note_export(&mut doc, "css", &format!("a{}", "🎨".repeat(200)), LATER);
    assert_eq!(doc.export.file, format!("a{}", "🎨".repeat(127)));
    assert!(validate(&doc));
    assert_eq!(clip("ab🎨", 3), "ab", "a character is never split");
}

#[test]
fn export_notes_are_remembered() {
    let mut doc = theme("warm");
    ops::note_export(&mut doc, "tokens", "warm.tokens.json", LATER);
    assert_eq!(doc.export.standard, TOKENS_STANDARD);
    ops::note_export(&mut doc, "css", "warm\u{0}.css", LATER);
    assert_eq!(
        (
            doc.export.format.as_str(),
            doc.export.file.as_str(),
            doc.export.standard.as_str()
        ),
        ("css", "warm.css", "")
    );
    assert!(ops::rename(&mut doc, "   ", LATER).is_err());
    ops::rename(&mut doc, "  دافئ  ", LATER).unwrap();
    assert_eq!(doc.name, "دافئ");
}

// Storage.

#[test]
fn a_document_reads_back_exactly() {
    for mut doc in all() {
        ops::repair_all(&mut doc, None, LATER).unwrap();
        ops::assign(&mut doc, "primary", "p2", LATER).unwrap();
        let text = serde_json::to_string(&doc).unwrap();
        let back = migrate(serde_json::from_str(&text).unwrap()).unwrap();
        assert_eq!(back, doc, "{}", doc.name);
    }
}

#[test]
fn reading_fills_in_what_is_missing_and_keeps_what_it_does_not_know() {
    let doc = theme("warm");
    let mut v = serde_json::to_value(&doc).unwrap();
    let o = v.as_object_mut().unwrap();
    for key in ["findings", "changes", "export", "assignments"] {
        o.remove(key);
    }
    o.insert("future".into(), json!({"kept": true}));
    v["modes"]["light"]["primary"]["note"] = json!("also kept");
    v["primitives"][0]["oklch"] = json!([0.1, 0.1, 0.1]);
    let back = migrate(v).unwrap();
    assert_eq!(back.findings, doc.findings, "findings are worked out again");
    assert_eq!(back.extra["future"], json!({"kept": true}));
    assert_eq!(
        back.token("light", "primary").unwrap().extra["note"],
        json!("also kept")
    );
    let again = serde_json::to_value(&back).unwrap();
    assert_eq!(again["future"], json!({"kept": true}));
    assert_eq!(
        again["modes"]["light"]["primary"]["note"],
        json!("also kept")
    );
}

#[test]
fn a_newer_or_damaged_document_is_refused() {
    let doc = theme("warm");
    let v = serde_json::to_value(&doc).unwrap();
    let mut newer = v.clone();
    newer["schema"] = json!(SCHEMA + 1);
    newer["modes"] = json!("a shape this version does not know");
    assert_eq!(migrate(newer), Err(Unreadable::Newer));
    let mut none = v.clone();
    none.as_object_mut().unwrap().remove("schema");
    assert_eq!(migrate(none), Err(Unreadable::Invalid));
    assert_eq!(migrate(json!("theme")), Err(Unreadable::Invalid));
    let broken = |path: &str, value: Value| {
        let mut d = v.clone();
        *d.pointer_mut(path).unwrap() = value;
        migrate(d)
    };
    assert_eq!(
        broken("/modes/light/primary/hex", json!("red")),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/modes/light/primary/source", json!("p99")),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/modes/light/primary/origin", json!("magic")),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/primitives/1/id", json!("p1")),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/primitives/0/tone", json!("loud")),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/primitives/0/percent", json!(120)),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/source/natural", json!("dim")),
        Err(Unreadable::Invalid)
    );
    assert_eq!(broken("/name", json!("  ")), Err(Unreadable::Invalid));
    assert_eq!(broken("/id", json!("has space")), Err(Unreadable::Invalid));
    assert_eq!(
        broken("/assignments", json!({"surface": "p1"})),
        Err(Unreadable::Invalid)
    );
    assert_eq!(
        broken("/assignments", json!({"primary": "p9"})),
        Err(Unreadable::Invalid)
    );
    let mut d = v.clone();
    d["modes"]["light"].as_object_mut().unwrap().remove("focus");
    assert_eq!(migrate(d), Err(Unreadable::Invalid));
    let mut d = v.clone();
    d["modes"]["sepia"] = d["modes"]["light"].clone();
    assert_eq!(migrate(d), Err(Unreadable::Invalid));
    let change = |c: Value| {
        let mut d = v.clone();
        d["changes"] = json!([c]);
        migrate(d)
    };
    let edit = json!({"id": "c1", "kind": "edit", "mode": "light", "role": "primary", "before": "#000000", "after": "#FFFFFF"});
    assert!(change(edit.clone()).is_ok());
    let mut bad = edit.clone();
    bad["mode"] = json!("");
    assert_eq!(
        change(bad),
        Err(Unreadable::Invalid),
        "only an assignment covers every mode"
    );
    let mut bad = edit.clone();
    bad["follows"] =
        json!([{"mode": "light", "role": "shadow", "before": "#000000", "after": "#FFFFFF"}]);
    assert_eq!(change(bad), Err(Unreadable::Invalid));
    let assign = json!({"id": "c1", "kind": "assign", "mode": "", "role": "primary", "before": "", "after": "p2"});
    assert!(change(assign).is_ok());
}

/// Where two JSON documents first differ, if they do. Numbers may differ in their last digits and
/// nothing else may: cube roots, powers and arctangents come from each system's math library, which
/// is not exact to the last bit, so Windows writes some floats a digit apart from Linux and macOS.
/// A hex code, a level, a rule or a decision that differs is a difference.
fn first_difference(a: &serde_json::Value, b: &serde_json::Value, at: &str) -> Option<String> {
    use serde_json::Value;
    let short = |v: &Value| v.to_string().chars().take(60).collect::<String>();
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            ((x - y).abs() > 1e-9 * x.abs().max(y.abs()).max(1.))
                .then(|| format!("{at} ({x} against {y})"))
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(i, (x, y))| first_difference(x, y, &format!("{at}[{i}]"))),
        (Value::Object(x), Value::Object(y)) => x
            .keys()
            .chain(y.keys().filter(|k| !x.contains_key(*k)))
            .find_map(|k| match (x.get(k), y.get(k)) {
                (Some(v), Some(w)) => first_difference(v, w, &format!("{at}.{k}")),
                _ => Some(format!("{at}.{k} (present on one side only)")),
            }),
        _ => (a != b).then(|| format!("{at} ({} against {})", short(a), short(b))),
    }
}

#[test]
fn the_fixture_comparison_forgives_float_noise_and_nothing_else() {
    let base = json!({"hex": "#3A5F8B", "ratio": 4.5, "steps": [0.25, 0.5], "locked": false});
    let noise = json!({"hex": "#3A5F8B", "ratio": 4.5 * (1. + 4. * f64::EPSILON), "steps": [0.25, 0.5], "locked": false});
    assert_eq!(first_difference(&base, &noise, "$"), None);
    for (changed, at) in [
        (
            json!({"hex": "#3A5F8C", "ratio": 4.5, "steps": [0.25, 0.5], "locked": false}),
            "$.hex",
        ),
        (
            json!({"hex": "#3A5F8B", "ratio": 4.49, "steps": [0.25, 0.5], "locked": false}),
            "$.ratio",
        ),
        (
            json!({"hex": "#3A5F8B", "ratio": 4.5, "steps": [0.25], "locked": false}),
            "$.steps",
        ),
        (
            json!({"hex": "#3A5F8B", "ratio": 4.5, "steps": [0.25, 0.5], "locked": true}),
            "$.locked",
        ),
        (
            json!({"hex": "#3A5F8B", "ratio": 4.5, "steps": [0.25, 0.5]}),
            "$.locked",
        ),
        (
            json!({"hex": "#3A5F8B", "ratio": 4.5, "steps": [0.25, 0.5], "locked": false, "new": 1}),
            "$.new",
        ),
    ] {
        let found = first_difference(&base, &changed, "$").unwrap_or_default();
        assert!(found.starts_with(at), "{found} should name {at}");
    }
}

/// The interface's tests read this same document (ui/src/lib/forge.test.ts), so both sides agree
/// on its shape: a repair, a color set by hand and then reverted, a muted text that fails on the
/// page, and a locked color. After a deliberate change to what Rust makes, write it again with
/// PICKERHUB_UPDATE_FIXTURES=1.
#[test]
fn the_interface_fixture_is_what_rust_makes() {
    let mut doc = theme("warm");
    let first = finding(&doc, "light", "primary/background").suggestions[0]
        .after
        .clone();
    ops::repair(&mut doc, "light", "primary/background", &first, LATER).unwrap();
    ops::set_value(&mut doc, "light", "accent", "#2E7D6B", LATER).unwrap();
    ops::set_value(&mut doc, "light", "muted", "#B5AA9C", LATER).unwrap();
    ops::revert(&mut doc, "c2", LATER).unwrap();
    ops::lock(&mut doc, "dark", "danger", true, LATER).unwrap();
    assert!(!finding(&doc, "light", "muted/background").passes);
    let made = serde_json::to_string_pretty(&doc).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/theme.json");
    if std::env::var_os("PICKERHUB_UPDATE_FIXTURES").is_some() {
        std::fs::write(path, &made).unwrap();
    }
    let kept = std::fs::read_to_string(path).unwrap();
    let written: serde_json::Value = serde_json::from_str(&kept).unwrap();
    if let Some(at) = first_difference(&written, &serde_json::to_value(&doc).unwrap(), "$") {
        panic!(
            "tests/fixtures/theme.json is out of date at {at}: run again with PICKERHUB_UPDATE_FIXTURES=1"
        );
    }
    // Read back, the change log is the one written.
    let read = migrate(serde_json::from_str(&kept).unwrap()).unwrap();
    let changes = serde_json::to_value(&read.changes).unwrap();
    assert_eq!(
        first_difference(&changes, &written["changes"], "$.changes"),
        None
    );
}

/// A small deterministic generator for the test below: xorshift64.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.below(list.len())]
    }
    fn hex(&mut self) -> String {
        format!("#{:06X}", self.next() & 0xFF_FFFF)
    }
}

/// Long runs of every operation, in any order and with any arguments the interface could send.
/// Nothing panics; a refused operation leaves the theme as it was; every theme an operation leaves
/// is valid, reads back exactly, and has findings that match its colors; and only unlocking lets
/// a locked color change.
#[test]
fn any_sequence_of_operations_leaves_a_valid_theme() {
    let names = ["Sunset", "  ", "غروب", "🎨🎨", &"x".repeat(101)];
    // Successes and refusals of each kind of operation, so the run shows it covered them all.
    let mut tally: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (fixture, list) in fixtures() {
        for seed in [
            0x9E37_79B9_7F4A_7C15_u64,
            0xD1B5_4A32_D192_ED03,
            0x2545_F491_4F6C_DD1D,
        ] {
            let mut dice = Dice(seed ^ fixture.len() as u64);
            let mut doc = ops::create("t1", fixture, NOW, source(), &list).unwrap();
            for step in 0..160 {
                let before = doc.clone();
                let mode = dice.pick(&MODES);
                let role = dice.pick(&ROLES);
                let prims: Vec<String> = doc.primitives.iter().map(|p| p.id.clone()).collect();
                let roll = dice.below(100);
                let what;
                let result = if roll < 20 {
                    let hex = dice.hex();
                    what = format!("set {mode} {role} {hex}");
                    ops::set_value(&mut doc, mode, role, &hex, LATER)
                } else if roll < 30 {
                    let role = dice.pick(&ASSIGNABLE);
                    let n = dice.below(prims.len() + 1);
                    let to = prims.get(n).cloned().unwrap_or_default();
                    what = format!("assign {role} {to:?}");
                    ops::assign(&mut doc, role, &to, LATER)
                } else if roll < 40 {
                    let value = dice.below(2) == 0;
                    what = format!("lock {mode} {role} {value}");
                    ops::lock(&mut doc, mode, role, value, LATER)
                } else if roll < 48 {
                    what = format!("reset {mode} {role}");
                    ops::reset(&mut doc, mode, role, LATER)
                } else if roll < 64 {
                    let offers: Vec<(String, String, String)> = doc
                        .findings
                        .iter()
                        .flat_map(|f| {
                            f.suggestions
                                .iter()
                                .map(|s| (f.mode.clone(), f.pair.clone(), s.after.clone()))
                        })
                        .collect();
                    let (m, p, hex) = match offers.get(dice.below(offers.len())) {
                        Some(o) if dice.below(5) > 0 => o.clone(),
                        _ => (
                            mode.to_string(),
                            PAIRS[dice.below(PAIRS.len())].id(),
                            dice.hex(),
                        ),
                    };
                    what = format!("repair {m} {p} {hex}");
                    ops::repair(&mut doc, &m, &p, &hex, LATER)
                } else if roll < 72 {
                    let which = [None, Some("light"), Some("dark")][dice.below(3)];
                    what = format!("repair all {which:?}");
                    ops::repair_all(&mut doc, which, LATER).map(|_| ())
                } else if roll < 90 {
                    let n = dice.below(doc.changes.len() + 1);
                    let id = doc
                        .changes
                        .get(n)
                        .map_or("c999".to_string(), |c| c.id.clone());
                    what = format!("revert {id}");
                    ops::revert(&mut doc, &id, LATER)
                } else if roll < 95 {
                    let name = names[dice.below(names.len())];
                    what = format!("rename {name:?}");
                    ops::rename(&mut doc, name, LATER)
                } else {
                    let format = dice.pick(&["css", "tokens", "tailwind"]);
                    what = format!("note export {format}");
                    ops::note_export(&mut doc, format, "theme.css", LATER);
                    Ok(())
                };
                let at = format!("{fixture}, seed {seed:x}, step {step}: {what}");
                let kind = what.split(' ').next().unwrap_or_default().to_string();
                let count = tally.entry(kind).or_default();
                if result.is_ok() {
                    count.0 += 1
                } else {
                    count.1 += 1
                }
                match result {
                    Err(e) => {
                        assert!(
                            [
                                "invalid_theme",
                                "role_locked",
                                "changed_since",
                                "repair_stale",
                                "invalid_name"
                            ]
                            .contains(&e.code),
                            "{at}: unexpected refusal {e}"
                        );
                        assert_eq!(doc, before, "{at}: a refusal changed the theme");
                    }
                    Ok(()) => {
                        assert!(validate(&doc), "{at}: the theme is no longer valid");
                        let back = migrate(serde_json::to_value(&doc).unwrap()).unwrap();
                        assert_eq!(back, doc, "{at}: the theme does not read back exactly");
                        let mut fresh = doc.clone();
                        contrast::refresh(&mut fresh);
                        assert_eq!(fresh.findings, doc.findings, "{at}: stale findings");
                        assert!(doc.changes.len() <= MAX_CHANGES, "{at}");
                        if !what.starts_with("lock") {
                            for m in MODES {
                                for r in ROLES {
                                    let (a, b) =
                                        (before.token(m, r).unwrap(), doc.token(m, r).unwrap());
                                    assert!(
                                        !a.locked || a.hex == b.hex,
                                        "{at}: locked {m} {r} moved from {} to {}",
                                        a.hex,
                                        b.hex
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("operations (succeeded, refused): {tally:?}");
    for kind in [
        "set", "assign", "lock", "reset", "repair", "revert", "rename", "note",
    ] {
        assert!(
            tally.get(kind).is_some_and(|c| c.0 > 0),
            "no {kind} ever succeeded: {tally:?}"
        );
    }
    assert!(
        tally["repair"].1 > 0 && tally["revert"].1 > 0,
        "refusals were never tried: {tally:?}"
    );
}
