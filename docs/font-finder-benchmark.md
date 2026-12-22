# Font Finder: recognition benchmark

## Frozen before the held-out pictures were made (2026-12-22)

- Limits in `crates/fonts/src/verdict.rs`, fitted on the development and calibration splits only. "Most
  likely" needs an estimated chance of 0.85.
- Targets, for each script on its own, on clean lines of fonts that are in the catalog: with the text
  known, at least 90% first and 97% within the first five; fully automatic, at least 90% within the
  first five. Families that were taken out of the index may be named with confidence in at most 5% of
  their pictures.
- Least coverage, so that never being sure cannot pass: of the clean lines with the text known, at least
  50% (English) and 70% (Arabic) must be answered with "Most likely". Calibration gave 78% and 93%.
- A style counts as right when its slant is right and its weight is within 60 units, for static and
  variable fonts alike.
- SHA-256 of the engine's sources, `cat crates/fonts/src/*.rs | sha256sum`:
  `079cb337dae4b248c5a530e46328bc01d0dd4121fc52974160405f0bec704f64`

The figures below are the first and only measurement on the held-out pictures. Nothing in the engine or
in its limits was changed after it.

## The pictures

816 synthetic pictures, seed 20260719, drawn from the locked open fonts by two engines the app does not
use: Chrome 159 (Skia) and FreeType 2.14.3 with HarfBuzz 14.5.0 through Pillow. The held-out split has its
own 40 phrases for each script, layouts and random stream.

| | English | Arabic |
| --- | --- | --- |
| Known font, clean | 200 lines, 103 families | 200 lines, 37 families |
| Known font, challenging: JPEG, rescaled, photo or gradient behind, faint, outline, shadow, tilted, shapes | 100, 95 families | 100, 37 families |
| Font taken out of the index, with every family that shares its letters | 80, 80 families | 80, 37 families |
| Designs with an English and an Arabic font | 44 pictures: 30 on two lines, 14 on one | the same |
| No text at all | 12 pictures | |

**No real-world photographs or screenshots with a known answer are in this set.** The figures say how
the engine does on rendered text, clean and damaged; they do not promise the same for photographs of
signs, packaging or lettering that was drawn by hand. The families are those of the open catalog, so
the figures do not speak for commercial fonts either.

Three ways of measuring: **known text** gives the engine the text (what a corrected line gets); **OCR on
the known crop** lets it read; **automatic** starts from the whole picture. Failures, unread pictures and
abstentions stay in every denominator.

## Targets

| | English | Arabic | Target |
| --- | --- | --- | --- |
| Known text, clean: top 1 | 198/200 (99.0%) | 200/200 (100.0%) | at least 90% |
| Known text, clean: top 5 | 200/200 (100.0%) | 200/200 (100.0%) | at least 97% |
| Automatic, clean: top 5 | 197/200 (98.5%) | 194/200 (97.0%) | at least 90% |
| Absent, automatic: named with confidence | 2/80 (2.5%) | 1/80 (1.2%) | at most 5% |
| Known text, clean: confident | 158/200 (79.0%) | 188/200 (94.0%) | at least 50% / 70% |

All of them are met, for each script on its own.

## Full results

### English

| | Lines | Top 1 | Top 3 | Top 5 | Style right | Letters misread | "Most likely" | of those, right |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Known text, clean | 200 | 99.0% | 99.5% | 100.0% | 95.0% | – | 158 | 158 |
| Known text, challenging | 100 | 92.0% | 97.0% | 98.0% | 71.0% | – | 64 | 63 |
| Known text, designs, two lines | 30 | 100.0% | 100.0% | 100.0% | 100.0% | – | 23 | 23 |
| Known text, designs, one line | 14 | 64.3% | 64.3% | 64.3% | 64.3% | – | 8 | 8 |
| OCR on the known crop, clean | 200 | 97.0% | 98.0% | 98.5% | 93.0% | 0.9% | 155 | 155 |
| OCR on the known crop, challenging | 100 | 90.0% | 95.0% | 97.0% | 70.0% | 0.9% | 63 | 62 |
| OCR on the known crop, designs, two lines | 30 | 100.0% | 100.0% | 100.0% | 100.0% | 3.2% | 24 | 24 |
| OCR on the known crop, designs, one line | 14 | 92.9% | 92.9% | 92.9% | 92.9% | 13.1% | 9 | 9 |
| Automatic, clean | 200 | 97.0% | 98.0% | 98.5% | 93.0% | 0.9% | 155 | 155 |
| Automatic, challenging | 100 | 90.0% | 94.0% | 96.0% | 69.0% | 1.4% | 60 | 59 |
| Automatic, designs, two lines | 30 | 96.7% | 96.7% | 96.7% | 96.7% | 6.0% | 21 | 21 |
| Automatic, designs, one line | 14 | 85.7% | 85.7% | 85.7% | 85.7% | 13.1% | 9 | 9 |

Lines found by themselves: 200/200 (100.0%) clean, 100/100 (100.0%) challenging. Read without a single wrong letter: 191/200 (95.5%) and 91/100 (91.0%). Error of the weight, when the family is right: median 0 and 90th percentile 50 units clean, 20 and 130 challenging.

### Arabic

| | Lines | Top 1 | Top 3 | Top 5 | Style right | Letters misread | "Most likely" | of those, right |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Known text, clean | 200 | 100.0% | 100.0% | 100.0% | 94.0% | – | 188 | 188 |
| Known text, challenging | 100 | 99.0% | 99.0% | 99.0% | 87.0% | – | 86 | 86 |
| Known text, designs, two lines | 30 | 100.0% | 100.0% | 100.0% | 93.3% | – | 29 | 29 |
| Known text, designs, one line | 14 | 64.3% | 64.3% | 71.4% | 64.3% | – | 9 | 9 |
| OCR on the known crop, clean | 200 | 96.5% | 97.0% | 97.5% | 91.0% | 5.5% | 171 | 171 |
| OCR on the known crop, challenging | 100 | 92.0% | 93.0% | 94.0% | 80.0% | 6.8% | 78 | 78 |
| OCR on the known crop, designs, two lines | 30 | 96.7% | 96.7% | 96.7% | 90.0% | 6.3% | 28 | 28 |
| OCR on the known crop, designs, one line | 14 | 71.4% | 71.4% | 71.4% | 64.3% | 30.6% | 10 | 10 |
| Automatic, clean | 200 | 95.5% | 97.0% | 97.0% | 90.0% | 5.1% | 175 | 175 |
| Automatic, challenging | 100 | 89.0% | 90.0% | 91.0% | 77.0% | 8.8% | 77 | 77 |
| Automatic, designs, two lines | 30 | 80.0% | 80.0% | 83.3% | 73.3% | 20.4% | 23 | 23 |
| Automatic, designs, one line | 14 | 71.4% | 71.4% | 71.4% | 64.3% | 30.6% | 10 | 10 |

Lines found by themselves: 200/200 (100.0%) clean, 99/100 (99.0%) challenging. Read without a single wrong letter: 163/200 (81.5%) and 66/100 (66.0%). Error of the weight, when the family is right: median 0 and 90th percentile 30 units clean, 0 and 70 challenging.

### Fonts that are not there

| Automatic | English | Arabic |
| --- | --- | --- |
| Wrongly called "most likely" | 2/80 (2.5%) | 1/80 (1.2%) |
| An open alternative offered | 80/80 (100.0%) | 78/80 (97.5%) |
| At least one judged similar or closer | 73/80 (91.2%) | 63/80 (78.8%) |
| … whose lines also run within 10% of the width | 69/80 (86.2%) | 60/80 (75.0%) |

Whether an alternative is useful was measured by the letters' likeness and the line's width, not by asking
people.

### The shortlist

Matching first compares every face at a small size and then only the best closely. Comparing every face
closely instead gives the same first place: 290/300 against 290/300 in English and 299/300 against
299/300 in Arabic; no answer is lost to the shortlist.

## Where it fails

- **Sure and wrong**, automatic: Noto Sans (removed) taken for Open Sans, Bebas Neue (removed) for Bricolage
  Grotesque, Caladea for Bitter, Qahiri (removed) for Reem Kufi. One picture each, 4 of 760 lines.
- **Arabic reading.** All 15 automatic Arabic lines whose font is not among the first five had misread
  letters. Noto Nastaliq Urdu, Gulzar and Qahiri, which are calligraphic or geometric display faces, are
  read worst; with the text known every clean Arabic line is right.
- **English families of one kind**, with a letter or two misread, are the three clean misses: Hind for Inter,
  DM Serif Display for Source Serif 4, Abril Fatface for Playfair Display.
- **English and Arabic on one line** is the weakest case: with the text alone and nothing read, the split
  between the scripts is guessed from widths, and 64% are right. In the app the picture is always read
  first and a corrected text uses those places, which is the OCR row (93% English, 71% Arabic).
- **Style** is right less often than family in damaged pictures (71% English, 87% Arabic): outlines, blur and
  faint text change how heavy letters look.
- **Pictures without text**: 3 of 12 gave one false line each. It is offered as a region, not as an answer.

## Speed

On an Intel Core i7-9750H (6 cores, 12 threads, 14 GiB RAM), Linux 7.0, release build, one 1200 × 200 line
against 504 faces, 40 warm lines for each script after a first one:

| | Faces able to write the text | Median | 95th percentile | Slowest | The first |
| --- | --- | --- | --- | --- | --- |
| English, text known | 496 | 337 ms | 451 ms | 647 ms | 349 ms |
| English, with reading | 496 | 401 ms | 606 ms | 697 ms | 393 ms |
| Arabic, text known | 86 | 112 ms | 169 ms | 222 ms | 199 ms |
| Arabic, with reading | 86 | 169 ms | 267 ms | 304 ms | 372 ms |
| Arabic, 544 Arabic faces, text known | 544 | 172 ms | 282 ms | 296 ms | 298 ms |
| Arabic, 544 Arabic faces, with reading | 544 | 235 ms | 514 ms | 603 ms | 609 ms |

The goals were 1 s with the text known and 2.5 s with reading, against 500 faces of the script; both are
met. Only 86 of the 504 faces have Arabic letters, and the open catalog has no 500 Arabic faces, so the
last two rows read the same fonts eight times over: every copy is compared, but they are not 500 different
designs. "The first" opens the recognizer; it does not include starting the engine or reading an unindexed
font folder, which the page shows as progress.

## What it costs the rest of the app

The same machine, release builds, the version before Font Finder and this one started in turn on Xvfb
(software rendering), WebKitGTK 2.52.6:

| | Before | After |
| --- | --- | --- |
| Start to workbench, 14 runs each | median 1767 ms, p95 1901 ms | median 1747 ms, p95 1965 ms |
| Idle memory (PSS, with WebKit), 5 runs | 348 MiB | 352 MiB |
| Idle processor | 0.0% | 0.0% |
| Moving between pages, 288 | median 25 ms, p95 33 ms | median 24 ms, p95 33 ms |
| Colors from a 1600 × 1200 image, 60 | median 104 ms, p95 114 ms | median 104 ms, p95 113 ms |
| Dragging the hue, 1044 frames | median 17 ms, p95 18 ms | median 17 ms, p95 18 ms |
| Eyedropper to the lens's first pixel, X11, 10 | median 287 ms, p95 291 ms | median 287 ms, p95 292 ms |
| The program | 8.9 MB | 14.3 MB |
| Debian package, development configuration | 4.0 MB | 18.4 MB |

The median start is within the budget of 5%; the p95 of 14 runs is one run and moved by 3%. The package
grows by 14.4 MB: the recognizer and its data, and 26 font families. The release configuration's package,
compressed harder, is 13.2 MB.

Over 50 rounds of replacing the picture, analyzing and cancelling (`tests/font_memory.py`) the app's process
stayed at 91 MiB, WebKit at 315 to 319 MiB and the engine at 372 to 386 MiB between the second and the last
quarter. A picture at the 40-megapixel limit brought the engine to 572 MiB. It left after its quiet minute
and a half, and all of its memory with it. WebKit kept about 180 MiB more after that picture, because the
test draws it in the page itself: the same drawing alone, with no picture given to the app, leaves 170 MiB.

While 20 analyses ran, no frame of the page took more than 22 ms (median 16 ms, 95th percentile 18 ms), and
progress was on screen 33 ms after the click at the latest.

## Running it again

docs/font-finder.md has the commands. The machine-readable summary, with the count and denominator of
every rate, is `docs/font-finder-benchmark.json`. The held-out phrases are spent: a future final
measurement needs new ones and a new seed.
