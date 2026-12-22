# Font Finder

Font Finder (مكتشف الخطوط) is the ninth tool, Ctrl+9 (⌘9 on macOS). It answers two questions about a
picture with text in it: which font is this, among the fonts on this computer and PickerHub's own; and
which open font can be used instead. It works for Arabic and English, offline, at no cost: no account,
no service, no download. The picture never leaves the computer and is never saved.

It compares what it has. A typeface that is neither installed, nor in the open catalog, nor added by
hand cannot be named, and the page then says so and offers the nearest open ones.

## Using it

1. **A picture.** Choose, paste (Ctrl+V) or drop a PNG, JPEG or WebP, or try the built-in example.
   **Capture text region** takes a part of the screen. **Find fonts in this image**, in Image Analysis
   and in Theme Forge's draft, brings the picture that is open there.
2. **A line.** Each line found is offered as a region. Click one, draw another round exactly one line,
   or press **New region** and place it with the arrow keys (Shift sizes it, Ctrl moves faster, Enter
   reads it again, Delete removes it).
3. **The text.** Correct any wrong letter: the match is only as good as the text. What is typed always
   wins over what was read, and the match runs again by itself.
4. **The answer.** *Most likely* appears only when the evidence is strong; otherwise the page says that
   several fonts are close, that the font is probably not here, or that the picture does not show
   enough, and why. Compare the letters side by side or laid over the picture.
5. **What next.** Copy the name or text, save an open font with its license, open its official page,
   see its code (CSS, Tailwind, Design Tokens, Flutter), or use it in a theme.

| Try | With | Expect |
| --- | --- | --- |
| English | the built-in example, the lower line | Montserrat |
| Arabic | the built-in example, the upper line | Amiri |
| Both in one line | `crates/fonts/tests/fixtures/smoke-mixed.png` | a result for each script |
| Not here | a picture in any commercial typeface that is not installed | no name with confidence, up to three open alternatives |

`tests/font_finder.py` does all four by itself, with a typeface made up for the test as the last.

## How it works

```
picture ─ decoded once, turned upright ─ kept in memory, compressed, by an opaque name
   └ region at its original pixels
        └ ink.rs      how much ink each pixel holds, whatever the colors, polarity or ground
           ├ reader.rs   several quick readings (Tesseract), joined across scripts by position
           └ matcher.rs  every face that can write the text: shaped, drawn and compared, twice
                └ verdict.rs   how far the ranking can be believed, for each script on its own
```

- **Reading** uses Tesseract 5's network, compiled in, with pinned English and Arabic data. The matcher
  settles close readings by drawing them. Letters are never normalized: ي and ى are different.
- **Matching** shapes the exact text with HarfBuzz's rules (harfrust), draws it (skrifa outlines, our own
  exact coverage) and compares the drawing with the ink. There is no trained network and no file name,
  font name or OCR hint in it. A face that lacks a letter is left out rather than drawn with a fallback.
  Every face is compared at a small size; the best are compared closely, word by word, and a variable
  font's weight, width and slant are refined inside their real ranges.
- **One line, two scripts:** each script is ranked on its own evidence. A family that explains both is
  mentioned as such.
- **The verdict** weighs the score, the lead over the next family, the letters' height and their number.
  The page never shows a percentage. Several families can share the same Latin or Arabic letters
  (`catalog/kin.json`); then none of them is called certain.

`crates/fonts` holds all of this without a window. The app runs it in **a process of its own**, the same
executable started with `--font-engine`, spoken to over its pipes. It starts when Font Finder first needs
it and leaves after 90 quiet seconds, so the color tools pay nothing for it, a crash in an image or font
parser ends one job only, and its memory goes back to the system.

## Data

| What | Where | Until |
| --- | --- | --- |
| The original picture | memory, compressed; one for each of Font Finder, Image Analysis and Theme Forge | it is replaced or closed, the app closes, or an hour passes untouched |
| A screen still for region capture | memory of the overlay windows | the choice is made or cancelled. A file the desktop portal made for us is deleted |
| Text, regions, results | memory | the picture closes |
| The index of font files | `<library folder>/fonts/index.json` | it is rebuilt. Paths, dates and names from the files; no pictures or text |
| Imported sources | `<library folder>/fonts/sources.json`; packs in `packs/` | they are removed in **Fonts** |
| A theme's fonts | the library: names, style, axes, digest; never a path or a font file | they are removed; undo, redo and backups include them |

Nothing is sent anywhere. The only way out is a button that opens a font's official page or download in
the browser, and only for an address recorded in the reviewed catalog. Logs hold no names, paths, text
or pictures. Fonts are never installed in the system.

## Licenses

A font is *verified open* only when its file's SHA-256 is in `trusted.json`, which was made from the
reviewed lock. A name, an installation or what the file says about itself never makes it so: an
altered copy of an open font counts as unknown. Only verified fonts can be saved, always with their license
text, and only they appear as alternatives, up to three. "Similar" is never called "identical", and
the reader is told to check any other font's license with its publisher.

## Fonts it knows

- **Built in:** 26 open families in 55 files (13 of them Arabic).
- **On the computer:** the system's and the user's font folders, read where they are.
- **Added** in **Fonts → Add fonts:** a PickerHub pack (`.phfonts`), a font file or a folder. Files and
  folders are read in place; if one goes missing it says so. A pack is untrusted input: its size, paths
  and every digest are checked in a temporary folder before it is moved into place whole.

The expanded pack has 140 families in 340 files (43.3 MB). It is not attached to a release yet; build it
as below and share the file.

## Theme fonts

A theme may have a font for headings and for body text, separately for Arabic and English (Theme Forge,
the **Fonts** panel). They are optional and reversible, no color rule looks at them, and a theme without
them is stored and exported exactly as before. With them, CSS, Tailwind v4 and Design Tokens gain a
typography part, and Flutter text styles and a `pubspec.yaml` part become available. No export links to a
hosted font, names a local path or makes up a size. A font file is named only when its license is known;
otherwise the code says that you must supply it.

## Capturing a region of the screen

| System | How | Verified |
| --- | --- | --- |
| Linux, X11 | the desktop is read directly, a rectangle is drawn on the still | in the real app, `tests/region_capture.py` |
| Linux, Wayland | a screen-sharing session already open for the live lens is used; otherwise the desktop portal is asked for one picture | the portal through a stand-in; live sharing on a real desktop not verified |
| Windows | as on X11, through GDI | compiled only, not run |
| macOS | the system's own region picker; needs screen recording permission | compiled only, not run |

## Limits

- One line at a time, read level or slightly tilted. Curved, warped, heavily decorated or handwritten
  lettering is not what it is for.
- Short words, letters under about 11 pixels high, low contrast and letters cut off lower what can be
  known; the page says which applies.
- Automatic reading is weaker for Arabic than for English, above all in hard pictures. Correcting the text
  restores most of it (docs/font-finder-benchmark.md has the figures).
- Letter spacing, kashida and effects such as outlines or shadows are only partly allowed for.
- Weight is an estimate. The style named is one that exists in the file; no bold or slant is made up.
- Families published under two names with the same letters cannot be told apart.

## Upkeep

The catalog is made by hand, from one pinned revision of google/fonts, and never by the app:

```bash
python3 scripts/font_catalog.py fetch
```

```bash
python3 scripts/font_catalog.py lock
```

```bash
python3 scripts/font_catalog.py starter
```

```bash
python3 scripts/font_catalog.py pack
```

```bash
python3 scripts/font_catalog.py check --links
```

`catalog/selection.json` chooses the families, `catalog/lock.json` is what was reviewed and belongs in
the same commit, and `catalog/kin.json` lists families with the same letters
(`cargo run --release -p pickerhub-fonts --example font_bench -- kin …`). After changing the starter
set, run the tests and the benchmark again. The pack's bytes depend only on the lock.

The recognizer's sources and how to update them: `crates/ocr/vendor/README.md`. A C++ compiler is
needed to build the app; nothing else is.

## Tests

| What | Command |
| --- | --- |
| Engine: ink, matching, fonts, collections, packs, licenses, index | `cargo test -p pickerhub-fonts` |
| Recognizer | `cargo test -p pickerhub-ocr` |
| The engine's process and the app's commands | `cargo test -p pickerhub-app` |
| Theme fonts in the library and the exports | `cargo test -p pickerhub -p pickerhub-store` |
| The page, end to end | `xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/font_finder.py` |
| Region capture | `dbus-run-session -- xvfb-run -a -s '-screen 0 1400x900x24' /usr/bin/python3 tests/region_capture.py` |
| The expanded pack | `xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/font_pack.py` |

Speed and memory, against another build: `tests/launch_compare.py`, `tests/interaction_compare.py` and
`tests/font_memory.py` say how at their top.

The page tests need the QA build: `npm --prefix ui run build`, then
`cargo build -p pickerhub-app --features custom-protocol,qa`.

The recognition benchmark (Pillow with raqm, numpy and Google Chrome are needed to draw its pictures):

```bash
python3 scripts/font_benchmark.py --split calibration
```

```bash
python3 scripts/font_report.py target/font-bench/calibration --exhaustive
```

```bash
cargo run --release -p pickerhub-fonts --example font_bench -- speed target/font-bench/calibration/manifest.json /usr/share/fonts
```

`dev` and `calibration` are for work on the engine and for fitting the limits in `verdict.rs`. `heldout`
is for a final measurement: once looked at, it is spent, and a new one needs new phrases and a new
seed. Results and failures: docs/font-finder-benchmark.md.
