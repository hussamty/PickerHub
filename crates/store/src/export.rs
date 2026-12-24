//! The palette files PickerHub writes. `import` reads them back; a palette's roles are a theme, with exports
//! of its own (`theme_export`).
//! Output matches what 1.x writes (palette formats byte for byte, JSON exports value for value),
//! so files made by either version are interchangeable.
use crate::error::StoreError;
use crate::model::{Palette, Swatch};
use serde_json::{Value, json};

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

/// A palette as the interface shows it. Colors the app named itself are stored in Arabic; an English
/// interface shows their English names, and so do the files it writes. Names people gave stay as they are.
pub fn in_language(p: &Palette, language: &str) -> Palette {
    let mut p = p.clone();
    if language != "en" {
        return p;
    }
    for c in &mut p.colors {
        let Some(color) = crate::model::parse_hex(&c.hex) else {
            continue;
        };
        let now = pickerhub::names::name(color);
        let (old, old_english) = pickerhub::names::previous(color);
        if c.name == now.arabic {
            c.name = now.english.into();
        } else if c.name == old {
            c.name = old_english.into();
        }
    }
    p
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
                pickerhub::color::TONE_STEPS
                    .iter()
                    .map(|(step, l)| {
                        // The very light and very dark steps hold less chroma than the color does.
                        // Past what sRGB can show, a browser picks some other color itself.
                        let chroma = a.hypot(b).min(pickerhub::color::max_chroma(*l, hue));
                        let chroma = (chroma * 1e4).floor() / 1e4;
                        format!("  --{}-{step}: oklch({l} {chroma:.4} {hue:.2});", token(c, i))
                    })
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

/// A DTCG color value (Color Module 2025.10): sRGB components with the hex fallback.
pub(crate) fn dtcg_color(hex: &str) -> Value {
    let v = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
    let comps: Vec<f64> = [v >> 16, (v >> 8) & 255, v & 255]
        .iter()
        .map(|c| *c as f64 / 255.0)
        .collect();
    json!({"colorSpace": "srgb", "components": comps, "alpha": 1, "hex": hex.to_ascii_lowercase()})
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
    fn an_english_interface_writes_english_names() {
        let mut p = Palette {
            colors: ["#87CEEB", "#D9573F"].map(Swatch::from_hex).into(),
            ..Palette::default()
        };
        p.colors[1].name = "لون الواجهة".into();
        let css = palette(&in_language(&p, "en"), "css").unwrap();
        assert!(css.contains("--color-1-Sky-blue: #87CEEB;"), "{css}");
        assert!(
            css.contains("--color-2-لون-الواجهة"),
            "a name someone gave stays"
        );
        assert_eq!(in_language(&p, "ar"), p);
    }
    /// The audit's case (Q2): 5 to 8 of the 11 steps lay outside sRGB, and all of them for yellow.
    #[test]
    fn every_step_of_a_scale_fits_srgb() {
        let colors = [
            "#336699", "#C8553D", "#2E7D5B", "#7C3AED", "#FFF000", "#00FF00", "#808080",
        ];
        let p = Palette {
            colors: colors.iter().map(|h| Swatch::from_hex(h)).collect(),
            ..Palette::default()
        };
        let css = palette(&p, "scale.css").unwrap();
        let mut steps = 0;
        for line in css.lines().filter(|l| l.contains("oklch")) {
            let value = line.split_once(": ").unwrap().1;
            let read = pickerhub::css_color::read(value).unwrap();
            assert!(!read.clipped, "{line}");
            steps += 1;
        }
        assert_eq!(steps, colors.len() * 11);
        // Lightness and hue stay the color's own; a step that had room keeps its whole chroma.
        assert!(css.contains("-600: oklch(0.54 "), "{css}");
    }
    #[test]
    fn exchange_formats_keep_channel_order() {
        let p = sample();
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
    }
}
