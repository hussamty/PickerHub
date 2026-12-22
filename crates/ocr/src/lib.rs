//! Local text recognition for English and Arabic: Tesseract 5's LSTM engine, compiled into the app
//! from the sources in `vendor` and read with pinned language data the caller supplies. Nothing is
//! looked up on the system: no executable, library, PATH or tessdata folder.
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Which languages a recognition reads. Mixed runs both models over the same words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    English,
    Arabic,
    Mixed,
}
impl Language {
    fn code(self) -> &'static CStr {
        match self {
            Language::English => c"eng",
            Language::Arabic => c"ara",
            Language::Mixed => c"ara+eng",
        }
    }
}

/// How the pixels are laid out, by Tesseract's page segmentation numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Layout {
    /// A whole picture: find the columns and lines first.
    Page = 3,
    /// Scattered text in no particular order (screens, posters).
    Sparse = 11,
    /// One line, treated as such whatever the layout analysis thinks.
    Line = 7,
    /// A few lines in one block.
    Block = 6,
    /// One line handed straight to the recognizer, with no layout step to lose it.
    Raw = 13,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// Logical order, as typed.
    pub text: String,
    /// 0 to 100, Tesseract's own scale. It says nothing about the font.
    pub confidence: f32,
    /// Left, top, right, bottom in the given image.
    pub rect: [i32; 4],
    pub line: usize,
    /// The line's baseline, x1, y1, x2, y2.
    pub baseline: [i32; 4],
    pub rtl: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The language data is missing or damaged.
    Data,
    /// Cancelled, or out of time.
    Stopped,
    /// The image is empty or larger than [`MAX_PIXELS`].
    Size,
    Failed,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Data => "language data unavailable",
            Error::Stopped => "stopped",
            Error::Size => "image size out of range",
            Error::Failed => "recognition failed",
        })
    }
}
impl std::error::Error for Error {}

/// Recognition never needs more: callers scale a picture down first.
pub const MAX_PIXELS: usize = 16_000_000;

#[repr(C)]
struct RawData {
    name: *const c_char,
    bytes: *const u8,
    size: usize,
}
#[repr(C)]
struct RawWord {
    text: *const c_char,
    confidence: f32,
    rect: [c_int; 4],
    line: c_int,
    baseline: [c_int; 4],
    rtl: c_int,
}
unsafe extern "C" {
    fn ph_ocr_open(data: *const RawData, count: usize, language: *const c_char) -> *mut c_void;
    fn ph_ocr_close(handle: *mut c_void);
    fn ph_ocr_run(
        handle: *mut c_void,
        gray: *const u8,
        width: c_int,
        height: c_int,
        stride: c_int,
        mode: c_int,
        resolution: c_int,
        layout_only: c_int,
        cancelled: *const u8,
        milliseconds: c_int,
        emit: extern "C" fn(*mut c_void, *const RawWord),
        user: *mut c_void,
    ) -> c_int;
}

/// A loaded recognizer for one [`Language`]. It keeps its model in memory (about 15 MB) until
/// dropped.
pub struct Recognizer {
    handle: *mut c_void,
}
// SAFETY: a TessBaseAPI may move between threads; `&mut self` keeps its use to one at a time.
unsafe impl Send for Recognizer {}
// SAFETY: a shared reference gives access to nothing: every method takes `&mut self`.
unsafe impl Sync for Recognizer {}
impl Drop for Recognizer {
    fn drop(&mut self) {
        // SAFETY: the handle came from ph_ocr_open and is closed once.
        unsafe { ph_ocr_close(self.handle) }
    }
}

extern "C" fn collect(user: *mut c_void, word: *const RawWord) {
    // SAFETY: `user` is the Vec passed to ph_ocr_run below, and `word` lives for this call.
    let (out, w) = unsafe { (&mut *user.cast::<Vec<Word>>(), &*word) };
    out.push(Word {
        text: unsafe { CStr::from_ptr(w.text) }
            .to_string_lossy()
            .trim()
            .to_string(),
        confidence: w.confidence,
        rect: w.rect,
        line: w.line.max(0) as usize,
        baseline: w.baseline,
        rtl: w.rtl != 0,
    });
}

impl Recognizer {
    /// `english` and `arabic` are the contents of `eng.traineddata` and `ara.traineddata`.
    pub fn new(language: Language, english: &[u8], arabic: &[u8]) -> Result<Self, Error> {
        let names = [c"eng", c"ara"];
        let data = [english, arabic];
        let wanted = match language {
            Language::English => 0..1,
            Language::Arabic => 1..2,
            Language::Mixed => 0..2,
        };
        let raw: Vec<RawData> = wanted
            .map(|i| RawData {
                name: names[i].as_ptr(),
                bytes: data[i].as_ptr(),
                size: data[i].len(),
            })
            .collect();
        if raw.iter().any(|d| d.size < 1024) {
            return Err(Error::Data);
        }
        let code = CString::from(language.code());
        // SAFETY: every pointer is valid for the call; the engine copies the data it keeps.
        let handle = unsafe { ph_ocr_open(raw.as_ptr(), raw.len(), code.as_ptr()) };
        if handle.is_null() {
            return Err(Error::Data);
        }
        Ok(Self { handle })
    }

    /// Reads dark text on a light ground (the caller settles polarity), 8 bits a pixel. Only for a
    /// picture with text in it: from a blank one it can make letters up.
    pub fn read(
        &mut self,
        gray: &[u8],
        width: usize,
        height: usize,
        layout: Layout,
        cancelled: &AtomicBool,
        limit: Duration,
    ) -> Result<Vec<Word>, Error> {
        self.run(gray, width, height, layout, false, cancelled, limit)
    }
    /// The text lines of a picture, without reading them: each comes back with an empty text.
    pub fn lines(
        &mut self,
        gray: &[u8],
        width: usize,
        height: usize,
        cancelled: &AtomicBool,
    ) -> Result<Vec<Word>, Error> {
        let limit = Duration::from_secs(20);
        self.run(gray, width, height, Layout::Sparse, true, cancelled, limit)
    }
    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        gray: &[u8],
        width: usize,
        height: usize,
        layout: Layout,
        layout_only: bool,
        cancelled: &AtomicBool,
        limit: Duration,
    ) -> Result<Vec<Word>, Error> {
        let pixels = width.checked_mul(height).ok_or(Error::Size)?;
        if width < 3 || height < 3 || pixels > MAX_PIXELS || gray.len() < pixels {
            return Err(Error::Size);
        }
        let mut words: Vec<Word> = Vec::new();
        // SAFETY: the pixels, the flag and the vector outlive the call, and the size was checked.
        let code = unsafe {
            ph_ocr_run(
                self.handle,
                gray.as_ptr(),
                width as c_int,
                height as c_int,
                width as c_int,
                layout as c_int,
                150,
                layout_only as c_int,
                cancelled.as_ptr().cast(),
                limit.as_millis().min(120_000) as c_int,
                collect,
                (&raw mut words).cast(),
            )
        };
        match code {
            0 => Ok(words),
            1 => Err(Error::Stopped),
            _ => Err(Error::Failed),
        }
    }
}
