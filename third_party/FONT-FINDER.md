# Font Finder: third-party work

| Part | Version | License | Its text |
| --- | --- | --- | --- |
| Tesseract | 5.5.1 | Apache-2.0 | `src-tauri/resources/ocr/LICENSE-tesseract.txt`, installed with the app |
| tessdata_fast (`eng`, `ara`) | commit `87416418…` | Apache-2.0 | the same file |
| Leptonica | 1.85.0 | BSD-2-Clause | `src-tauri/resources/ocr/LICENSE-leptonica.txt`, installed with the app |
| 26 open font families | google/fonts `ba5b6e57…` | OFL-1.1 (25), Apache-2.0 (1) | `src-tauri/resources/fonts/licenses`, installed with the app and saved beside a font that is saved |
| The expanded font pack, 140 families | the same revision | OFL-1.1 (138), Apache-2.0 (1), Ubuntu-font-1.0 (1) | inside the pack |
| harfrust, skrifa, read-fonts, font-types | see `Cargo.lock` | MIT or MIT/Apache-2.0 | their crates; checked by `cargo deny` |
| unicode-bidi, unicode-script | see `Cargo.lock` | MIT or Apache-2.0 | their crates; checked by `cargo deny` |

The font files are exactly as their projects publish them; `catalog/lock.json` holds the digest,
copyright line and source of each one. What was left out of and changed in Tesseract and Leptonica is
in `crates/ocr/vendor/README.md`.
