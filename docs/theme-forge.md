# Theme Forge

A designer drops, pastes or chooses an image and gets the color foundation of a design system: the
image's palette, semantic roles, a light and a dark mode, their contrast checked against WCAG 2 and
APCA, repairs for what fails, a live preview, and files to hand over (CSS variables, Design Tokens,
Tailwind v4). It is the eighth tool (Ctrl+8). Everything runs on the device: no network, no account,
no model. The image itself is never stored, only its name, size and a fingerprint of its pixels.

## The flow

1. **Drop an image → Generate theme.** The start screen takes a dropped file (anywhere in the
   window while Theme Forge is open), a pasted image (Ctrl+V), a chosen file, the image already open
   in Image analysis, or a built-in example. A paste of copied text that names no file, a color code
   say, is left alone, and so is a paste into a field or a dialog. Extraction is Image analysis's own
   (`src-tauri/src/images.rs`): it can be stopped, and a newer image replaces an older one still
   being read (a generation ticket in Rust, a `Ticket` in the interface). There is one reader for both
   pages, so a newer image in either replaces a read still running in the other, which drops it
   without an error; Stop only stops the page's own read. Colors taken from Image analysis get their
   own copy of its preview, so neither page can free the other's picture.
2. **The draft** lists the extracted colors, largest share first. Each can be left out, and the theme
   is named after the file.
3. **Generate** sends one operation, `createTheme`, with the kept colors. Rust builds the theme,
   saves it with the library, and the page opens it in the mode the image itself looks like.
4. **The theme** opens under one header: its name and source, how many pairs pass in each mode (each
   count opens the matrix), its actions, and the image's colors, each one copyable. Below it are a
   live preview in Light or Dark, whose mode switch floats above it while it scrolls, and beside it
   an inspector that stays in view with three panels. **Roles**: each role's rule in words, its
   source, a hex field, the image's colors to point it at, a lock and its contrast pairs; a source
   color covers both modes, so a lock in either one holds it, and the panel says which. The role
   under the pointer or the keyboard is ringed wherever the preview uses it. **Contrast**: the
   matrix, which can be narrowed to the pairs below target, with a cell's details and repairs opened
   right beneath its row. **Changes**: every repair, edit, reassignment and reset, each with Revert.
5. **Export** previews the exact file Rust writes, in the format and modes chosen, and saves or copies
   it.

## Where it lives

| Part | Role |
| --- | --- |
| `src/forge/mod.rs` | `ThemeDocument` (schema 1), roles, the pairs checked, validation and migration |
| `src/forge/rules.rs` | The rules: primitives and their shades, which color each role takes, inks, the modes' lightness targets |
| `src/forge/contrast.rs` | WCAG ratio and level, APCA Lc, and up to three repairs per failing pair |
| `src/forge/ops.rs` | Operations: create, rename, set, assign, lock, reset, repair, repair all, revert, note export |
| `src/color.rs` | OKLCH shade steps, gamut-mapped OKLCH to sRGB, OKLab distance, APCA |
| `crates/store/src/model.rs` | Themes inside the library file (at most 32), and refusing a theme from a newer PickerHub |
| `crates/store/src/theme_export.rs` | CSS variables, Design Tokens (DTCG 2025.10) and Tailwind v4 |
| `src-tauri/src/edit.rs`, `state.rs`, `commands.rs` | Theme operations as library edits; `theme_export` |
| `ui/src/lib/forge.ts` | Names for Rust's codes, and small pure helpers (keyboard movement, ratios, the pairs below target, which cell is open, stale requests) |
| `ui/src/lib/forge.svelte.ts` | The page's state: the open theme, mode, panel, draft, the role in hand, the matrix's filter and open cell, and the session it restores |
| `ui/src/pages/ThemeForge.svelte`, `ui/src/components/Forge*.svelte` | The page, start, draft, theme, preview, roles, contrast, changes and export |

Rust decides everything: rules, contrast, repairs, validation, persistence and exports. The interface
shows a document and asks for operations on it; it never computes a contrast or changes a color.

## The document

A `ThemeDocument` is stored in `workspace.json` under `themes` and carries:

- `schema`, `id`, `name`, `createdAt`, `updatedAt`.
- `source`: kind, label, fingerprint, width, height, and `natural`, the mode the image looks like.
- `primitives`: the image's colors **exactly as extracted**, with their share, OKLCH, family name
  and shades 50 to 950. Nothing ever changes them.
- `assignments`: roles the designer pointed at a particular primitive.
- `modes`: for `light` and `dark`, a token per role: `hex` (in use), `generated` (what the rules
  produced), `source` (the primitive), `origin` (`source`, `derived`, `repaired`, `edited`), `rule`
  (a code the interface explains in words) and `locked`.
- `findings`: each pair's WCAG ratio, level, APCA Lc and repairs. They are worked out again after
  every change and whenever the file is read, so they are never stale.
- `changes`: the last 60 changes, each with the value before and after, its OKLab distance, the
  ratios before and after a repair, and the colors that moved with it.
- `export`: the last format, file name and time, and the token standard written.

Unknown fields, at the top level and on tokens, sources, primitives and changes, are kept and written
back. A theme written by a newer PickerHub (a higher schema) is not opened, and neither is its
library: it is never written back short.

## Roles and rules

Thirteen roles: background, surface, border, text, muted text, primary, text on primary, accent,
text on accent, focus, success, warning, danger. Seven can be pointed at a primitive (background,
text, primary, accent and the three statuses); the others follow one of them. Rules are fixed and
named, so the same colors always give the same theme, and each choice can be explained:

- The background is the lightest neutral in light mode and the darkest in dark mode; surface and
  border are steps away from it, in its hue.
- Text is the darkest neutral (lightest in dark mode); muted text is the same hue, softer.
- Primary is the most vivid color, weighted by how much of the image it covers, so a speck does not
  become the brand. Accent is the most vivid remaining color at least 30° of hue away.
- Statuses use the image's own green, amber and red when it has one that does not look like the
  primary or accent, and standard hues otherwise. Focus takes the primary's hue unless the primary is
  close to danger, when it is a standard blue.
- Inks (text on primary and on accent) are white or near-black, whichever reads better, and follow
  their color when it is repaired or edited.

A dark mode is not an inverted light one: each role keeps its source's hue and moves to the
lightness that role needs in that mode (`rules::MODE_SPECS`). A source color inside the lightness
band a role allows is used exactly as it is.

## Contrast and repairs

Fourteen pairs are checked in each mode: text and muted text on background and surface, primary on
both, inks on their colors, accent and focus as graphics, statuses on surface. Text needs 4.5:1 and
graphics 3:1 (WCAG 2.2). WCAG decides pass or fail; APCA Lc is shown beside it as advice (75 for body
text, 60 for other text, 30 for graphics). Ratios are compared exactly and shown cut, never rounded
up: 4.499 is shown as 4.49:1 and fails.

A repair moves one color of the pair along lightness only, keeping its hue and as much chroma as
sRGB allows, until the pair passes. The foreground is tried first, then the background, each in the
direction that helps. Up to three repairs are offered, those that break no other pair first, then
the smallest change. Each says how visible it is (OKLab distance, in words), which inks would
follow, and which passing pairs it would break. The first that breaks nothing is marked
**Recommended** and carries the accent Apply: it is the one "Fix the safe ones" would apply. Locked
colors are never moved.

A cell's details open right beneath its row, so the pair, its two measures and its repairs sit where
the eye already is; when they do not fit, the inspector scrolls until the row is at its top (the page
itself never moves). Opening a cell also shows its mode in the preview. The page opens on the first
pair below target. Narrowed to the pairs below target, the matrix loses a pair as soon as it is
repaired and opens the next one, so a designer can work down the list; once nothing is below
target, the filter goes and every pair shows again.

"Fix the safe ones" applies, for each failing pair, the first repair that breaks nothing else, and is
one undo step. A repaired color keeps the rule's value in `generated`, so "Rule color" can always
bring it back. After Apply, Revert, Fix the safe ones or a jump between panels, keyboard focus moves to
what the designer is working on (the matrix, the log, the role), never back to the top of the window.

## Undo, revert and saving

Every theme operation is a library edit: it is validated, written atomically with a backup, and
covered by the library's undo and redo (Ctrl+Z, Ctrl+Y), like any other edit. Noting an export is no
edit: it adds no undo step, and undo keeps the note, as it keeps preferences. The change log adds a
second, finer way back: **Revert** undoes one change and the colors that moved with it, on its own.
It is refused, with a reason, when a later change has touched the same color. Save failures, recovery
and the backup are the library's own (docs/architecture.md).

Theme operations answer with the changed theme alone, not the whole library. Answers carry the
library's revision, so a late answer never overwrites a newer state; an image analysis that has been
replaced is dropped the same way.

## Exports

- **CSS variables**: the primitives and their shades on `:root`, then each mode's roles under
  `:root, [data-theme="light"]` and `[data-theme="dark"]`. With both modes, dark also follows
  `prefers-color-scheme` unless the page sets `data-theme="light"`.
- **Design Tokens**: DTCG Format Module 2025.10, colors as sRGB components with a hex fallback.
  Roles that use a primitive exactly are aliases of it (`{primitive.red.source}`).
- **Tailwind v4**: an `@theme` block, so utilities such as `bg-primary` and `text-on-primary` exist,
  and the other mode in `@layer base`, overriding the role variables.

Each file starts with a summary of the theme and its contrast in each mode: a comment, or
`$description` in the tokens file.

## Accessibility and languages

Every state is shown with an icon and words as well as color: failing cells and pairs carry an alert
icon, a dashed border and a spoken label; a color left out of the draft is struck through and tagged;
a reverted change is dashed and struck through; the chosen source color carries a tick badge, unlike
the keyboard's focus ring. No text is faded to show a state, and the accessibility audit holds the
text of every panel to WCAG AA. The matrix is a grid: the arrow keys, Home and End move between cells
and open nothing, and Enter, Space or a click opens a cell's details beneath its row (each cell says
whether its details are open), and again closes them. The roles list moves with Up, Down, Home and
End; the source picker is a toolbar with one tab stop. The inspector fits the window and its panel
scrolls on its own, so its tabs stay in reach, and it starts at the top of each panel. Left and right follow the reading direction, and spacing uses logical sides, so the layout
mirrors in Arabic. The preview is marked as an illustration for screen readers and described in one
sentence; it includes a card in the other reading direction (Arabic in an English interface, English
in an Arabic one). It is marked `data-specimen`, so the app's accessibility audit leaves it out: it
shows the theme's own colors, failing pairs included. Every string is Arabic source text with an
English translation, checked by a test. Reduced motion is respected; nothing animates for
decoration.

## Trade-offs

- **The image is not kept.** Privacy and library size come first: a theme keeps the image's colors,
  name, size and fingerprint, not the picture. To start again from the picture, drop it again.
- **Lightness-only repairs.** Moving hue would fix more pairs with smaller steps, but would change
  the brand's color. Repairs keep the hue and say how visible each change is.
- **WCAG decides, APCA advises.** WCAG 2 is what designers are held to today; APCA's thresholds are
  not final, so it never fails a pair.
- **APCA in two places, held to one reference.** The WCAG ratio is Rust's existing `Color::ratio`.
  APCA existed only in the interface's contrast tools (`ui/src/lib/color-tools.ts`), and Rust must
  own Theme Forge's decisions, so `Color::apca` (`src/color.rs`) is a port of it with the same
  constants. `tests/fixtures/contrast.json` holds both to the same values, checked from each side, so
  the two can never quietly disagree.
- **A sample interface, not PickerHub's own controls.** The preview reuses the app's icons, but its
  buttons, fields and cards are drawn for it. PickerHub's controls take their colors from the app's
  own theme and glass material; dressing them in a theme would mean overriding every variable they
  read, and a missed one would show the app's color as if it were the theme's. The sample reads
  nothing but the theme's roles, so what it shows is what the files give.
- **A focused matrix.** Fourteen pairs that occur in an interface, rather than every color against
  every other, which would bury the few failures that matter.
- **Moving is not opening.** The matrix's keys move freely and Enter opens. Opening each cell as the
  keyboard passed it switched the preview between Light and Dark at every step and moved the
  details under the reader; now the preview and the details change only when asked.
- **Tailwind's dark mode** is written as overrides in `@layer base` rather than a `dark:` variant, so
  utilities switch with `data-theme` or the system setting without changing the markup.
- **No Figma file.** Figma's variables JSON is not exported; the Design Tokens file imports into
  Figma through token plugins.
- **One undo, two paths.** Library undo is linear and covers everything; the change log's revert is
  per change. A revert is refused when a later change touched the same color rather than guessing.
- **An ink that was locked, or set by hand,** keeps its color when its base color changes; only its
  rule value follows, so "Rule color" offers the ink that reads best now, and the designer decides.

## Adding a High Contrast mode

The shape is ready for it: add an entry to `MODES` (`src/forge/mod.rs`) and its lightness targets
to `rules::MODE_SPECS`, with higher targets for its pairs (7:1 for text). The document, operations,
exports and interface all iterate over `MODES`, so nothing else changes shape; the interface needs a
name for the mode in `MODE_NAMES` (`ui/src/lib/forge.ts`) and its English text.

## Tests

```
cargo test --locked --workspace
npm --prefix ui test
xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/theme_forge.py
```

- `src/forge/tests.rs`: the same colors always give the same theme; primitives kept exactly;
  every token explains itself; ramps keep their hue; dark mode moves rather than inverts; derived
  colors read on the page; statuses and focus never look like something else; WCAG levels exact;
  repairs reach the target by lightness alone and take inks along; Fix all skips what would break
  another pair; locks; stale repairs refused; edits recorded, reset and reverted; assignments in
  every mode; the change log's limit; reading back exactly, filling in what is missing, keeping
  unknown fields, refusing newer or damaged documents; lengths counted as the interface counts them;
  a held ink's rule value kept current; and random sequences of every operation, each one either
  applied whole or refused whole, always leaving a valid theme.
- `tests/fixtures/theme.json` is a theme as Rust writes it. Rust checks that it is current; the
  interface's tests read it, so both sides agree on the format. `tests/fixtures/contrast.json` is the
  same for contrast: WCAG ratios and APCA Lc that `src/color.rs` and `ui/src/lib/color-tools.ts`
  must both give.
- `crates/store/tests/themes.rs`: a library without themes written byte for byte as before; themes
  saved and read back exactly, carried by backups, and limited in number; a damaged theme brings back
  the last good copy; a theme from a newer PickerHub keeps its library from being written; refusals
  reach the interface in their own words. `theme_export.rs`: the three exports, one mode or two,
  aliases, and safe file names.
- `ui/src/lib/forge.test.ts`: names match Rust's roles, rules, origins, levels and pairs; every
  string has English text with the same placeholders; health and safe repairs on the fixture;
  ratios cut, never rounded up; keyboard movement in both reading directions; the pairs below target
  in Rust's order, and which cell's details open; only the latest of overlapping requests shown; new
  theme ids, names and input.
- `tests/theme_forge.py`, in the real app: drop an image (replacing one still being read), keep its
  colors, generate, switch to Dark, move through the matrix by keyboard without opening anything,
  open a Dark cell and see Dark in the preview, open a failing pair's details beneath its row, close
  and reopen them, repair it (focus goes back to the matrix), undo and redo it, ring a role in the
  preview, edit a role, undo the edit, lock a role in Dark and find its source color held in Light,
  paste text and keep the theme open, export CSS, Design Tokens and Tailwind, revert from the log;
  then reopen the library in Arabic and check the theme, the right-to-left layout and keys, narrow a
  second theme's matrix to the pairs below target and repair them with Fix the safe ones; finally the
  file on disk.
- `tests/ui_tauri.py`: Theme Forge in the page screenshots, the content security policy sweep and
  the accessibility audit.
