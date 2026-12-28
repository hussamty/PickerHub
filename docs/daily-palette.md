# Palette of the day

A new palette every day, and every palette open all the time. 120 palettes ship inside the app
([picture](plan-assets/daily-launch-set.png)); a weekly file can add seven more, for people who say yes.

## A palette is five colors that never change

| Part | Job | Share of a design |
| --- | --- | --- |
| Ground | Light, tinted background | large |
| Ink | Deep, tinted dark | medium |
| Lead | The color people remember | large |
| Second | Supports or opposes the lead | medium |
| Pop | A small, surprising accent | small |

These are the names in the files and the code. The app says what each is for, in the words of Theme Forge: Background
(الخلفية), Text (النص), Primary (اللون الرئيسي), Secondary (اللون المساعد) and Accent (اللون المميّز).

Light and dark swap the ground and the ink. The other three are the same in both. Contrast is solved around
the colors and never by moving them:

- Each color has a text color that reads on it: the palette's own ground or ink, or white or near-black.
- A fill under 3:1 on its background gets a border, one shade deeper or lighter.
- Links and quiet text take a derived shade, and the page says that it is derived.

## Where it lives

| File | What it does |
| --- | --- |
| `src/palette_engine.rs` | Light and dark, text colors, borders, facts, the sliders, shuffle, and the checks. Pure functions. |
| `src/collection.rs` | Reads and checks a set, says whose day it is |
| `src/palettes.json` | The 120 palettes in the order of their days. Written by the script, never by hand. |
| `crates/shell/src/palettes.rs`, `weekly.rs` | The commands, and the weekly file |
| `ui/src/lib/art.ts` | The 14 poster compositions |
| `ui/src/pages/Daily.svelte` | Today, this week, "For you" |
| `ui/src/components/PaletteStudio.svelte`, `PaletteScene.svelte`, `Gallery.svelte` | One palette, its scenes, and the wall |

Any colors from any tool can be opened the same way: **Send to… → See them on real work**.

## Whose day it is

The set starts on 1 January 2027 and goes round. The day changes at midnight on the user's own clock, and
everyone with the same version sees the same palette. A weekly palette has a date of its own and is shown on it.

An edition with an `until` date, such as Spring 2027, leaves the daily choice when its season has passed. Its
palettes stay in the gallery. The script writes a second order, `evergreen`, for the days after.

## Checks no palette may skip

They run in the script, in the tests and on every weekly file:

- ground against ink is at least 10:1, and the ground is light and the ink deep
- every color has a text color at 4.5:1 or better
- at least two of lead, second and pop are clearly colorful (OKLCH chroma 0.09)
- no two colors are too close: 0.09 apart in OKLab, and 0.055 with each simulated color blindness
- no two palettes look alike (0.06, weighted by the area each part covers)
- no lead color comes back within two weeks, nor one closer to it than 0.09
- no hue family leads more than a fifth of the set
- names and notes in both languages, known moods, uses and compositions

The checks show that a palette works. They can't show that it is beautiful: **a person approves each one.**

## Adding or changing palettes

1. Edit the edition's file in `curation/palettes/`, or add a file and a line in `curation/editions.json`.
2. Run the script:

   ```bash
   python3 scripts/palettes.py
   ```

   It names every fault, arranges the days, writes `src/palettes.json`, and draws `dist/palettes/sheet.html`.
3. Open the sheet. Every palette is there as its poster and on a page and a card, in light and dark.
4. Tick **Reject** where you wouldn't use one, copy the ids into `curation/rejected.txt`, and run the script again.

A note says why the palette works, in one line. Names are ours: no names or values from Pantone, Coloro or
other palette sites.

## Weekly palettes

Off until the user accepts the one offer on the page, and always a switch in Settings.

- One file, `weekly.json`, and its signature, from the `palettes` release on GitHub. It holds the last 26 weeks.
- A plain request with no cookie, account or identifier. GitHub sees the internet address, as with any download,
  and the offer says so.
- At most one request a day, and only when the daily page is opened.
- The signature, size (512 KB), format and every check above are verified first. Anything wrong, or older than
  the file in use, is ignored, and the last good file stays.

A build can fetch them only when it was made with the `weekly` feature and a public key in
`PICKERHUB_PALETTES_PUBKEY`. Other builds never offer it and have no code that could.

### Setting it up once

1. Make a key of its own, so that one leaked key can't affect both palettes and updates:

   ```bash
   sh scripts/updater_key.sh ~/.tauri/pickerhub-palettes.key
   ```

2. In the repository's settings, add:

   | Kind | Name | Value |
   | --- | --- | --- |
   | Variable | `PICKERHUB_PALETTES_PUBKEY` | contents of `pickerhub-palettes.key.pub` |
   | Secret | `PALETTES_SIGNING_KEY` | contents of `pickerhub-palettes.key` |
   | Secret | `PALETTES_SIGNING_KEY_PASSWORD` | its password |

### Each week

1. Add `curation/weekly/YYYY-MM-DD.json`, named by its first day, with seven palettes that each have a `date`.
2. Check it and look at the sheet:

   ```bash
   python3 scripts/palettes.py --weekly
   ```

3. Merge it, then run the **Weekly palettes** workflow. It checks again, signs the file and replaces the one in
   the `palettes` release.

## What happened to the old feature

- The 24-hour lock, its checksum and its clock checks are gone.
- Archived palettes stay as they were. New ones add a `colors` list to the same record, so an older version can
  still open the library and show them.
- The moods earlier versions learned are read once from `daily_palette_state.json`. That file isn't changed.
- Locked brand colors aren't touched. **Start from my brand color** builds a palette around one.
- The envelope is a switch in Settings: **A sealed envelope each morning**.

## Tests

```bash
cargo test --locked -p pickerhub
```

```bash
python3 tests/daily_palette.py
```

`tests/weekly_palettes.py` needs a build with the test key. Its first lines say how to make one.
