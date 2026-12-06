//! Text formats PickerHub writes and reads: palette exports, semantic roles, and palette JSON imports.
//! Output matches what 1.x writes (palette formats byte for byte, JSON exports value for value),
//! so files made by either version are interchangeable.
use crate::error::StoreError;
use crate::model::{
    MAX_COLORS, Palette, ROLES, Swatch, is_hex, refresh_automatic_names, roles_valid,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const PALETTE_FORMATS: [&str; 11] = [
    "css",
    "scss",
    "json",
    "csv",
    "txt",
    "gpl",
    "tailwind.css",
    "scale.css",
    "svg",
    "ase",
    "aco",
];

fn token(c: &Swatch, i: usize) -> String {
    let mut slug = String::new();
    let mut gap = false;
    for ch in c.name.chars() {
        if ch.is_alphanumeric() || ch == '-' {
            slug.push(ch);
            gap = false;
        } else if !gap {
            slug.push('-');
            gap = true;
        }
    }
    format!("color-{}-{}", i + 1, slug.trim_matches('-'))
}

/// CSV cells are quoted, and a cell a spreadsheet would run as a formula is defused with a quote mark.
fn csv(s: &str) -> String {
    let formula =
        s.trim_start().starts_with(['=', '+', '@', '-']) || s.starts_with(['\t', '\r', '\n']);
    let s = if formula {
        format!("'{s}")
    } else {
        s.to_string()
    };
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn one_line(s: &str) -> String {
    s.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

/// A file name for the palette, without characters the file systems refuse.
pub fn file_name(p: &Palette, ext: &str) -> String {
    let name: String = p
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
    format!("{name}.{ext}")
}

pub fn palette(p: &Palette, format: &str) -> Result<String, StoreError> {
    if p.colors.is_empty() {
        return Err(StoreError::invalid(
            "empty_palette",
            "أضف لوناً إلى اللوحة أولاً.",
        ));
    }
    let lines = |f: &dyn Fn(usize, &Swatch) -> String| {
        p.colors
            .iter()
            .enumerate()
            .map(|(i, c)| f(i, c))
            .collect::<Vec<_>>()
    };
    Ok(match format {
        "css" => format!(":root {{\n{}\n}}\n", lines(&|i, c| format!("  --{}: {};", token(c, i), c.hex)).join("\n")),
        "tailwind.css" => format!("@theme {{\n{}\n}}\n", lines(&|i, c| format!("  --{}: {};", token(c, i), c.hex)).join("\n")),
        "scale.css" => {
            let scales = lines(&|i, c| {
                let [_, a, b] = crate::model::parse_hex(&c.hex).unwrap().oklab();
                let hue = b.atan2(a).to_degrees().rem_euclid(360.0);
                let chroma = a.hypot(b);
                pickerhub::color::TONE_STEPS
                    .iter()
                .map(|(step, l)| format!("  --{}-{step}: oklch({l} {chroma:.4} {hue:.2});", token(c, i)))
                .collect::<Vec<_>>()
                .join("\n")
            });
            format!(":root {{\n{}\n}}\n", scales.join("\n"))
        }
        "svg" => {
            let cards = lines(&|i, c| {
                let y = i * 40;
                let ink = crate::model::parse_hex(&c.hex).unwrap().ink().hex();
                let label = c.name.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                format!(
                    r#"<rect y="{y}" width="100%" height="40" fill="{}"/><text x="12" y="{}" fill="{ink}">{} · {label}</text>"#,
                    c.hex,
                    y + 26,
                    c.hex
                )
            });
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="{}" font-family="sans-serif">{}</svg>"#,
                cards.len() * 40,
                cards.join("\n")
            )
        }
        "scss" => lines(&|i, c| format!("${}: {};", token(c, i), c.hex)).join("\n"),
        "json" => serde_json::to_string_pretty(&json!({
            "name": p.name,
            "colors": p.colors.iter().map(|c| json!({"name": c.name, "hex": c.hex})).collect::<Vec<_>>(),
        }))
        .unwrap(),
        "csv" => format!("\u{feff}name,hex\r\n{}", lines(&|_, c| format!("{},{}", csv(&c.name), csv(&c.hex))).join("\r\n")),
        "gpl" => format!(
            "GIMP Palette\nName: {}\nColumns: 8\n#\n{}",
            one_line(&p.name),
            lines(&|_, c| {
                let v = u32::from_str_radix(&c.hex[1..], 16).unwrap_or(0);
                format!("{} {} {}\t{}", v >> 16, (v >> 8) & 255, v & 255, one_line(&c.name))
            })
            .join("\n")
        ),
        "txt" => format!("{}\n{}", p.name, lines(&|_, c| format!("{}  {}", c.name, c.hex)).join("\n")),
        _ => return Err(StoreError::invalid("unknown_format", "صيغة التصدير")),
    })
}

/// Adobe files use big-endian integers and normalized RGB samples.
pub fn palette_bytes(p: &Palette, format: &str) -> Result<Vec<u8>, StoreError> {
    if !matches!(format, "ase" | "aco") || p.colors.is_empty() {
        return palette(p, format).map(String::into_bytes);
    }
    let mut out = Vec::new();
    if format == "ase" {
        out.extend(b"ASEF");
        out.extend(1u16.to_be_bytes());
        out.extend(0u16.to_be_bytes());
        out.extend((p.colors.len() as u32).to_be_bytes());
    } else {
        out.extend(1u16.to_be_bytes());
        out.extend((p.colors.len() as u16).to_be_bytes());
    }
    for c in &p.colors {
        let rgb = crate::model::parse_hex(&c.hex).ok_or_else(StoreError::invalid_library)?;
        if format == "aco" {
            out.extend(0u16.to_be_bytes());
            for v in [rgb.0, rgb.1, rgb.2, 0] {
                out.extend((u16::from(v) * 257).to_be_bytes());
            }
        } else {
            let name: Vec<u16> = c.name.encode_utf16().take(100).chain([0]).collect();
            let mut block = Vec::new();
            block.extend((name.len() as u16).to_be_bytes());
            for v in name {
                block.extend(v.to_be_bytes());
            }
            block.extend(b"RGB ");
            for v in [rgb.0, rgb.1, rgb.2] {
                block.extend((f32::from(v) / 255.).to_be_bytes());
            }
            block.extend(2u16.to_be_bytes());
            out.extend(1u16.to_be_bytes());
            out.extend((block.len() as u32).to_be_bytes());
            out.extend(block);
        }
    }
    Ok(out)
}

/// Read literal sRGB variables, GIMP swatches or color tokens for the import preview.
pub fn import_file(file: &str, bytes: &[u8]) -> Result<Palette, StoreError> {
    let invalid = || StoreError::invalid("invalid_palette", "ملف اللوحة غير صالح.");
    if bytes.len() > 2 << 20 {
        return Err(invalid());
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| invalid())?
        .trim_start_matches('\u{feff}');
    let path = std::path::Path::new(file);
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let mut p = Palette {
        name: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Palette")
            .chars()
            .take(100)
            .collect(),
        ..Default::default()
    };
    let mut pairs = Vec::new();
    match ext.as_str() {
        "css" | "scss" => {
            for part in text.split(';') {
                let decl = part.rsplit(['{', '}']).next().unwrap_or("").trim();
                if let Some((key, value)) = decl.split_once(':')
                    && let Some(name) = key
                        .trim()
                        .strip_prefix("--")
                        .or_else(|| key.trim().strip_prefix('$'))
                {
                    pairs.push((name.to_owned(), value.trim().to_owned()));
                }
            }
        }
        "gpl" if text.starts_with("GIMP Palette") => {
            for line in text.lines().skip(1) {
                if let Some(name) = line.strip_prefix("Name:") {
                    p.name = name.trim().chars().take(100).collect();
                    continue;
                }
                if line.trim().is_empty() || line.starts_with(['#']) || line.starts_with("Columns:")
                {
                    continue;
                }
                let mut words = line.split_whitespace();
                let mut channel = || {
                    words
                        .next()
                        .and_then(|n| n.parse::<u8>().ok())
                        .ok_or_else(invalid)
                };
                let hex = format!("#{:02X}{:02X}{:02X}", channel()?, channel()?, channel()?);
                let name = words.collect::<Vec<_>>().join(" ");
                pairs.push((if name.is_empty() { hex.clone() } else { name }, hex));
            }
        }
        "json" => {
            let root: Value = serde_json::from_str(text).map_err(|_| invalid())?;
            if root.get("colors").is_some() {
                return parse_palette(bytes);
            }
            /// A token's value, following aliases (`{group.token}`) a few links deep.
            fn resolve<'a>(root: &'a Value, value: &'a Value) -> &'a Value {
                let mut value = value;
                for _ in 0..8 {
                    let Some(path) = value
                        .as_str()
                        .and_then(|s| s.strip_prefix('{')?.strip_suffix('}'))
                    else {
                        break;
                    };
                    match path
                        .split('.')
                        .try_fold(root, |node, key| node.get(key))
                        .and_then(|target| target.get("$value"))
                    {
                        Some(next) => value = next,
                        None => break,
                    }
                }
                value
            }
            fn walk(root: &Value, group: &Value, prefix: &str, pairs: &mut Vec<(String, String)>) {
                if let Some(entries) = group.as_object() {
                    for (key, value) in entries {
                        if key.starts_with('$') {
                            continue;
                        }
                        let name = if prefix.is_empty() {
                            key.clone()
                        } else {
                            format!("{prefix}-{key}")
                        };
                        if let Some(token) = value.get("$value").map(|v| resolve(root, v)) {
                            if let Some(hex) = token
                                .as_str()
                                .or_else(|| token.get("hex").and_then(Value::as_str))
                            {
                                pairs.push((name, hex.to_string()));
                            } else if token["colorSpace"] == "srgb"
                                && let Some(channels) = token["components"].as_array()
                                && channels.len() == 3
                                && channels
                                    .iter()
                                    .all(|c| c.as_f64().is_some_and(|v| (0.0..=1.0).contains(&v)))
                            {
                                let byte =
                                    |i: usize| (channels[i].as_f64().unwrap() * 255.).round() as u8;
                                pairs.push((
                                    name,
                                    format!("#{:02X}{:02X}{:02X}", byte(0), byte(1), byte(2)),
                                ));
                            }
                        } else {
                            walk(root, value, &name, pairs);
                        }
                    }
                }
            }
            walk(&root, &root, "", &mut pairs);
        }
        _ => return Err(invalid()),
    }
    if pairs.is_empty() || pairs.len() > MAX_COLORS || p.name.trim().is_empty() {
        return Err(invalid());
    }
    for (name, hex) in pairs {
        let hex = if hex.len() == 4
            && hex.starts_with('#')
            && hex[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            format!(
                "#{}",
                hex[1..].chars().flat_map(|c| [c, c]).collect::<String>()
            )
        } else {
            hex
        };
        if !is_hex(&hex) || name.trim().is_empty() || name.encode_utf16().count() > 100 {
            return Err(invalid());
        }
        p.colors.push(Swatch {
            name,
            hex: hex.to_ascii_uppercase(),
            ..Default::default()
        });
    }
    Ok(p)
}

/// Reads a palette JSON exported by PickerHub (any version) as a new palette.
pub fn parse_palette(bytes: &[u8]) -> Result<Palette, StoreError> {
    let invalid = || {
        StoreError::invalid(
            "invalid_palette",
            "ملف اللوحة غير صالح. اختر ملف JSON صدّرته من PickerHub.",
        )
    };
    if bytes.len() > 2 << 20 {
        return Err(invalid());
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| invalid())?
        .trim_start_matches('\u{feff}');
    let root: Value = serde_json::from_str(text).map_err(|_| invalid())?;
    let name_of = |v: &Value| -> Result<String, StoreError> {
        match v.get("name").and_then(Value::as_str) {
            Some(s) if !s.trim().is_empty() && s.encode_utf16().count() <= 100 => Ok(s.to_string()),
            _ => Err(invalid()),
        }
    };
    let name = name_of(&root)?;
    let colors = root
        .get("colors")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?;
    if colors.is_empty() || colors.len() > MAX_COLORS {
        return Err(invalid());
    }
    let mut p = Palette {
        name,
        ..Palette::default()
    };
    for item in colors {
        let hex = item
            .get("hex")
            .and_then(Value::as_str)
            .filter(|h| is_hex(h))
            .ok_or_else(invalid)?;
        p.colors.push(Swatch {
            name: name_of(item)?,
            hex: hex.to_ascii_uppercase(),
            ..Swatch::default()
        });
    }
    refresh_automatic_names(p.colors.iter_mut());
    Ok(p)
}

/// The incoming colors that `existing` does not already hold, compared case-insensitively.
pub fn unique_against(incoming: &Palette, existing: &[Swatch]) -> Vec<Swatch> {
    let mut seen: std::collections::HashSet<String> = existing
        .iter()
        .map(|c| c.hex.to_ascii_uppercase())
        .collect();
    incoming
        .colors
        .iter()
        .filter(|c| seen.insert(c.hex.to_ascii_uppercase()))
        .cloned()
        .collect()
}

pub type Themes = BTreeMap<String, BTreeMap<String, String>>;

fn validate(themes: &Themes) -> Result<(), StoreError> {
    if themes.is_empty()
        || themes.iter().any(|(k, v)| {
            !matches!(k.as_str(), "light" | "dark") || !roles_valid(v) || v.is_empty()
        })
    {
        return Err(StoreError::invalid(
            "roles_missing",
            "Assign valid semantic roles before export.",
        ));
    }
    Ok(())
}

pub fn semantic_tailwind(themes: &Themes) -> Result<String, StoreError> {
    validate(themes)?;
    let mut vars = Vec::new();
    for (mode, roles) in ordered(themes) {
        for (role, hex) in roles {
            let prefix = if themes.len() == 1 {
                String::new()
            } else {
                format!("{mode}-")
            };
            vars.push(format!("  --color-{prefix}{role}: {hex};"));
        }
    }
    Ok(format!("@theme {{\n{}\n}}\n", vars.join("\n")))
}

pub fn semantic_css(themes: &Themes) -> Result<String, StoreError> {
    validate(themes)?;
    let block = |selector: &str, roles: &BTreeMap<String, String>| {
        let body: Vec<String> = ROLES
            .iter()
            .filter_map(|r| {
                roles
                    .get(*r)
                    .map(|hex| format!("  --color-{r}: {};", hex.to_ascii_uppercase()))
            })
            .collect();
        format!("{selector} {{\n{}\n}}\n", body.join("\n"))
    };
    let mut css = String::from(
        "/* PickerHub: sRGB semantic colors. Check contrast for your intended use. */\n",
    );
    // 1.x builds the themes light first, then dark, and writes them in that order.
    for mode in ["light", "dark"] {
        let Some(roles) = themes.get(mode) else {
            continue;
        };
        let selector = if mode == "light" {
            ":root, [data-theme=\"light\"]"
        } else if themes.len() == 1 {
            ":root, [data-theme=\"dark\"]"
        } else {
            "[data-theme=\"dark\"]"
        };
        css += &block(selector, roles);
    }
    if let Some(dark) = themes.get("dark") {
        css += &format!(
            "@media (prefers-color-scheme: dark) {{\n{}}}\n",
            block(":root:not([data-theme=\"light\"])", dark)
        );
    }
    Ok(css)
}

/// A DTCG color value (Color Module 2025.10): sRGB components with the hex fallback.
pub(crate) fn dtcg_color(hex: &str) -> Value {
    let v = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
    let comps: Vec<f64> = [v >> 16, (v >> 8) & 255, v & 255]
        .iter()
        .map(|c| *c as f64 / 255.0)
        .collect();
    json!({"colorSpace": "srgb", "components": comps, "alpha": 1, "hex": hex.to_ascii_lowercase()})
}

/// Typed DTCG color tokens (Color Module 2025.10).
pub fn semantic_tokens(themes: &Themes) -> Result<String, StoreError> {
    validate(themes)?;
    let mut out: Vec<(String, Value)> = Vec::new();
    for (mode, roles) in ordered(themes) {
        let mut group = serde_json::Map::new();
        for (role, hex) in roles {
            group.insert(
                role.clone(),
                json!({"$type": "color", "$value": dtcg_color(hex)}),
            );
        }
        out.push((mode.clone(), Value::Object(group)));
    }
    let body: Vec<String> = out
        .iter()
        .map(|(k, v)| {
            format!(
                "{}: {}",
                Value::from(k.as_str()),
                indent_by(&serde_json::to_string_pretty(v).unwrap(), 2)
            )
        })
        .collect();
    Ok(format!("{{\n  {}\n}}", body.join(",\n  ")))
}

/// Light first, then dark: the order 1.x writes them in.
fn ordered(themes: &Themes) -> impl Iterator<Item = (&String, &BTreeMap<String, String>)> {
    ["light", "dark"]
        .into_iter()
        .filter_map(|m| themes.get_key_value(m))
}
fn indent(text: &str) -> String {
    indent_by(text, 4)
}
fn indent_by(text: &str, n: usize) -> String {
    text.replace('\n', &format!("\n{}", " ".repeat(n)))
}

/// Text and accent roles checked against both backgrounds.
pub fn contrast_checks(colors: &BTreeMap<String, String>) -> Vec<Value> {
    let mut rows = Vec::new();
    for fg in ["text", "muted", "primary", "accent"] {
        for bg in ["background", "surface"] {
            if let (Some(f), Some(b)) = (colors.get(fg), colors.get(bg)) {
                let (Some(f), Some(b)) = (crate::model::parse_hex(f), crate::model::parse_hex(b))
                else {
                    continue;
                };
                let ratio = f.ratio(b);
                rows.push(
                    json!({"foreground": fg, "background": bg, "ratio": ratio, "aa": ratio >= 4.5, "large": ratio >= 3.0, "aaa": ratio >= 7.0}),
                );
            }
        }
    }
    rows
}

pub fn contrast_report(themes: &Themes) -> Result<String, StoreError> {
    validate(themes)?;
    // Written by hand to keep light before dark, as 1.x does; serde_json's map would sort the keys.
    let body: Vec<String> = ordered(themes)
        .map(|(k, v)| {
            format!(
                "{}: {}",
                Value::from(k.as_str()),
                indent(&serde_json::to_string_pretty(&contrast_checks(v)).unwrap())
            )
        })
        .collect();
    Ok(format!(
        "{{\n  \"standard\": \"WCAG 2 contrast (opaque sRGB)\",\n  \"themes\": {{\n    {}\n  }}\n}}",
        body.join(",\n    ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Palette {
        Palette {
            name: "Brand".into(),
            colors: vec![
                Swatch {
                    name: "أزرق سماوي".into(),
                    hex: "#87CEEB".into(),
                    ..Swatch::default()
                },
                Swatch {
                    name: "=SUM(A1)".into(),
                    hex: "#111111".into(),
                    ..Swatch::default()
                },
            ],
            ..Palette::default()
        }
    }
    #[test]
    fn formats_match_1x() {
        let p = sample();
        assert_eq!(
            palette(&p, "css").unwrap(),
            ":root {\n  --color-1-أزرق-سماوي: #87CEEB;\n  --color-2-SUM-A1: #111111;\n}\n"
        );
        assert_eq!(
            palette(&p, "scss").unwrap(),
            "$color-1-أزرق-سماوي: #87CEEB;\n$color-2-SUM-A1: #111111;"
        );
        assert_eq!(
            palette(&p, "csv").unwrap(),
            "\u{feff}name,hex\r\n\"أزرق سماوي\",\"#87CEEB\"\r\n\"'=SUM(A1)\",\"#111111\""
        );
        assert_eq!(
            palette(&p, "gpl").unwrap(),
            "GIMP Palette\nName: Brand\nColumns: 8\n#\n135 206 235\tأزرق سماوي\n17 17 17\t=SUM(A1)"
        );
        assert_eq!(
            palette(&p, "txt").unwrap(),
            "Brand\nأزرق سماوي  #87CEEB\n=SUM(A1)  #111111"
        );
    }
    #[test]
    fn json_round_trip_and_dedupe() {
        let p = sample();
        let back = parse_palette(palette(&p, "json").unwrap().as_bytes()).unwrap();
        assert_eq!(back.name, "Brand");
        assert_eq!(back.colors.len(), 2);
        assert_eq!(unique_against(&back, &p.colors[..1]).len(), 1);
        assert!(parse_palette(b"{\"name\":\"x\",\"colors\":[]}").is_err());
    }
    #[test]
    fn exchange_formats_keep_channel_order_and_import_previews() {
        let p = sample();
        for format in ["css", "scss", "gpl"] {
            let result = import_file(
                &format!("Brand.{format}"),
                palette(&p, format).unwrap().as_bytes(),
            )
            .unwrap();
            assert_eq!(
                result.colors.iter().map(|c| &c.hex).collect::<Vec<_>>(),
                p.colors.iter().map(|c| &c.hex).collect::<Vec<_>>()
            );
        }
        let ase = palette_bytes(&p, "ase").unwrap();
        assert_eq!(&ase[..12], b"ASEF\0\x01\0\0\0\0\0\x02");
        let size = u32::from_be_bytes(ase[14..18].try_into().unwrap()) as usize;
        assert_eq!(&ase[18 + size..20 + size], &1u16.to_be_bytes());
        let aco = palette_bytes(&p, "aco").unwrap();
        assert_eq!(
            &aco[..14],
            &[0, 1, 0, 2, 0, 0, 135, 135, 206, 206, 235, 235, 0, 0]
        );
        assert!(palette(&p, "svg").unwrap().contains("#87CEEB"));
        assert!(palette(&p, "scale.css").unwrap().contains("-950: oklch("));
        assert!(palette(&p, "tailwind.css").unwrap().starts_with("@theme"));
        let themes = Themes::from([(
            "light".into(),
            BTreeMap::from([("primary".into(), "#87CEEB".into())]),
        )]);
        assert!(
            semantic_tailwind(&themes)
                .unwrap()
                .contains("--color-primary: #87CEEB")
        );
        let tokens = semantic_tokens(&themes).unwrap();
        let incoming = import_file("tokens.json", tokens.as_bytes()).unwrap();
        assert_eq!(incoming.colors[0].hex, "#87CEEB");
    }
    #[test]
    fn semantic_exports() {
        let mut themes = Themes::new();
        themes.insert(
            "dark".into(),
            [
                ("text".to_string(), "#ffffff".to_string()),
                ("background".to_string(), "#111111".to_string()),
            ]
            .into(),
        );
        let css = semantic_css(&themes).unwrap();
        assert!(css.contains(":root, [data-theme=\"dark\"] {\n  --color-background: #111111;\n  --color-text: #FFFFFF;\n}"));
        assert!(
            semantic_tokens(&themes)
                .unwrap()
                .contains("\"hex\": \"#ffffff\"")
        );
        assert!(contrast_report(&themes).unwrap().contains("\"aaa\": true"));
    }
}
