//! The built-in recognizer with the language data the app ships.
use pickerhub_ocr::{Error, Language, Layout, Recognizer};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(30);
/// What smoke-0.png and those after it say (crates/fonts/tests/fixtures).
const LINES: [&str; 9] = [
    "Image analysis",
    "Theme Forge",
    "Choose image",
    "Office file 01",
    "تحليل الصور",
    "مكتبة الألوان",
    "صانع السمات",
    "بني",
    "بنى",
];

fn data(name: &str) -> Vec<u8> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/resources/ocr");
    std::fs::read(dir.join(name)).unwrap()
}
fn open(language: Language) -> Recognizer {
    Recognizer::new(language, &data("eng.traineddata"), &data("ara.traineddata")).unwrap()
}
fn picture(name: &str) -> (Vec<u8>, usize, usize) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fonts/tests/fixtures");
    let gray = image::open(dir.join(name)).unwrap().to_luma8();
    let (w, h) = (gray.width() as usize, gray.height() as usize);
    (gray.into_raw(), w, h)
}
fn text(reader: &mut Recognizer, name: &str) -> String {
    let (gray, w, h) = picture(name);
    let stop = AtomicBool::new(false);
    let words = reader.read(&gray, w, h, Layout::Line, &stop, WAIT).unwrap();
    assert!(words.iter().all(|w| (0.0..=100.0).contains(&w.confidence)));
    let words: Vec<_> = words.iter().map(|w| w.text.as_str()).collect();
    words.join(" ")
}

#[test]
fn both_languages_read_in_logical_order() {
    let mut english = open(Language::English);
    let mut arabic = open(Language::Arabic);
    let mut right = 0;
    for (number, line) in LINES.iter().enumerate() {
        let is_arabic = line.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c));
        let reader = if is_arabic { &mut arabic } else { &mut english };
        right += (text(reader, &format!("smoke-{number}.png")) == *line) as usize;
    }
    // The matcher copes with a wrong letter; this only makes sure that both languages work.
    assert!(right >= 6, "{right} of {}", LINES.len());
}

/// The line finder finds nothing in a blank picture. Asked to read one line all the same, the network
/// makes letters up, which is why the engine reads only where it has found ink itself.
#[test]
fn a_picture_without_text_has_no_lines() {
    let stop = AtomicBool::new(false);
    let mut reader = open(Language::Mixed);
    let blank = vec![255u8; 300 * 80];
    assert!(reader.lines(&blank, 300, 80, &stop).unwrap().is_empty());
}

#[test]
fn bad_input_and_cancelling_are_errors_not_crashes() {
    let stop = AtomicBool::new(false);
    let mut reader = open(Language::English);
    let short = vec![0u8; 10];
    for (w, h) in [(300, 80), (0, 0), (1, 10), (usize::MAX, 2)] {
        let answer = reader.read(&short, w, h, Layout::Line, &stop, WAIT);
        assert!(matches!(answer, Err(Error::Size)));
    }
    let (gray, w, h) = picture("smoke-0.png");
    let cancelled = AtomicBool::new(true);
    let answer = reader.read(&gray, w, h, Layout::Line, &cancelled, WAIT);
    assert!(matches!(answer, Err(Error::Stopped)));
    // And it goes on working.
    assert!(reader.read(&gray, w, h, Layout::Line, &stop, WAIT).is_ok());
}

#[test]
fn damaged_language_data_is_refused() {
    let (eng, ara) = (data("eng.traineddata"), data("ara.traineddata"));
    assert!(Recognizer::new(Language::English, &[], &ara).is_err());
    assert!(Recognizer::new(Language::English, b"not language data", &ara).is_err());
    assert!(Recognizer::new(Language::Arabic, &eng, &ara).is_ok());
}
