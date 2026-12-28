//! Fonts written out for developers: CSS, Tailwind v4, Design Tokens and Flutter, for a theme's
//! typography or for one face found in Font Finder. Everything a file says is escaped for its own
//! language here, so what is previewed, copied and saved is the same text.
//!
//! No export links to a font on the web, names a path on this device or carries a font. A file name
//! is given only for a font of the reviewed open catalog, whose real name is known; for any other the
//! text says that the developer has to supply it. Sizes are left out: a picture does not tell them.
use crate::error::StoreError;
use pickerhub::forge::typography::{SCRIPTS, TEXT_ROLES, ThemeFont, Typography};
use serde_json::{Map, Value, json};

pub const TYPE_FORMATS: [&str; 5] = ["css", "tailwind", "tokens", "flutter", "pubspec"];
/// Axes CSS sets through properties of their own.
const OWN_PROPERTY: [&str; 2] = ["wght", "wdth"];

fn entries(typography: &Typography) -> Vec<(&'static str, &'static str, &ThemeFont)> {
    let mut out = Vec::new();
    for role in TEXT_ROLES {
        for script in SCRIPTS {
            if let Some(font) = typography.get(role).and_then(|r| r.get(script)) {
                out.push((role, script, font));
            }
        }
    }
    out
}
fn number(v: f64) -> String {
    let v = (v * 100.).round() / 100.;
    format!("{v}")
}

/// A CSS string: quotes and backslashes escaped, anything unprintable by its code point.
pub fn css_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out += &format!("\\{:x} ", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}
/// A Dart string in single quotes, where `$` would start an interpolation.
pub fn dart_string(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\'' | '\\' | '$' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out += &format!("\\u{{{:x}}}", c as u32),
            c => out.push(c),
        }
    }
    out + "'"
}
/// A YAML string in double quotes, which reads JSON's escapes.
pub fn yaml_string(s: &str) -> String {
    Value::from(s).to_string()
}
/// Text inside a comment of any of these languages: one line, and never a comment's end.
fn note(s: &str) -> String {
    s.replace(|c: char| c.is_control(), " ")
        .replace("*/", "* /")
        .replace("/*", "/ *")
}
fn url(file: &str) -> String {
    let mut out = String::new();
    for b in file.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
            out.push(b as char);
        } else {
            out += &format!("%{b:02X}");
        }
    }
    out
}

/// The family, then the other script's, so one line can mix both, then the generic family.
fn stack(typography: &Typography, role: &str, script: &str, font: &ThemeFont) -> Vec<String> {
    let mut names = vec![font.family.clone()];
    let other = SCRIPTS.iter().find(|s| **s != script);
    if let Some(partner) = other.and_then(|s| typography.get(role)?.get(*s))
        && partner.family != font.family
    {
        names.push(partner.family.clone());
    }
    names
}
fn css_stack(names: &[String], generic: &str) -> String {
    let mut out: Vec<String> = names.iter().map(|n| css_string(n)).collect();
    out.push(generic.to_string());
    out.join(", ")
}
fn variation(font: &ThemeFont) -> String {
    let parts: Vec<String> = font
        .axes
        .iter()
        .filter(|(tag, _)| !OWN_PROPERTY.contains(&tag.as_str()))
        .map(|(tag, v)| format!("{} {}", css_string(tag), number(*v)))
        .collect();
    parts.join(", ")
}
/// The CSS values of a font, by the ending of the variable that holds each.
fn css_values(
    typography: &Typography,
    role: &str,
    script: &str,
    font: &ThemeFont,
) -> Vec<(&'static str, String)> {
    let names = stack(typography, role, script, font);
    let mut out = vec![
        ("", css_stack(&names, &font.generic)),
        ("-weight", number(font.weight.round())),
        (
            "-style",
            if font.italic { "italic" } else { "normal" }.into(),
        ),
    ];
    if let Some(width) = font.axes.get("wdth") {
        out.push(("-stretch", format!("{}%", number(*width))));
    }
    let variation = variation(font);
    if !variation.is_empty() {
        out.push(("-variation", variation));
    }
    out
}

/// One face of each distinct file, and the fonts whose file the developer has to supply.
fn files(typography: &Typography) -> (Vec<&ThemeFont>, Vec<&ThemeFont>) {
    let (mut known, mut other): (Vec<&ThemeFont>, Vec<&ThemeFont>) = Default::default();
    for (_, _, font) in entries(typography) {
        let list = if font.file.is_empty() {
            &mut other
        } else {
            &mut known
        };
        let same = |f: &&ThemeFont| {
            f.family == font.family
                && f.file == font.file
                && (!font.file.is_empty() || f.style == font.style)
        };
        if !list.iter().any(same) {
            list.push(font);
        }
    }
    (known, other)
}
fn placement(typography: &Typography, folder: &str) -> Vec<String> {
    let (known, other) = files(typography);
    let mut lines = Vec::new();
    for f in known {
        lines.push(format!(
            "{} {}: put {} in {folder} and keep its license ({}) with it.",
            f.family, f.style, f.file, f.license
        ));
    }
    for f in other {
        lines.push(format!(
            "{} {}: supply this font yourself. Its license was not verified, so no file is named here.",
            f.family, f.style
        ));
    }
    lines
}

/// `@font-face` rules for the fonts whose files are known.
fn faces(typography: &Typography) -> String {
    files(typography)
        .0
        .iter()
        .map(|f| {
            let format = if f.file.to_ascii_lowercase().ends_with(".otf") {
                "opentype"
            } else {
                "truetype"
            };
            // A variable file serves its whole range of weights; a static one only its own.
            let weight = if f.axes.contains_key("wght") {
                "1 1000".to_string()
            } else {
                number(f.weight.round())
            };
            format!(
                "@font-face {{\n  font-family: {};\n  src: url(\"fonts/{}\") format(\"{format}\");\n  font-weight: {weight};\n  font-style: {};\n  font-display: swap;\n}}\n",
                css_string(&f.family),
                url(&f.file),
                if f.italic { "italic" } else { "normal" }
            )
        })
        .collect()
}
fn comment(lines: &[String]) -> String {
    let body: Vec<String> = lines.iter().map(|l| note(l)).collect();
    format!("/* {} */\n", body.join("\n   "))
}

/// The declarations of one script, for every role that has a font in it. Without a Latin font the
/// Arabic one stands at the root, so the variables always have a value.
fn blocks(
    typography: &Typography,
    name: impl Fn(&str, &str) -> String,
    indent: &str,
) -> (String, String) {
    let (mut root, mut arabic) = (String::new(), String::new());
    for role in TEXT_ROLES {
        let Some(scripts) = typography.get(role) else {
            continue;
        };
        let write = |script: &str, font: &ThemeFont| -> String {
            css_values(typography, role, script, font)
                .iter()
                .map(|(end, value)| format!("{indent}{}: {value};\n", name(role, end)))
                .collect()
        };
        match (scripts.get("latin"), scripts.get("arabic")) {
            (Some(latin), Some(ar)) => {
                root += &write("latin", latin);
                arabic += &write("arabic", ar);
                // What only the Latin font sets must not reach the Arabic one.
                for (end, neutral) in [("-stretch", "normal"), ("-variation", "normal")] {
                    let has = |script: &str, font: &ThemeFont| {
                        css_values(typography, role, script, font)
                            .iter()
                            .any(|v| v.0 == end)
                    };
                    if has("latin", latin) && !has("arabic", ar) {
                        arabic += &format!("{indent}{}: {neutral};\n", name(role, end));
                    }
                }
            }
            (Some(one), None) => root += &write("latin", one),
            (None, Some(one)) => root += &write("arabic", one),
            (None, None) => {}
        }
    }
    (root, arabic)
}

fn css(typography: &Typography) -> String {
    let mut lines = vec!["Fonts chosen in PickerHub. Paths are relative to this file.".to_string()];
    lines.extend(placement(typography, "fonts/"));
    let mut out = comment(&lines) + &faces(typography);
    let (root, arabic) = blocks(typography, |role, end| format!("--font-{role}{end}"), "  ");
    out += &format!("\n:root {{\n{root}}}\n");
    if !arabic.is_empty() {
        out += &format!("\n:lang(ar) {{\n{arabic}}}\n");
    }
    for role in TEXT_ROLES {
        let Some(scripts) = typography.get(role) else {
            continue;
        };
        let selector = if role == "heading" {
            "h1, h2, h3, h4, h5, h6"
        } else if arabic.is_empty() {
            "body"
        } else {
            // Set again where the language changes, or a nested element would inherit the outer font.
            "body, :lang(ar), :lang(en)"
        };
        out += &format!(
            "\n{selector} {{\n  font-family: var(--font-{role});\n  font-weight: var(--font-{role}-weight);\n  font-style: var(--font-{role}-style);\n"
        );
        if scripts.values().any(|f| f.axes.contains_key("wdth")) {
            out += &format!("  font-stretch: var(--font-{role}-stretch);\n");
        }
        if scripts.values().any(|f| !variation(f).is_empty()) {
            out += &format!("  font-variation-settings: var(--font-{role}-variation);\n");
        }
        out += "}\n";
    }
    out
}

fn tailwind(typography: &Typography) -> String {
    let mut lines = vec![
        "Fonts chosen in PickerHub, for Tailwind v4. Paste after @import \"tailwindcss\"."
            .to_string(),
        "Use font-heading with font-heading-weight, and font-body with font-body-weight."
            .to_string(),
    ];
    lines.extend(placement(typography, "fonts/"));
    let mut out = comment(&lines) + &faces(typography);
    // Tailwind reads these names: a family, its variation settings, and a weight.
    let name = |role: &str, end: &str| match end {
        "-weight" => format!("--font-weight-{role}-weight"),
        "-variation" => format!("--font-{role}--font-variation-settings"),
        end => format!("--font-{role}{end}"),
    };
    let (root, arabic) = blocks(typography, name, "  ");
    out += &format!("\n@theme {{\n{root}}}\n");
    if !arabic.is_empty() {
        let inner: String = arabic.lines().map(|l| format!("  {l}\n")).collect();
        out += &format!("\n@layer base {{\n  :lang(ar) {{\n{inner}  }}\n}}\n");
    }
    out
}

/// The `typography` group of a design-token file: families and weights as standard tokens, and what
/// the standard has no type for under PickerHub's own extension.
pub fn token_group(typography: &Typography) -> Value {
    let mut roles = Map::new();
    for role in TEXT_ROLES {
        let mut scripts = Map::new();
        for (_, script, font) in entries(typography).into_iter().filter(|e| e.0 == role) {
            let mut names = stack(typography, role, script, font);
            names.push(font.generic.clone());
            let mut extension = json!({"style": font.style, "italic": font.italic});
            if !font.axes.is_empty() {
                extension["axes"] = json!(font.axes);
            }
            if !font.license.is_empty() {
                extension["license"] = json!(font.license);
                extension["file"] = json!(font.file);
            }
            scripts.insert(
                script.into(),
                json!({
                    "family": {"$type": "fontFamily", "$value": names},
                    "weight": {"$type": "fontWeight", "$value": font.weight.round() as i64},
                    "$extensions": {"org.pickerhub.font": extension},
                }),
            );
        }
        if !scripts.is_empty() {
            roles.insert(role.into(), Value::Object(scripts));
        }
    }
    Value::Object(roles)
}

fn dart_style(typography: &Typography, role: &str, script: &str, font: &ThemeFont) -> String {
    let mut lines = vec![format!("fontFamily: {}", dart_string(&font.family))];
    let fallback = &stack(typography, role, script, font)[1..];
    if !fallback.is_empty() {
        let names: Vec<String> = fallback.iter().map(|n| dart_string(n)).collect();
        lines.push(format!("fontFamilyFallback: [{}]", names.join(", ")));
    }
    let step = ((font.weight / 100.).round() as i64).clamp(1, 9) * 100;
    lines.push(format!("fontWeight: FontWeight.w{step}"));
    if font.italic {
        lines.push("fontStyle: FontStyle.italic".into());
    }
    if !font.axes.is_empty() {
        let axes: Vec<String> = font
            .axes
            .iter()
            .map(|(tag, v)| format!("FontVariation({}, {})", dart_string(tag), number(*v)))
            .collect();
        lines.push(format!("fontVariations: [{}]", axes.join(", ")));
    }
    lines.iter().map(|l| format!("    {l},\n")).collect()
}
fn flutter(typography: &Typography) -> String {
    let mut out = String::from(
        "// Fonts chosen in PickerHub. Declare their files in pubspec.yaml (the pubspec.yaml export).\n",
    );
    for line in placement(typography, "fonts/") {
        out += &format!("// {}\n", note(&line));
    }
    out += "import 'package:flutter/widgets.dart';\n\nabstract final class ThemeFonts {\n";
    let mut parts = Vec::new();
    for role in TEXT_ROLES {
        let Some(scripts) = typography.get(role) else {
            continue;
        };
        for (_, script, font) in entries(typography).into_iter().filter(|e| e.0 == role) {
            let name = if script == "arabic" {
                "Arabic"
            } else {
                "Latin"
            };
            parts.push(format!(
                "  static const TextStyle {role}{name} = TextStyle(\n{}  );\n",
                dart_style(typography, role, script, font)
            ));
        }
        let pick = match (
            scripts.contains_key("latin"),
            scripts.contains_key("arabic"),
        ) {
            (true, true) => {
                format!("locale.languageCode == 'ar' ? {role}Arabic : {role}Latin")
            }
            (true, false) => format!("{role}Latin"),
            _ => format!("{role}Arabic"),
        };
        parts.push(format!(
            "  static TextStyle {role}(Locale locale) =>\n      {pick};\n"
        ));
    }
    out + &parts.join("\n") + "}\n"
}
fn pubspec(typography: &Typography) -> String {
    let mut out = String::from(
        "# Fonts chosen in PickerHub. Merge into pubspec.yaml; paths start at the project's root.\n",
    );
    for line in placement(typography, "fonts/") {
        out += &format!("# {}\n", note(&line));
    }
    let (known, other) = files(typography);
    if known.is_empty() {
        return out;
    }
    out += "flutter:\n  fonts:\n";
    let mut families: Vec<&str> = known.iter().map(|f| f.family.as_str()).collect();
    families.dedup();
    let mut written = Vec::new();
    for family in families {
        if written.contains(&family) {
            continue;
        }
        written.push(family);
        out += &format!("    - family: {}\n      fonts:\n", yaml_string(family));
        for f in known.iter().filter(|f| f.family == family) {
            out += &format!(
                "        - asset: {}\n",
                yaml_string(&format!("fonts/{}", f.file))
            );
            // A variable file has no single weight: the style's fontVariations choose it.
            if !f.axes.contains_key("wght") {
                let step = ((f.weight / 100.).round() as i64).clamp(1, 9) * 100;
                out += &format!("          weight: {step}\n");
            }
            if f.italic {
                out += "          style: italic\n";
            }
        }
    }
    let _ = other;
    out
}

/// The typography in one of [`TYPE_FORMATS`].
pub fn render(typography: &Typography, format: &str) -> Result<String, StoreError> {
    if entries(typography).is_empty() {
        return Err(StoreError::invalid("no_fonts", "لا خطوط في هذا المظهر بعد."));
    }
    Ok(match format {
        "css" => css(typography),
        "tailwind" => tailwind(typography),
        "tokens" => {
            let group = json!({"typography": token_group(typography)});
            serde_json::to_string_pretty(&group).expect("tokens serialize") + "\n"
        }
        "flutter" => flutter(typography),
        "pubspec" => pubspec(typography),
        _ => {
            return Err(StoreError::invalid(
                "invalid_format",
                "صيغة التصدير غير معروفة.",
            ));
        }
    })
}
/// The ending of a file in this format.
pub fn extension(format: &str) -> &'static str {
    match format {
        "tailwind" => "tailwind.css",
        "tokens" => "tokens.json",
        "flutter" => "dart",
        "pubspec" => "yaml",
        _ => "css",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font(family: &str, file: &str) -> ThemeFont {
        ThemeFont {
            family: family.into(),
            style: "Bold".into(),
            weight: 700.,
            generic: "sans-serif".into(),
            file: file.into(),
            license: if file.is_empty() { "" } else { "OFL-1.1" }.into(),
            ..Default::default()
        }
    }
    fn chosen(fonts: Vec<(&str, &str, ThemeFont)>) -> Typography {
        let mut out = Typography::new();
        for (role, script, font) in fonts {
            out.entry(role.into())
                .or_default()
                .insert(script.into(), font);
        }
        out
    }
    fn pair() -> Typography {
        let mut cairo = font("Cairo", "Cairo[slnt,wght].ttf");
        cairo.axes = [("slnt".into(), 0.), ("wght".into(), 640.)].into();
        cairo.weight = 640.;
        chosen(vec![
            (
                "heading",
                "latin",
                font("Playfair Display", "PlayfairDisplay-Bold.ttf"),
            ),
            ("heading", "arabic", cairo),
            ("body", "latin", font("Own Sans", "")),
        ])
    }

    #[test]
    fn css_sets_each_language_and_names_only_known_files() {
        let out = render(&pair(), "css").unwrap();
        assert!(
            out.contains(":root {\n  --font-heading: \"Playfair Display\", \"Cairo\", sans-serif;")
        );
        assert!(out.contains(":lang(ar) {\n  --font-heading: \"Cairo\", \"Playfair Display\", sans-serif;\n  --font-heading-weight: 640;"));
        assert!(out.contains("--font-heading-variation: \"slnt\" 0;"));
        assert!(out.contains("url(\"fonts/Cairo%5Bslnt%2Cwght%5D.ttf\")"));
        assert!(out.contains("font-weight: 1 1000;"));
        // A font of unknown license: named, never given a file.
        assert!(out.contains("Own Sans Bold: supply this font yourself."));
        assert_eq!(out.matches("@font-face").count(), 2);
        assert!(!out.contains("http"));
        assert!(!out.contains("font-size"));
    }
    #[test]
    fn tailwind_uses_its_own_names() {
        let out = render(&pair(), "tailwind").unwrap();
        assert!(out.contains("@theme {\n  --font-heading: \"Playfair Display\""));
        assert!(out.contains("--font-weight-heading-weight: 700;"));
        assert!(out.contains("--font-heading--font-variation-settings: \"slnt\" 0;"));
        assert!(out.contains("@layer base {\n  :lang(ar) {\n    --font-heading: \"Cairo\""));
    }
    #[test]
    fn tokens_are_standard_types() {
        let out: Value = serde_json::from_str(&render(&pair(), "tokens").unwrap()).unwrap();
        let arabic = &out["typography"]["heading"]["arabic"];
        assert_eq!(arabic["family"]["$type"], "fontFamily");
        assert_eq!(
            arabic["family"]["$value"],
            json!(["Cairo", "Playfair Display", "sans-serif"])
        );
        assert_eq!(
            arabic["weight"],
            json!({"$type": "fontWeight", "$value": 640})
        );
        assert_eq!(
            arabic["$extensions"]["org.pickerhub.font"]["axes"]["wght"],
            640.0
        );
        assert!(out["typography"]["body"].get("arabic").is_none());
    }
    #[test]
    fn flutter_and_its_pubspec_agree() {
        let dart = render(&pair(), "flutter").unwrap();
        assert!(dart.contains("static const TextStyle headingArabic = TextStyle(\n    fontFamily: 'Cairo',\n    fontFamilyFallback: ['Playfair Display'],\n    fontWeight: FontWeight.w600,\n    fontVariations: [FontVariation('slnt', 0), FontVariation('wght', 640)],"));
        assert!(dart.contains("locale.languageCode == 'ar' ? headingArabic : headingLatin"));
        assert!(dart.contains("static TextStyle body(Locale locale) =>\n      bodyLatin;"));
        let yaml = render(&pair(), "pubspec").unwrap();
        assert!(yaml.contains("    - family: \"Playfair Display\"\n      fonts:\n        - asset: \"fonts/PlayfairDisplay-Bold.ttf\"\n          weight: 700\n"));
        // No weight for a variable file, and no entry for a font without one.
        assert!(yaml.contains("- asset: \"fonts/Cairo[slnt,wght].ttf\"\n"));
        assert!(!yaml.contains("family: \"Own Sans\""));
    }
    #[test]
    fn names_cannot_break_out_of_any_language() {
        assert_eq!(
            css_string("a\"; } body { x: \\"),
            "\"a\\\"; } body { x: \\\\\""
        );
        assert_eq!(css_string("a\nb"), "\"a\\a b\"");
        assert_eq!(dart_string("It's $5 \\"), "'It\\'s \\$5 \\\\'");
        assert_eq!(dart_string("a\nb"), "'a\\u{a}b'");
        assert_eq!(yaml_string("a: \"b\" #\n"), "\"a: \\\"b\\\" #\\n\"");
        let nasty = chosen(vec![("body", "latin", font("خط \"*/ } $x '", ""))]);
        for format in TYPE_FORMATS {
            let out = render(&nasty, format).unwrap();
            assert!(out.contains("خط"), "{format}");
            // The only comment that ends is the file's own.
            if format == "css" || format == "tailwind" {
                assert_eq!(
                    out.matches("*/").count(),
                    2,
                    "one in the comment, one inside quotes: {out}"
                );
            }
        }
    }
    #[test]
    fn nothing_to_write_is_said() {
        assert_eq!(
            render(&Typography::new(), "css").unwrap_err().code(),
            "no_fonts"
        );
        assert_eq!(
            render(&pair(), "woff").unwrap_err().code(),
            "invalid_format"
        );
    }
}
