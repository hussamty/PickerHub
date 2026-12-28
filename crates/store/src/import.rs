//! Palettes read from the files designers already have: style sheets, design tokens, and swatches
//! from Adobe, GIMP and spreadsheets, including every format `export` writes.
//!
//! A file is rarely only colors. Whatever is not one (`--radius: 8px`) is left out and reported, so
//! the preview can say "14 colors found, 3 lines skipped" and nothing goes missing unseen.
use crate::error::StoreError;
use crate::model::{MAX_COLORS, Palette, Swatch, is_hex, refresh_automatic_names};
use pickerhub::css_color::{self, CssColor};
use pickerhub::forge::clip;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const EXTENSIONS: [&str; 10] = [
    "css", "scss", "less", "json", "csv", "txt", "gpl", "svg", "ase", "aco",
];
const MAX_BYTES: usize = 2 << 20;
/// The skipped lines sent to the preview; the count covers them all.
const SHOWN: usize = 50;

/// A palette file as read, before anything is saved.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Import {
    pub palette: Palette,
    /// What was not a color, as the file writes it.
    pub skipped: Vec<String>,
    pub skipped_count: usize,
    /// Colors that were see-through. A palette keeps solid colors, so each is its solid color.
    pub translucent: usize,
    /// Colors from outside sRGB, or ink values: the nearest color a screen shows.
    pub converted: usize,
}

impl Import {
    fn add(&mut self, name: &str, found: CssColor) {
        let hex = found.color.hex();
        let name = clip(name.trim(), 100);
        self.translucent += usize::from(found.alpha < 1.);
        self.converted += usize::from(found.clipped);
        // A dark theme defines the same names again; the same name and color twice says nothing new.
        if self
            .palette
            .colors
            .iter()
            .any(|c| c.name == name && c.hex == hex)
        {
            return;
        }
        let automatic = Swatch::from_hex(&hex);
        self.palette.colors.push(if name.is_empty() {
            automatic
        } else {
            Swatch { name, ..automatic }
        });
    }
    fn skip(&mut self, line: &str) {
        self.skipped_count += 1;
        if self.skipped.len() < SHOWN {
            let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            self.skipped.push(clip(&line, 80));
        }
    }
}

fn invalid() -> StoreError {
    StoreError::invalid("invalid_palette", "ملف اللوحة غير صالح.")
}

/// Reads the colors in a file for the import preview.
pub fn import_file(file: &str, bytes: &[u8]) -> Result<Import, StoreError> {
    if bytes.len() > MAX_BYTES {
        return Err(invalid());
    }
    let path = std::path::Path::new(file);
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let mut found = Import {
        palette: Palette {
            name: clip(
                if stem.trim().is_empty() {
                    "Palette"
                } else {
                    stem
                },
                100,
            ),
            ..Palette::default()
        },
        ..Import::default()
    };
    match ext.as_str() {
        "ase" => ase(bytes, &mut found)?,
        "aco" => aco(bytes, &mut found)?,
        _ => {
            let text = std::str::from_utf8(bytes)
                .map_err(|_| invalid())?
                .trim_start_matches('\u{feff}');
            match ext.as_str() {
                "css" => sheet(text, false, &mut found),
                "scss" | "less" => sheet(text, true, &mut found),
                "gpl" if text.starts_with("GIMP Palette") => gpl(text, &mut found),
                "csv" => table(text, &mut found),
                "txt" => lines(text, &mut found),
                "svg" => svg(text, &mut found),
                "json" => {
                    let root: Value = serde_json::from_str(text).map_err(|_| invalid())?;
                    if root["colors"].is_array() {
                        found.palette = parse_palette(bytes)?;
                    } else {
                        tokens(&root, &root, "", &mut found);
                    }
                }
                _ => return Err(invalid()),
            }
        }
    }
    if found.palette.colors.is_empty() {
        return Err(StoreError::invalid(
            "no_colors",
            "لم نجد ألواناً في هذا الملف.",
        ));
    }
    if found.palette.colors.len() > MAX_COLORS {
        return Err(StoreError::invalid("palette_full", "اللوحة ممتلئة."));
    }
    Ok(found)
}

// ---------- Style sheets ----------

/// A color as a file writes it. The picker's field is more forgiving: there `100` is short for
/// #110000 and "fade" is four digits, but in a file they are a number and a word.
fn value(text: &str) -> Option<CssColor> {
    let text = text.trim();
    let word = text.bytes().all(|b| b.is_ascii_alphabetic());
    if word && matches!(text.len(), 3 | 4 | 6 | 8) && text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let color = if text.starts_with('#') || text.ends_with(')') || word {
        css_color::read(text)?
    } else {
        // Themes made for Tailwind write HSL channels alone: `222.2 47.4% 11.2%`.
        let parts: Vec<&str> = text.split_whitespace().collect();
        let channels = parts.len() == 3
            && parts[0].parse::<f64>().is_ok()
            && parts[1].ends_with('%')
            && parts[2].ends_with('%');
        channels.then(|| css_color::read(&format!("hsl({text})")))??
    };
    // `transparent` is the absence of a color.
    (color.alpha > 0.).then_some(color)
}

/// The declarations of a style sheet in order, comments removed. A declaration ends at `;` or at the
/// end of its block, so a last one without `;` counts; a `;` inside `url(…)` or a string does not.
fn declarations(text: &str, line_comments: bool) -> Vec<(String, String)> {
    fn finish(now: &mut String, out: &mut Vec<(String, String)>) {
        if let Some((key, value)) = now.split_once(':') {
            let value = value.split('!').next().unwrap_or("");
            out.push((key.trim().to_string(), value.trim().to_string()));
        }
        now.clear();
    }
    let mut out = Vec::new();
    let mut now = String::new();
    let mut quote = None;
    let mut depth = 0u32;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            now.push(c);
            if c == '\\' {
                now.extend(chars.next());
            } else if c == q || c == '\n' {
                quote = None;
            }
            continue;
        }
        match c {
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
                now.push(' ');
            }
            '/' if line_comments && depth == 0 && chars.peek() == Some(&'/') => {
                while chars.next_if(|c| *c != '\n').is_some() {}
            }
            '"' | '\'' => {
                quote = Some(c);
                now.push(c);
            }
            '(' => {
                depth += 1;
                now.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                now.push(c);
            }
            ';' if depth == 0 => finish(&mut now, &mut out),
            // A block ends here whatever was left open in it, so one slip cannot swallow the rest.
            '}' => {
                depth = 0;
                finish(&mut now, &mut out);
            }
            // What came before a block is its selector, not a declaration.
            '{' if depth == 0 => now.clear(),
            _ => now.push(c),
        }
    }
    finish(&mut now, &mut out);
    out
}

/// The parts of a list or map between its top-level commas.
fn split_top(text: &str) -> Vec<&str> {
    let mut depth = 0i32;
    text.split(|c: char| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        c == ',' && depth == 0
    })
    .map(str::trim)
    .filter(|part| !part.is_empty())
    .collect()
}

fn sheet(text: &str, line_comments: bool, found: &mut Import) {
    let all = declarations(text, line_comments);
    let variable = |key: &str| {
        let name = ["--", "$", "@"].iter().find_map(|p| key.strip_prefix(p))?;
        (!name.trim().is_empty()).then(|| name.trim().to_string())
    };
    // The first definition wins, as `:root` comes before the themes that override it.
    let mut known: HashMap<&str, &str> = HashMap::new();
    for (key, value) in &all {
        known.entry(key).or_insert(value);
    }
    // Follows `var(--brand)`, `$brand` and `@brand` to a value, a few links deep.
    let resolve = |text: &str| {
        let mut text = text.to_string();
        for _ in 0..8 {
            let inner = text.strip_prefix("var(").and_then(|t| t.strip_suffix(')'));
            let (name, fallback) = match inner {
                Some(inner) => match inner.split_once(',') {
                    Some((name, other)) => (name.trim(), Some(other.trim())),
                    None => (inner.trim(), None),
                },
                None if text.starts_with(['$', '@']) => (text.as_str(), None),
                None => break,
            };
            match known.get(name).copied().or(fallback) {
                Some(next) if next != text => text = next.to_string(),
                _ => break,
            }
        }
        text
    };
    for (key, raw) in &all {
        let Some(name) = variable(key) else { continue };
        if let Some(color) = value(&resolve(raw)) {
            found.add(&name, color);
        } else if let Some(map) = raw.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
            // An SCSS map: `$colors: (primary: #336699, …)`.
            for entry in split_top(map) {
                let pair = entry.split_once(':');
                match pair.and_then(|(k, v)| Some((k, value(&resolve(v.trim()))?))) {
                    Some((k, color)) => {
                        let k = k.trim().trim_matches(['"', '\'']);
                        found.add(&format!("{name}-{k}"), color);
                    }
                    None => found.skip(entry),
                }
            }
        } else {
            found.skip(&format!("{key}: {raw}"));
        }
    }
    if !found.palette.colors.is_empty() {
        return;
    }
    // A style sheet without color variables still has colors: each one once, under its own name.
    let mut seen = HashSet::new();
    for (_, raw) in all.iter().filter(|(key, _)| variable(key).is_none()) {
        for color in inside(raw) {
            if seen.insert(color.color.hex()) {
                found.add("", color);
            }
        }
    }
}

/// Every color within a longer value: `1px solid #ccc`, `linear-gradient(#fff, rgb(0 0 0 / 50%))`.
fn inside(text: &str) -> Vec<CssColor> {
    if let Some(color) = value(text) {
        return vec![color];
    }
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if depth == 0 && (c.is_whitespace() || c == ',') => {
                parts.push(&text[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    let whole = parts.len() == 1;
    parts
        .into_iter()
        .filter(|p| !p.is_empty())
        .flat_map(|part| match (value(part), part.split_once('(')) {
            (Some(color), _) => vec![color],
            (None, Some((name, inner))) if !name.eq_ignore_ascii_case("url") => {
                inside(inner.strip_suffix(')').unwrap_or(inner))
            }
            (None, _) if whole => Vec::new(),
            (None, _) => value(part).into_iter().collect(),
        })
        .collect()
}

// ---------- Design tokens and other JSON ----------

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
        let target = path.split('.').try_fold(root, |node, key| node.get(key));
        match target.and_then(|t| {
            t.get("$value")
                .or_else(|| t.get("value"))
                .or(t.is_string().then_some(t))
        }) {
            Some(next) => value = next,
            None => break,
        }
    }
    value
}
fn token(raw: &Value) -> Option<CssColor> {
    if let Some(text) = raw.as_str().or_else(|| raw.get("hex")?.as_str()) {
        return value(text);
    }
    // A color as the design tokens format writes it: its space and three components.
    let space = raw.get("colorSpace")?.as_str()?;
    let c: Vec<String> = raw
        .get("components")?
        .as_array()?
        .iter()
        .map(|c| match c.as_f64() {
            Some(n) => n.to_string(),
            None => "none".into(),
        })
        .collect();
    if c.len() != 3 {
        return None;
    }
    let alpha = raw.get("alpha").and_then(Value::as_f64).unwrap_or(1.);
    let body = format!("{} / {alpha}", c.join(" "));
    css_color::read(&match space {
        "hsl" | "hwb" | "lab" | "lch" | "oklab" | "oklch" => format!("{space}({body})"),
        _ => format!("color({space} {body})"),
    })
}
fn tokens(root: &Value, group: &Value, prefix: &str, found: &mut Import) {
    let Some(entries) = group.as_object() else {
        return;
    };
    for (key, entry) in entries {
        if key.starts_with('$') {
            continue;
        }
        let name = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}-{key}")
        };
        let own = entry
            .get("$value")
            .or_else(|| entry.get("value").filter(|v| !v.is_object()));
        if let Some(raw) = own {
            match token(resolve(root, raw)) {
                Some(color) => found.add(&name, color),
                None => found.skip(&format!("{name}: {raw}")),
            }
        } else if let Some(color) = entry.as_str().and_then(value) {
            // A plain list of colors, as in a Tailwind or design-system config.
            found.add(&name, color);
        } else {
            tokens(root, entry, &name, found);
        }
    }
}

// ---------- Swatches and lists ----------

fn gpl(text: &str, found: &mut Import) {
    for line in text.lines().skip(1) {
        if let Some(name) = line.strip_prefix("Name:") {
            if !name.trim().is_empty() {
                found.palette.name = clip(name.trim(), 100);
            }
            continue;
        }
        if line.trim().is_empty() || line.starts_with('#') || line.starts_with("Columns:") {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let rgb: Vec<u8> = words
            .iter()
            .take(3)
            .filter_map(|w| w.parse().ok())
            .collect();
        match rgb[..] {
            [r, g, b] => {
                let hex = format!("#{r:02X}{g:02X}{b:02X}");
                let name = words[3..].join(" ");
                let name = if name.is_empty() { &hex } else { &name };
                found.add(
                    name,
                    css_color::read(&hex).expect("three bytes are a color"),
                );
            }
            _ => found.skip(line),
        }
    }
}

/// A color in a cell or word: here six bare digits are a color, since nothing else would write them.
fn cell(text: &str) -> Option<CssColor> {
    let text = text.trim();
    let bare = text.len() == 6 && text.bytes().all(|b| b.is_ascii_hexdigit());
    if bare {
        css_color::read(text)
    } else {
        value(text)
    }
}

/// A spreadsheet's rows: one cell is the color, and the first other one its name.
fn table(text: &str, found: &mut Import) {
    let first = text.lines().next().unwrap_or("");
    let delimiter = [',', ';', '\t']
        .into_iter()
        .max_by_key(|d| first.matches(*d).count())
        .unwrap_or(',');
    let mut rows = vec![vec![String::new()]];
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let row = rows.last_mut().expect("there is always a row");
        let field = row.last_mut().expect("a row has a cell");
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            c if c == delimiter && !quoted => row.push(String::new()),
            '\n' if !quoted => rows.push(vec![String::new()]),
            '\r' if !quoted => {}
            c => field.push(c),
        }
    }
    for (i, row) in rows.iter().enumerate() {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let Some((at, color)) = row
            .iter()
            .enumerate()
            .find_map(|(at, c)| Some((at, cell(c)?)))
        else {
            // The first row names the columns.
            if i > 0 {
                found.skip(&row.join(", "));
            }
            continue;
        };
        let name = row
            .iter()
            .enumerate()
            .find(|(j, c)| *j != at && !c.trim().is_empty())
            .map_or("", |(_, c)| c.trim());
        // Our own files guard a name a spreadsheet would run as a formula with a quote mark.
        let name = match name.strip_prefix('\'') {
            Some(rest) if rest.starts_with(['=', '+', '-', '@']) => rest,
            _ => name,
        };
        found.add(name, color);
    }
}

/// One color a line, its name beside it.
fn lines(text: &str, found: &mut Import) {
    for (i, line) in text.lines().map(str::trim).enumerate() {
        if line.is_empty() {
            continue;
        }
        let word = line
            .split(|c: char| c.is_whitespace() || ",;\"'()[]=".contains(c))
            .find_map(|w| Some((w, cell(w).filter(|_| w.starts_with('#') || w.len() == 6)?)));
        if let Some((word, color)) = word {
            // The name is what stands before the color, or after it when the color comes first.
            // Only the marks between the two are dropped, and quotes around the name.
            let (before, after) = line.split_once(word).unwrap_or(("", ""));
            let between = |c: char| c.is_whitespace() || ",;:=-–—\"'()[]".contains(c);
            let before = before.trim_end_matches(between);
            let name = if before.is_empty() {
                after.trim_start_matches(between)
            } else {
                before
            };
            let name = name.trim_matches(|c: char| c.is_whitespace() || "\"',;".contains(c));
            found.add(name, color);
        } else if let Some(color) = value(line) {
            found.add("", color);
        } else if let Some((name, color)) = line
            .split_once([':', '='])
            .and_then(|(name, rest)| Some((name, value(rest)?)))
        {
            found.add(name, color);
        } else if i == 0 {
            found.palette.name = clip(line, 100);
        } else {
            found.skip(line);
        }
    }
}

/// The paints of a drawing, each one once. Lettering is left out: it is drawn over the colors.
fn svg(text: &str, found: &mut Import) {
    let mut seen = HashSet::new();
    for tag in text.split('<').skip(1) {
        let (tag, content) = tag.split_once('>').unwrap_or((tag, ""));
        let element = tag.split_whitespace().next().unwrap_or("");
        if element == "text" {
            // Our own file writes each swatch as `#87CEEB · Sky blue`.
            if let Some((hex, name)) = content.split_once(" · ")
                && let Some(c) = found
                    .palette
                    .colors
                    .iter_mut()
                    .rfind(|c| c.hex == hex.trim())
            {
                let name = name
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&");
                if !name.trim().is_empty() {
                    c.name = clip(name.trim(), 100);
                }
            }
            continue;
        }
        if element == "tspan" {
            continue;
        }
        let mut paints: Vec<String> = Vec::new();
        for (i, key) in ["fill=", "stroke=", "stop-color=", "style="]
            .iter()
            .enumerate()
        {
            for (at, _) in tag.match_indices(key) {
                // The whole attribute name, not the end of a longer one.
                if !tag[..at].ends_with(char::is_whitespace) {
                    continue;
                }
                let rest = &tag[at + key.len()..];
                let Some(quote) = rest.chars().next().filter(|c| ['"', '\''].contains(c)) else {
                    continue;
                };
                let inner = rest[1..].split(quote).next().unwrap_or("");
                if i < 3 {
                    paints.push(inner.to_string());
                } else {
                    let list = declarations(inner, false).into_iter();
                    paints.extend(
                        list.filter(|(k, _)| ["fill", "stroke", "stop-color"].contains(&&**k))
                            .map(|(_, v)| v),
                    );
                }
            }
        }
        if element.starts_with("style") {
            let list = declarations(content, false).into_iter();
            paints.extend(
                list.filter(|(k, _)| ["fill", "stroke", "stop-color"].contains(&&**k))
                    .map(|(_, v)| v),
            );
        }
        for color in paints.iter().filter_map(|p| value(p)) {
            if seen.insert(color.color.hex()) {
                found.add("", color);
            }
        }
    }
}

// ---------- Adobe files: big-endian, with names in UTF-16 ----------

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], StoreError> {
        let (head, rest) = self.0.split_at_checked(n).ok_or_else(invalid)?;
        self.0 = rest;
        Ok(head)
    }
    fn u16(&mut self) -> Result<u16, StoreError> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, StoreError> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f64, StoreError> {
        let v = f32::from_be_bytes(self.take(4)?.try_into().unwrap());
        if v.is_finite() {
            Ok(f64::from(v))
        } else {
            Err(invalid())
        }
    }
    /// `units` UTF-16 units, the last of which may be the closing zero.
    fn name(&mut self, units: usize) -> Result<String, StoreError> {
        let units: Vec<u16> = self
            .take(units.checked_mul(2).ok_or_else(invalid)?)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_be_bytes(*b))
            .take_while(|u| *u != 0)
            .collect();
        Ok(String::from_utf16_lossy(&units))
    }
}

/// Ink values have no screen color of their own without a printer's profile: this is the plain
/// conversion the picker shows as "CMYK ≈".
fn ink(found: &mut Import, name: &str, c: [f64; 4]) {
    let c = c.map(|v| v.clamp(0., 1.) * 100.);
    if let Some(color) = css_color::read(&format!("cmyk({}% {}% {}% {}%)", c[0], c[1], c[2], c[3]))
    {
        found.converted += 1;
        found.add(name, color);
    }
}

/// Adobe Swatch Exchange, from Illustrator, InDesign and Photoshop.
fn ase(bytes: &[u8], found: &mut Import) -> Result<(), StoreError> {
    let mut file = Bytes(bytes);
    if file.take(4)? != b"ASEF" {
        return Err(invalid());
    }
    file.u32()?;
    for _ in 0..file.u32()? {
        // A file cut short keeps the colors before the cut.
        let Ok(kind) = file.u16() else { break };
        let size = file.u32()? as usize;
        let mut block = Bytes(file.take(size)?);
        if kind != 1 {
            continue;
        }
        let units = block.u16()?.into();
        let name = block.name(units)?;
        match block.take(4)? {
            b"RGB " => {
                let c = [block.f32()?, block.f32()?, block.f32()?].map(|v| v.clamp(0., 1.));
                let text = format!("color(srgb {} {} {})", c[0], c[1], c[2]);
                found.add(&name, css_color::read(&text).ok_or_else(invalid)?);
            }
            b"CMYK" => {
                let c = [block.f32()?, block.f32()?, block.f32()?, block.f32()?];
                ink(found, &name, c);
            }
            b"LAB " => {
                let (l, a, b) = (block.f32()?, block.f32()?, block.f32()?);
                let text = format!("lab({} {a} {b})", l.clamp(0., 1.) * 100.);
                found.add(&name, css_color::read(&text).ok_or_else(invalid)?);
            }
            b"Gray" => {
                let g = block.f32()?.clamp(0., 1.);
                let text = format!("color(srgb {g} {g} {g})");
                found.add(&name, css_color::read(&text).ok_or_else(invalid)?);
            }
            other => found.skip(&format!("{name}: {}", String::from_utf8_lossy(other))),
        }
    }
    Ok(())
}

/// Photoshop swatches: a list without names, then, since Photoshop 5, the same list with them.
fn aco(bytes: &[u8], found: &mut Import) -> Result<(), StoreError> {
    let mut file = Bytes(bytes);
    let mut version = file.u16()?;
    if version == 1 {
        let count = usize::from(file.u16()?);
        let plain = file.take(count * 10)?;
        if file.0.starts_with(&[0, 2]) {
            version = file.u16()?;
        } else {
            let mut plain = Bytes(plain);
            for _ in 0..count {
                swatch(&mut plain, None, found)?;
            }
            return Ok(());
        }
    }
    if version != 2 {
        return Err(invalid());
    }
    for _ in 0..file.u16()? {
        let mut record = Bytes(file.take(10)?);
        let units = file.u32()? as usize;
        let name = file.name(units)?;
        swatch(&mut record, Some(name), found)?;
    }
    Ok(())
}
fn swatch(record: &mut Bytes, name: Option<String>, found: &mut Import) -> Result<(), StoreError> {
    let space = record.u16()?;
    let v = [record.u16()?, record.u16()?, record.u16()?, record.u16()?];
    let name = name.unwrap_or_default();
    let share = |v: u16| f64::from(v) / 65535. * 100.;
    let text = match space {
        // The high byte is the channel, whether the writer multiplied by 256 or by 257.
        0 => format!("rgb({} {} {})", v[0] >> 8, v[1] >> 8, v[2] >> 8),
        1 => format!(
            "hsv({} {}% {}%)",
            share(v[0]) * 3.6,
            share(v[1]),
            share(v[2])
        ),
        // Zero is full ink.
        2 => {
            ink(found, &name, v.map(|v| 1. - f64::from(v) / 65535.));
            return Ok(());
        }
        7 => format!(
            "lab({} {} {})",
            f64::from(v[0]) / 100.,
            f64::from(v[1].cast_signed()) / 100.,
            f64::from(v[2].cast_signed()) / 100.
        ),
        _ => {
            found.skip(&format!("{name}: color space {space}"));
            return Ok(());
        }
    };
    found.add(&name, css_color::read(&text).ok_or_else(invalid)?);
    Ok(())
}

// ---------- PickerHub's own JSON ----------

/// Reads a palette JSON exported by PickerHub (any version) as a new palette.
pub fn parse_palette(bytes: &[u8]) -> Result<Palette, StoreError> {
    let invalid = || {
        StoreError::invalid(
            "invalid_palette",
            "ملف اللوحة غير صالح. اختر ملف JSON صدّرته من PickerHub.",
        )
    };
    if bytes.len() > MAX_BYTES {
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
    refresh_automatic_names(p.colors.iter_mut(), true);
    Ok(p)
}

/// The incoming colors that `existing` does not already hold, compared case-insensitively.
pub fn unique_against(incoming: &Palette, existing: &[Swatch]) -> Vec<Swatch> {
    let mut seen: HashSet<String> = existing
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{PALETTE_FORMATS, palette, palette_bytes};

    fn read(file: &str, text: &str) -> Vec<(String, String)> {
        let found = import_file(file, text.as_bytes()).unwrap_or_else(|e| panic!("{file}: {e:?}"));
        found
            .palette
            .colors
            .into_iter()
            .map(|c| (c.name, c.hex))
            .collect()
    }
    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(n, h)| (n.to_string(), h.to_string()))
            .collect()
    }

    /// The audit's cases (F6): each of these lost colors without a word, or refused the file.
    #[test]
    fn an_ordinary_style_sheet_is_read_and_says_what_it_left_out() {
        let css = "/* Brand */\n:root {\n  /* main; the blue */ --brand: #336699;\n  --radius: 8px;\n  \
                   --soft: rgb(135 206 235); --deep: oklch(40% 0.1 250);\n  --veil: #33669980;\n  \
                   --z: 100; --logo: url(\"data:image/png;base64,AA==\");\n  --link: var(--brand);\n  \
                   --last: #c8553d\n}\n.dark { --brand: #87CEEB }";
        let found = import_file("site.css", css.as_bytes()).unwrap();
        let names: Vec<&str> = found
            .palette
            .colors
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(
            names,
            ["brand", "soft", "deep", "veil", "link", "last", "brand"]
        );
        let hex = |i: usize| found.palette.colors[i].hex.as_str();
        assert_eq!((hex(0), hex(1), hex(3)), ("#336699", "#87CEEB", "#336699"));
        assert_eq!((hex(4), hex(5), hex(6)), ("#336699", "#C8553D", "#87CEEB"));
        assert_eq!(found.translucent, 1);
        assert_eq!(found.skipped_count, 3, "{:?}", found.skipped);
        assert!(found.skipped.contains(&"--radius: 8px".to_string()));
        assert!(found.skipped.contains(&"--z: 100".to_string()));
        assert_eq!(found.palette.name, "site");
    }
    #[test]
    fn sass_less_and_channel_only_themes_are_read() {
        assert_eq!(
            read(
                "a.scss",
                "// $old: #000000;\n$brand: #369 !default;\n$alias: $brand;\n$map: (\n  ok: #00ff00,\n  \"warn\": rgb(255, 165, 0),\n);"
            ),
            pairs(&[
                ("brand", "#336699"),
                ("alias", "#336699"),
                ("map-ok", "#00FF00"),
                ("map-warn", "#FFA500")
            ])
        );
        assert_eq!(read("a.less", "@ink: #111;"), pairs(&[("ink", "#111111")]));
        assert_eq!(
            read(
                "theme.css",
                "@layer base { :root { --background: 0 0% 100%; --primary: 210 50% 40%; } }"
            ),
            pairs(&[("background", "#FFFFFF"), ("primary", "#336699")])
        );
    }
    #[test]
    fn a_sheet_without_variables_gives_its_colors_once() {
        let css = "a { color: #336699; border: 1px solid #ccc }\nb { background: linear-gradient(90deg, #336699, rgb(200 85 61 / 50%)); color: inherit }";
        let hexes: Vec<String> = read("page.css", css).into_iter().map(|c| c.1).collect();
        assert_eq!(hexes, ["#336699", "#CCCCCC", "#C8553D"]);
        assert_eq!(
            import_file("x.css", b"a { margin: 0 }").unwrap_err().code(),
            "no_colors"
        );
    }
    #[test]
    fn tokens_and_plain_json_are_read() {
        let json = r##"{"colors": {"brand": {"$type": "color", "$value": "#336699"},
            "alias": {"$value": "{colors.brand}"},
            "wide": {"$value": {"colorSpace": "oklch", "components": [0.7, 0.1, 200]}},
            "gap": {"$type": "dimension", "$value": "8px"}},
            "old": {"red": {"value": "#C8553D", "type": "color"}},
            "gray": {"100": "#EEEEEE", "note": "plain"}}"##;
        let found = import_file("tokens.json", json.as_bytes()).unwrap();
        let hexes: Vec<(&str, &str)> = found
            .palette
            .colors
            .iter()
            .map(|c| (c.name.as_str(), c.hex.as_str()))
            .collect();
        assert!(hexes.contains(&("colors-alias", "#336699")), "{hexes:?}");
        assert!(hexes.contains(&("colors-wide", "#40B1B7")), "{hexes:?}");
        assert!(hexes.contains(&("old-red", "#C8553D")), "{hexes:?}");
        assert!(hexes.contains(&("gray-100", "#EEEEEE")), "{hexes:?}");
        assert_eq!(found.skipped, ["colors-gap: \"8px\""]);
    }
    /// The audit's case (Q7): the app could not read most of what it writes.
    #[test]
    fn every_format_the_app_writes_comes_back() {
        let p = Palette {
            name: "Brand".into(),
            colors: vec![
                Swatch::from_hex("#87CEEB"),
                Swatch {
                    name: "=SUM(A1), \"x\" <b>".into(),
                    ..Swatch::from_hex("#C8553D")
                },
            ],
            ..Palette::default()
        };
        for format in PALETTE_FORMATS {
            let bytes = palette_bytes(&p, format).unwrap();
            let file = format!("Brand.{format}");
            let found = import_file(&file, &bytes).unwrap_or_else(|e| panic!("{file}: {e:?}"));
            assert_eq!(found.skipped_count, 0, "{file}: {:?}", found.skipped);
            let hexes: Vec<&str> = found.palette.colors.iter().map(|c| &*c.hex).collect();
            if format == "scale.css" {
                assert_eq!(hexes.len(), 22);
                assert_eq!(found.converted, 0, "every step of a scale fits sRGB");
                continue;
            }
            assert_eq!(hexes, ["#87CEEB", "#C8553D"], "{file}");
            if !matches!(format, "css" | "scss" | "tailwind.css" | "aco") {
                let names: Vec<&str> = found.palette.colors.iter().map(|c| &*c.name).collect();
                assert_eq!(names[1], p.colors[1].name, "{file}");
            }
        }
        assert_eq!(
            import_file("b.txt", palette(&p, "txt").unwrap().as_bytes())
                .unwrap()
                .palette
                .name,
            "Brand"
        );
    }
    #[test]
    fn adobe_files_from_other_programs_are_read() {
        // One CMYK and one Lab swatch inside a group, as Illustrator writes them.
        let mut body = Vec::new();
        let mut blocks = 0u32;
        let mut block = |kind: u16, data: &[u8]| {
            blocks += 1;
            body.extend(kind.to_be_bytes());
            body.extend((data.len() as u32).to_be_bytes());
            body.extend(data);
        };
        let named = |name: &str, model: &[u8], values: &[f32]| {
            let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
            let mut out = (units.len() as u16).to_be_bytes().to_vec();
            out.extend(units.iter().flat_map(|u| u.to_be_bytes()));
            out.extend(model);
            out.extend(values.iter().flat_map(|v| v.to_be_bytes()));
            out.extend([0, 0]);
            out
        };
        block(0xC001, &[0, 1, 0, 0]);
        block(1, &named("Ink", b"CMYK", &[1., 0., 0., 0.]));
        block(1, &named("Lab", b"LAB ", &[0.5, 0., 0.]));
        block(1, &named("Spot", b"XXXX", &[0.]));
        block(0xC002, &[]);
        let mut file = b"ASEF\0\x01\0\0".to_vec();
        file.extend(blocks.to_be_bytes());
        file.extend(body);
        let found = import_file("print.ase", &file).unwrap();
        assert_eq!(found.palette.colors[0].hex, "#00FFFF");
        assert_eq!(found.palette.colors[1].hex, "#777777");
        assert_eq!((found.converted, found.skipped_count), (1, 1));

        // Photoshop writes both lists; the second one carries the names.
        let record = [0u16, 0x3333, 0x6666, 0x9999, 0]
            .map(u16::to_be_bytes)
            .concat();
        let mut file = [0, 1, 0, 1].to_vec();
        file.extend(&record);
        file.extend([0, 2, 0, 1]);
        file.extend(&record);
        file.extend([0, 0, 0, 3, 0, b'O', 0, b'k', 0, 0]);
        assert_eq!(
            import_file("p.aco", &file).unwrap().palette.colors[0].name,
            "Ok"
        );
        assert_eq!(
            import_file("p.aco", &file).unwrap().palette.colors[0].hex,
            "#336699"
        );
        for cut in 0..file.len() {
            let _ = import_file("p.aco", &file[..cut]);
        }
    }
    #[test]
    fn json_round_trip_and_dedupe() {
        let p = Palette {
            colors: vec![Swatch::from_hex("#87CEEB"), Swatch::from_hex("#111111")],
            ..Palette::default()
        };
        let back = parse_palette(palette(&p, "json").unwrap().as_bytes()).unwrap();
        assert_eq!(back.colors.len(), 2);
        assert_eq!(unique_against(&back, &p.colors[..1]).len(), 1);
        assert!(parse_palette(b"{\"name\":\"x\",\"colors\":[]}").is_err());
    }
}
