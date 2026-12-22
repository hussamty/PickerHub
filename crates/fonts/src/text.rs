//! What a transcription is made of: its scripts, its visual runs and the characters that count.
use serde::{Deserialize, Serialize};
use unicode_bidi::{BidiInfo, Level};
use unicode_script::{Script as Unicode, UnicodeScript};

/// The longest line the engine will shape. A longer one is cut by the caller, never here.
pub const MAX_CHARS: usize = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum Script {
    Latin,
    Arabic,
}
impl Script {
    pub fn of(ch: char) -> Option<Script> {
        match ch.script() {
            Unicode::Latin => Some(Script::Latin),
            Unicode::Arabic => Some(Script::Arabic),
            // Arabic and Persian digits are Common in Unicode, but only Arabic text uses them.
            _ if matches!(ch, '\u{660}'..='\u{669}' | '\u{6F0}'..='\u{6F9}' | '،' | '؛' | '؟' | '٪' | '٫' | '٬' | 'ـ') => {
                Some(Script::Arabic)
            }
            _ => None,
        }
    }
    /// The first script found in a text.
    pub fn of_any(text: &str) -> Option<Script> {
        text.chars().find_map(Script::of)
    }
}

/// Characters that steer layout and draw nothing.
pub fn invisible(ch: char) -> bool {
    matches!(ch, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{61C}' | '\u{AD}')
}

/// One line of text ready for shaping: control characters and doubled spaces removed, everything
/// else exactly as given.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut gap = false;
    for ch in text.chars() {
        if ch.is_whitespace() || ch == '\u{A0}' {
            gap = !out.is_empty();
        } else if (invisible(ch) && !matches!(ch, '\u{200C}' | '\u{200D}')) || ch.is_control() {
            continue;
        } else {
            if gap {
                out.push(' ');
                gap = false;
            }
            out.push(ch);
        }
    }
    out
}

/// A stretch of text one font would have been chosen for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub script: Script,
    /// Byte offsets in the cleaned text, in logical order.
    pub start: usize,
    pub end: usize,
}

/// The scripts in logical order. Spaces, digits and punctuation go with the run before them, and
/// with the first run when they open the line, so a number stays with its neighbour.
pub fn runs(text: &str) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for (at, ch) in text.char_indices() {
        let end = at + ch.len_utf8();
        match (Script::of(ch), out.last_mut()) {
            (Some(script), Some(last)) if last.script != script => out.push(Run {
                script,
                start: at,
                end,
            }),
            (_, Some(last)) => last.end = end,
            (Some(script), None) => out.push(Run {
                script,
                start: 0,
                end,
            }),
            (None, None) => {}
        }
    }
    // Digits and marks alone still need a face: they are read as Latin.
    if out.is_empty() && text.chars().any(|c| !c.is_whitespace()) {
        out.push(Run {
            script: Script::Latin,
            start: 0,
            end: text.len(),
        });
    }
    for run in &mut out {
        let body = &text[run.start..run.end];
        run.start += body.len() - body.trim_start().len();
        run.end = run.start + body.trim().len();
    }
    out
}

/// The script most letters belong to.
pub fn main_script(text: &str) -> Script {
    let count = |s| text.chars().filter(|c| Script::of(*c) == Some(s)).count();
    if count(Script::Arabic) > count(Script::Latin) {
        Script::Arabic
    } else {
        Script::Latin
    }
}

/// A run in visual order, left to right, with one direction and one script.
#[derive(Debug, PartialEq)]
pub struct Visual {
    pub start: usize,
    pub end: usize,
    pub rtl: bool,
    pub script: Script,
}

pub fn visual(text: &str) -> Vec<Visual> {
    if text.is_empty() {
        return Vec::new();
    }
    let base = match main_script(text) {
        Script::Arabic => Level::rtl(),
        Script::Latin => Level::ltr(),
    };
    // The first strong character settles the paragraph, as every toolkit does; the main script only
    // settles a line without one.
    let strong = text.chars().any(|c| Script::of(c).is_some());
    let info = BidiInfo::new(text, (!strong).then_some(base));
    let Some(paragraph) = info.paragraphs.first() else {
        return Vec::new();
    };
    let (levels, order) = info.visual_runs(paragraph, paragraph.range.clone());
    let mut out = Vec::new();
    for range in order {
        let rtl = levels[range.start].is_rtl();
        // A direction run can still hold two scripts (Arabic beside Hebrew-like marks, digits).
        let mut parts: Vec<Visual> = Vec::new();
        let default = if rtl { Script::Arabic } else { Script::Latin };
        for (i, ch) in text[range.clone()].char_indices() {
            let (at, end) = (range.start + i, range.start + i + ch.len_utf8());
            let script = Script::of(ch);
            match parts.last_mut() {
                Some(last) if script.is_none_or(|s| s == last.script) => last.end = end,
                _ => parts.push(Visual {
                    start: at,
                    end,
                    rtl,
                    script: script.unwrap_or(default),
                }),
            }
        }
        if rtl {
            parts.reverse();
        }
        out.extend(parts);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaning_keeps_what_is_drawn() {
        assert_eq!(clean("  Office\t file \u{200F}01\n"), "Office file 01");
        assert_eq!(clean("می\u{200C}شود"), "می\u{200C}شود");
        assert_eq!(clean("مكتبـة"), "مكتبـة");
    }
    #[test]
    fn numbers_stay_with_their_neighbour() {
        let text = "PickerHub 2 تحليل ٣ الصور";
        let found = runs(text);
        assert_eq!(found.len(), 2);
        assert_eq!(&text[found[0].start..found[0].end], "PickerHub 2");
        assert_eq!(&text[found[1].start..found[1].end], "تحليل ٣ الصور");
        assert_eq!(runs("2026")[0].script, Script::Latin);
        assert!(runs("  ").is_empty());
    }
    #[test]
    fn mixed_lines_come_back_in_visual_order() {
        let text = "صانع Theme السمات";
        let seen: Vec<_> = visual(text)
            .iter()
            .map(|v| (text[v.start..v.end].trim().to_string(), v.rtl))
            .collect();
        assert_eq!(
            seen,
            [
                ("السمات".to_string(), true),
                ("Theme".to_string(), false),
                ("صانع".to_string(), true)
            ]
        );
    }
}
