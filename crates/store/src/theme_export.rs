//! Theme Forge exports: CSS custom properties, Tailwind v4, and Design Tokens (DTCG, Color Module
//! 2025.10), in that order of priority.
//!
//! Every format carries the whole system: the primitives (the image's colors and their shades,
//! 50 to 950) and the roles in each mode chosen for export, light first, then dark, as the semantic
//! exports in [`crate::export`] write them. Each opens with the theme's WCAG 2 contrast in a comment
//! (or `$description`), naming any pair still short of its target, so a file never claims more
//! than the theme delivers.
//!
//! Names are kebab-case: `--color-on-primary`, `--color-red-500`. In Tailwind a primitive's scale
//! uses its family name, so it replaces Tailwind's default scale of the same name; the header says
//! so.
use crate::error::StoreError;
use crate::export::dtcg_color;
use crate::type_export;
use pickerhub::color::TONE_STEPS;
use pickerhub::forge::{MODES, ROLES, ThemeDocument};
use serde_json::{Value, json};

pub const THEME_FORMATS: [&str; 5] = ["css", "tailwind", "tokens", "flutter", "pubspec"];

fn no_modes() -> StoreError {
    StoreError::invalid("no_modes", "اختر وضعاً واحداً على الأقل للتصدير.")
}
fn bad_format() -> StoreError {
    StoreError::invalid("invalid_format", "صيغة التصدير غير معروفة.")
}

/// The modes to export, in the theme's own order. Unknown modes and repeats are refused rather
/// than dropped, so a request never quietly exports less than it asked for.
fn chosen<'a>(doc: &'a ThemeDocument, modes: &[String]) -> Result<Vec<&'a str>, StoreError> {
    if modes.is_empty()
        || modes.iter().any(|m| !MODES.contains(&m.as_str()))
        || (1..modes.len()).any(|i| modes[..i].contains(&modes[i]))
    {
        return Err(no_modes());
    }
    Ok(MODES
        .iter()
        .filter(|m| modes.iter().any(|x| x == *m) && doc.modes.contains_key(**m))
        .copied()
        .collect())
}

/// The theme in one of [`THEME_FORMATS`].
pub fn render(doc: &ThemeDocument, format: &str, modes: &[String]) -> Result<String, StoreError> {
    // Flutter's formats carry the theme's fonts alone, which have no modes.
    if matches!(format, "flutter" | "pubspec") {
        return type_export::render(&doc.typography, format);
    }
    let modes = chosen(doc, modes)?;
    // The fonts follow the colors, in a part of their own; without any, nothing is added.
    let fonts = || match doc.typography.is_empty() {
        true => Ok(String::new()),
        false => type_export::render(&doc.typography, format).map(|text| format!("\n{text}")),
    };
    match format {
        "css" => Ok(css(doc, &modes) + &fonts()?),
        "tailwind" => Ok(tailwind(doc, &modes) + &fonts()?),
        "tokens" => Ok(tokens(doc, &modes)),
        _ => Err(bad_format()),
    }
}

/// A file name for the export, without characters the file systems refuse.
pub fn file_name(doc: &ThemeDocument, format: &str) -> String {
    let name: String = doc
        .name
        .chars()
        .map(|c| {
            if "\\/:*?\"<>|".contains(c) || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    let ext = match format {
        "tailwind" => "tailwind.css",
        "tokens" => "tokens.json",
        "flutter" => "dart",
        "pubspec" => "pubspec.yaml",
        _ => "css",
    };
    format!("{}.{ext}", name.trim())
}

/// `onPrimary` → `on-primary`.
pub fn kebab(role: &str) -> String {
    let mut out = String::new();
    for c in role.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
/// A primitive's name as an identifier: lowercase letters, digits and single hyphens.
fn slug(token: &str) -> String {
    let mut out = String::new();
    for c in token.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-');
    if out.is_empty() {
        "color".into()
    } else {
        out.into()
    }
}
/// Text inside a CSS comment: one line, and never the comment's end.
fn in_comment(s: &str) -> String {
    s.replace(['\r', '\n'], " ").replace("*/", "* /")
}
/// A ratio as WCAG reads it: cut to two places, never rounded up to a pass.
fn shown(ratio: f64) -> String {
    format!("{:.2}", (ratio * 100.).floor() / 100.)
}

/// What the file is, then the contrast of each mode in it.
fn summary(doc: &ThemeDocument, modes: &[&str]) -> Vec<String> {
    let mut lines = vec![format!(
        "{}: a color system made with PickerHub Theme Forge{}.",
        doc.name,
        if doc.source.label.is_empty() {
            String::new()
        } else {
            format!(" from {}", doc.source.label)
        }
    )];
    for mode in modes {
        let findings: Vec<_> = doc.findings.iter().filter(|f| f.mode == *mode).collect();
        let failing: Vec<String> = findings
            .iter()
            .filter(|f| !f.passes)
            .map(|f| {
                format!(
                    "{} on {} {}:1 (needs {}:1)",
                    kebab(&f.foreground),
                    kebab(&f.background),
                    shown(f.ratio),
                    f.target
                )
            })
            .collect();
        lines.push(if failing.is_empty() {
            format!(
                "WCAG 2 contrast, {mode}: all {} pairs pass.",
                findings.len()
            )
        } else {
            format!(
                "WCAG 2 contrast, {mode}: {} of {} pairs pass. Below target: {}.",
                findings.len() - failing.len(),
                findings.len(),
                failing.join(", ")
            )
        });
    }
    lines
}

/// Every primitive and its shades, as (name, hex) pairs.
fn primitive_vars(doc: &ThemeDocument) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for p in &doc.primitives {
        let name = slug(&p.token);
        out.push((name.clone(), p.hex.clone()));
        for ((step, _), hex) in TONE_STEPS.iter().zip(&p.ramp) {
            out.push((format!("{name}-{step}"), hex.clone()));
        }
    }
    out
}
fn role_vars(doc: &ThemeDocument, mode: &str) -> Vec<(String, String)> {
    ROLES
        .iter()
        .filter_map(|r| Some((kebab(r), doc.token(mode, r)?.hex.clone())))
        .collect()
}
fn declarations(vars: &[(String, String)], indent: &str) -> String {
    vars.iter()
        .map(|(name, hex)| format!("{indent}--color-{name}: {hex};\n"))
        .collect()
}
fn comment(lines: &[String]) -> String {
    let body: Vec<String> = lines.iter().map(|l| in_comment(l)).collect();
    format!("/* {} */\n", body.join("\n   "))
}
/// The selector for a mode: the first is also the page's default, and with both modes the dark
/// one follows the system setting unless the page asks for light.
fn selector(mode: &str, first: bool) -> String {
    if first {
        format!(":root, [data-theme=\"{mode}\"]")
    } else {
        format!("[data-theme=\"{mode}\"]")
    }
}
fn follows_system(modes: &[&str]) -> bool {
    modes.first() == Some(&"light") && modes.contains(&"dark")
}

pub fn css(doc: &ThemeDocument, modes: &[&str]) -> String {
    let mut lines = summary(doc, modes);
    let of = match doc.source.kind.as_str() {
        "palette" => "palette",
        _ => "image",
    };
    lines.insert(
        1,
        format!(
            "Primitives are the {of}'s colors and their shades; roles point at a color in each mode."
        ),
    );
    let mut out = comment(&lines);
    out += &format!(":root {{\n{}}}\n", declarations(&primitive_vars(doc), "  "));
    for (i, mode) in modes.iter().enumerate() {
        out += &format!(
            "\n{} {{\n  color-scheme: {mode};\n{}}}\n",
            selector(mode, i == 0),
            declarations(&role_vars(doc, mode), "  ")
        );
    }
    if follows_system(modes) {
        out += &format!(
            "\n@media (prefers-color-scheme: dark) {{\n  :root:not([data-theme=\"light\"]) {{\n    color-scheme: dark;\n{}  }}\n}}\n",
            declarations(&role_vars(doc, "dark"), "    ")
        );
    }
    out
}

/// `@theme` holds the primitives and the first mode's roles, so Tailwind makes utilities for all
/// of them (`bg-primary`, `text-on-primary`, `border-red-200`). The other mode overrides the role
/// variables in the base layer, which comes after the theme layer.
pub fn tailwind(doc: &ThemeDocument, modes: &[&str]) -> String {
    let mut lines = summary(doc, modes);
    lines.insert(
        1,
        "Paste after @import \"tailwindcss\". Each primitive's scale uses its family name and \
         replaces Tailwind's default scale of that name."
            .into(),
    );
    let mut out = comment(&lines);
    let first = modes[0];
    out += &format!(
        "@theme {{\n{}\n{}}}\n",
        declarations(&primitive_vars(doc), "  "),
        declarations(&role_vars(doc, first), "  ")
    );
    out += &format!(
        "\n@layer base {{\n  {} {{\n    color-scheme: {first};\n  }}\n",
        selector(first, true)
    );
    for mode in &modes[1..] {
        out += &format!(
            "\n  {} {{\n    color-scheme: {mode};\n{}  }}\n",
            selector(mode, false),
            declarations(&role_vars(doc, mode), "    ")
        );
    }
    if follows_system(modes) {
        out += &format!(
            "\n  @media (prefers-color-scheme: dark) {{\n    :root:not([data-theme=\"light\"]) {{\n      color-scheme: dark;\n{}    }}\n  }}\n",
            declarations(&role_vars(doc, "dark"), "      ")
        );
    }
    out + "}\n"
}

/// JSON objects in the order given (serde_json's map sorts its keys), printed as
/// `to_string_pretty` prints.
enum Node {
    Group(Vec<(String, Node)>),
    Leaf(Value),
}
fn print(node: &Node, depth: usize) -> String {
    match node {
        Node::Leaf(v) => serde_json::to_string_pretty(v)
            .expect("a token serializes")
            .replace('\n', &format!("\n{}", "  ".repeat(depth))),
        Node::Group(entries) => {
            let pad = "  ".repeat(depth + 1);
            let body: Vec<String> = entries
                .iter()
                .map(|(k, v)| format!("{pad}{}: {}", Value::from(k.as_str()), print(v, depth + 1)))
                .collect();
            format!("{{\n{}\n{}}}", body.join(",\n"), "  ".repeat(depth))
        }
    }
}
fn color_token(hex: &str) -> Node {
    Node::Leaf(json!({"$type": "color", "$value": dtcg_color(hex)}))
}

/// Primitives under `primitive` (each with its `source` color and shades), then one group per
/// mode. A role that is a primitive exactly is an alias to it (`{primitive.red.source}`), so the
/// file keeps the system's links; every other role is its own value.
pub fn tokens(doc: &ThemeDocument, modes: &[&str]) -> String {
    let mut primitives = Vec::new();
    for p in &doc.primitives {
        let mut group = vec![("source".to_string(), color_token(&p.hex))];
        for ((step, _), hex) in TONE_STEPS.iter().zip(&p.ramp) {
            group.push((step.to_string(), color_token(hex)));
        }
        primitives.push((slug(&p.token), Node::Group(group)));
    }
    let mut root = vec![
        (
            "$description".to_string(),
            Node::Leaf(Value::from(summary(doc, modes).join(" "))),
        ),
        ("primitive".to_string(), Node::Group(primitives)),
    ];
    for mode in modes {
        let roles = ROLES
            .iter()
            .filter_map(|r| {
                let t = doc.token(mode, r)?;
                let alias = (t.origin == "source")
                    .then(|| doc.primitive(&t.source))
                    .flatten()
                    .filter(|p| p.hex == t.hex);
                let node = match alias {
                    Some(p) => Node::Leaf(json!({
                        "$type": "color",
                        "$value": format!("{{primitive.{}.source}}", slug(&p.token)),
                    })),
                    None => color_token(&t.hex),
                };
                Some((kebab(r), node))
            })
            .collect();
        root.push((mode.to_string(), Node::Group(roles)));
    }
    if !doc.typography.is_empty() {
        let group = type_export::token_group(&doc.typography);
        root.push(("typography".to_string(), Node::Leaf(group)));
    }
    print(&Node::Group(root), 0) + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use pickerhub::forge::{self, rules::SourceColor};

    fn doc() -> ThemeDocument {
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
            label: "sunset */ .png".into(),
            ..Default::default()
        };
        forge::ops::create("t1", "Sunset", "2026-12-06T10:00:00Z", source, &colors).unwrap()
    }
    fn both() -> Vec<String> {
        vec!["light".into(), "dark".into()]
    }

    #[test]
    fn css_has_primitives_then_light_then_dark_and_follows_the_system() {
        let d = doc();
        let css = render(&d, "css", &both()).unwrap();
        assert!(css.starts_with(
            "/* Sunset: a color system made with PickerHub Theme Forge from sunset * / .png.\n"
        ));
        assert!(css.contains(":root {\n  --color-neutral: #F3EBDD;\n  --color-neutral-50: "));
        assert!(css.contains("  --color-red-950: "));
        let light = css.find(":root, [data-theme=\"light\"] {\n  color-scheme: light;\n  --color-background: #F3EBDD;").unwrap();
        let dark = css
            .find("[data-theme=\"dark\"] {\n  color-scheme: dark;\n  --color-background: #2B211C;")
            .unwrap();
        let media = css.find("@media (prefers-color-scheme: dark) {\n  :root:not([data-theme=\"light\"]) {\n    color-scheme: dark;\n    --color-background: #2B211C;").unwrap();
        assert!(light < dark && dark < media);
        assert!(css.contains("  --color-on-primary: #000000;\n"));
        // The light primary is the image's own terracotta, still short of 4.5:1, and the file says so.
        assert!(css.contains("WCAG 2 contrast, light: 12 of 14 pairs pass. Below target: primary on background 3.67:1 (needs 4.5:1), primary on surface 3.95:1 (needs 4.5:1)."));
        assert!(css.contains("WCAG 2 contrast, dark: all 14 pairs pass."));
        assert_eq!(
            css.matches("*/").count(),
            1,
            "the label cannot end the comment"
        );
        // Every role is declared once per mode block.
        assert_eq!(css.matches("--color-focus:").count(), 3);
    }

    #[test]
    fn one_mode_is_the_page_default_with_no_system_switch() {
        let d = doc();
        let css = render(&d, "css", &["dark".into()]).unwrap();
        assert!(css.contains(":root, [data-theme=\"dark\"] {\n  color-scheme: dark;"));
        assert!(!css.contains("prefers-color-scheme"));
        assert!(!css.contains("WCAG 2 contrast, light"));
        assert_eq!(render(&d, "css", &[]).unwrap_err().code(), "no_modes");
        assert_eq!(
            render(&d, "css", &["sepia".into()]).unwrap_err().code(),
            "no_modes"
        );
        assert_eq!(
            render(&d, "css", &["dark".into(), "dark".into()])
                .unwrap_err()
                .code(),
            "no_modes"
        );
        assert_eq!(
            render(&d, "scss", &both()).unwrap_err().code(),
            "invalid_format"
        );
        // Order follows the theme, not the request.
        let reversed = render(&d, "css", &["dark".into(), "light".into()]).unwrap();
        assert_eq!(reversed, render(&d, "css", &both()).unwrap());
    }

    #[test]
    fn tailwind_puts_utilities_in_the_theme_and_dark_in_the_base_layer() {
        let d = doc();
        let tw = render(&d, "tailwind", &both()).unwrap();
        assert!(tw.contains("@theme {\n  --color-neutral: #F3EBDD;\n"));
        let theme_end = tw.find("\n}\n").unwrap();
        assert!(tw[..theme_end].contains("  --color-background: #F3EBDD;\n"));
        assert!(tw[..theme_end].contains("  --color-on-primary: #000000;"));
        assert!(tw.contains(
            "@layer base {\n  :root, [data-theme=\"light\"] {\n    color-scheme: light;\n  }\n"
        ));
        assert!(tw.contains("\n  [data-theme=\"dark\"] {\n    color-scheme: dark;\n    --color-background: #2B211C;\n"));
        assert!(tw.contains("  @media (prefers-color-scheme: dark) {\n    :root:not([data-theme=\"light\"]) {\n      color-scheme: dark;\n      --color-background: #2B211C;\n"));
        assert!(tw.trim_end().ends_with('}'));
        assert_eq!(tw.matches('{').count(), tw.matches('}').count());
        assert!(tw.contains("replaces Tailwind's default scale"));
    }

    #[test]
    fn tokens_link_roles_to_primitives_and_read_back_as_a_palette() {
        let d = doc();
        let text = render(&d, "tokens", &both()).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["primitive"]["red"]["source"]["$value"]["hex"], "#c8553d");
        assert_eq!(v["primitive"]["red"]["500"]["$type"], "color");
        assert_eq!(
            v["light"]["background"]["$value"],
            "{primitive.neutral.source}"
        );
        assert_eq!(v["light"]["primary"]["$value"], "{primitive.red.source}");
        assert_eq!(v["light"]["surface"]["$value"]["colorSpace"], "srgb");
        assert_eq!(v["dark"]["on-primary"]["$type"], "color");
        assert!(
            v["$description"]
                .as_str()
                .unwrap()
                .contains("12 of 14 pairs pass")
        );
        // Written in order: description, primitives, light, dark; shades 50 to 950.
        let at = |s: &str| text.find(s).unwrap();
        assert!(
            at("\"$description\"") < at("\"primitive\"")
                && at("\"primitive\"") < at("\"light\"")
                && at("\"light\"") < at("\"dark\"")
        );
        assert!(at("\"50\"") < at("\"500\"") && at("\"500\"") < at("\"950\""));
        // The palette importer follows the aliases.
        let p = crate::import::import_file("Sunset.tokens.json", text.as_bytes())
            .unwrap()
            .palette;
        let find = |name: &str| {
            p.colors
                .iter()
                .find(|c| c.name == name)
                .map(|c| c.hex.as_str())
        };
        assert_eq!(find("light-background"), Some("#F3EBDD"));
        assert_eq!(find("light-primary"), Some("#C8553D"));
        assert_eq!(find("primitive-red-source"), Some("#C8553D"));
    }

    #[test]
    fn a_repaired_role_is_its_own_value_and_the_summary_updates() {
        let mut d = doc();
        forge::ops::repair_all(&mut d, None, "2026-12-06T10:01:00Z").unwrap();
        let text = render(&d, "tokens", &both()).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["light"]["primary"]["$value"]["colorSpace"], "srgb");
        let css = render(&d, "css", &both()).unwrap();
        assert!(css.contains("WCAG 2 contrast, light: all 14 pairs pass."));
    }

    #[test]
    fn names_are_safe_for_files_and_identifiers() {
        let mut d = doc();
        d.name = "Sun/set: \"warm\"".into();
        assert_eq!(file_name(&d, "css"), "Sun-set- -warm-.css");
        assert_eq!(file_name(&d, "tailwind"), "Sun-set- -warm-.tailwind.css");
        assert_eq!(file_name(&d, "tokens"), "Sun-set- -warm-.tokens.json");
        assert_eq!(kebab("onPrimary"), "on-primary");
        assert_eq!(slug("Blue 2!"), "blue-2");
        assert_eq!(slug("--"), "color");
        assert_eq!(shown(4.4999), "4.49");
    }
}
