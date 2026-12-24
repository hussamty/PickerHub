# Theme Forge

A designer drops, pastes or chooses an image and gets the color foundation of a design system: the
image's palette, semantic roles, a light and a dark mode, their contrast checked against WCAG 2 and
APCA, repairs for what fails, a live preview, and files to hand over (CSS variables, Design Tokens,
Tailwind v4). It is the eighth tool (Ctrl+8). Everything runs on the device: no network, no account,
no model. The image itself is never stored, only its name, size and a fingerprint of its pixels.

## The flow

A three-step indicator follows the current screen.

1. **Add image.** Drop a file anywhere in the window, paste it, choose it, use an existing Image
   analysis result or try Sunset Bay. The example is an original SVG print rendered to PNG on
   the device and sent through the same image reader. The most recent read wins, and each page
   owns its own preview URL. Pasting text into an input keeps ordinary editing behavior.
   Saved themes show covers drawn with both modes and a strip of the original colors. At four
   themes, the library adds search by name, source label or HEX.
2. **Choose colors.** The draft shows the picture beside the extracted colors, largest share
   first. Turning colors off changes the strip beneath the picture. Select all restores them.
   The file name supplies the initial theme name. Generate sends one `createTheme` operation
   with the kept colors and opens the result in the image’s natural mode.
3. **Edit theme.** Pick a role to see its rule, source, lock, HEX and contrast pairs. Copy
   the value or the CSS variable name. Pointing at a role or moving to it with the keyboard
   highlights its uses in the live sample. The source picker affects both modes, so a lock
   in either mode holds the source. The Contrast and Changes panels use the full editor width.
   A role’s pair opens directly in the contrast matrix, including after a previous filter.

**Interactive preview** is the editor's other view (Edit | Interactive preview in the header). It
shows the theme on five sample screens painted only with its roles: a dashboard (sections that
scroll into view, a search that filters the projects down to an empty result, notifications, the
month's figures, a revenue chart against last year and a table of projects with their status),
settings (a side list, an account card, an address checked on Save, radios, a switch, a checkbox and
a deletion confirmed in a dialog), a store (a product whose cover comes in the picture's own colors,
a rating, a quantity, a cart that counts, a wish list and a toast with Undo), a bilingual reader
(the same summary in Arabic and English, each in its own direction and face) and a sheet of states
(every button kind at rest, hovered, pressed, focused and disabled; fields empty, focused, filled,
in error and disabled; checkboxes, radios and switches; messages, badges, links, a tooltip, a busy
button, a meter and a skeleton), drawn at rest so no state has to be found by hand.

- **Light, Dark or Compare.** Compare shows both modes side by side; one interaction drives both
  panes, and they scroll together.
- **Screen size.** Desktop fills the stage; Tablet is 768 and Phone 390 CSS pixels. Each frame
  scrolls on its own and shows its width in pixels and how many of its mode's pairs pass, which
  opens the contrast matrix.
- **Color vision.** Protanopia, deuteranopia, tritanopia (Machado et al. 2009, severity 1) and
  achromatopsia (luminance alone) repaint the samples. Rust works the colors out (`visions`,
  `src/vision.rs`); the theme keeps its own, and contrast is always measured on the originals.
- **Sample language.** The samples read in Arabic or English, right to left or left to right,
  whatever the interface's language.
- **Inspect roles.** Pointing at any part, or moving to it with the keyboard, rings it with the
  eyedropper's loupe and names the roles it paints, their HEX values, and the pairs Rust measured
  for it: its text and icons on its own fill, or on what lies beneath it. A click, Enter or Space
  pins the card instead of using the sample; it then copies a role's CSS variable or opens the role
  in the editor. Escape lets the part go, and again leaves the inspector.
- **Roles on this screen.** A key beside the frames lists the roles the screen paints, in Rust's
  order. Pointing at one, or focusing it, rings every place it is used in both panes; choosing it
  opens it in the editor, in the mode on show. A role that sits on top in a pair below target is
  marked with an alert icon and a dashed border.

The sample state lives in memory and goes when the preview closes; the view (screen, modes, size,
simulation and language) is kept while the app runs. No form submission, purchase, account or
network connection is involved. The preview's code loads the first time the editor opens, so it
costs the app's start nothing.

**Export** displays the exact file Rust writes. A new request clears the previous result, so
copy and save are only available for the selected format and modes.

## A palette's roles are a theme

Palettes had seven roles of their own until 2.0.1-beta.2. They open in Theme Forge now (**Palette tools → Color
roles**), as a theme of thirteen in both modes. The first time, `crates/store/src/roles.rs` makes that theme from the
palette's colors and gives the seven their exact colors in the mode they were made for; until then nothing about the
palette changes. Before the first of them is made, the library is copied to `workspace.v2.0-backup.json`.

The palette names its theme in `theme` and `themeMode`, two fields older versions keep without knowing them, and its
seven roles go on mirroring the theme after every edit. So a role changed in Theme Forge, or a pair saved from the
contrast page, is the same on both sides, one undo takes back both, and 2.0.1-beta.2 still shows the seven. What that
version changes in them is brought into the theme when the library is next opened here. A copy or an import of a palette
gets a theme of its own.

Every palette can have one, so a library now takes 288 themes instead of 32. Above 32 it is written as version 3, which
2.0.1-beta.2 refuses with "from a newer version" and leaves alone.

## Where it lives

| Part | Role |
| --- | --- |
| `src/forge/mod.rs` | `ThemeDocument` (schema 1), roles, the pairs checked, validation and migration |
| `src/forge/rules.rs` | The rules: primitives and their shades, which color each role takes, inks, the modes' lightness targets |
| `src/forge/contrast.rs` | WCAG ratio and level, APCA Lc, and up to three repairs per failing pair |
| `src/forge/ops.rs` | Operations: create, rename, set, assign, lock, reset, repair, repair all, revert, note export |
| `src/color.rs` | OKLCH shade steps, gamut-mapped OKLCH to sRGB, OKLab distance, APCA |
| `crates/store/src/model.rs` | Themes inside the library file (at most 288), and refusing a theme from a newer PickerHub |
| `crates/store/src/theme_export.rs` | CSS variables, Design Tokens (DTCG 2025.10) and Tailwind v4 |
| `crates/store/src/roles.rs` | The theme behind a palette's roles, and what older versions see of it |
| `crates/shell/src/edit.rs`, `state.rs`, `commands.rs` | Theme operations as library edits; `theme_export` |
| `ui/src/lib/forge.ts` | Names for Rust's codes, and small pure helpers (keyboard movement, ratios, the pairs below target, which cell is open, stale requests) |
| `ui/src/lib/forge.svelte.ts` | The page's state: the open theme, mode, panel, draft, the role in hand, the matrix's filter and open cell, and the session it restores |
| `ui/src/pages/ThemeForge.svelte`, `ui/src/components/Forge*.svelte` | The page, start, draft, theme, roles, contrast, changes and export |
| `ui/src/components/ForgeStudio.svelte`, `ForgePreview.svelte`, `ForgeScene*.svelte` | The interactive preview: its tools and key of roles; one frame with the samples' shared look and the inspector; the five sample screens |
| `src/vision.rs` | Color-vision previews for the interactive preview (and the library's): three dichromacies and achromatopsia |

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
the eye already is; when they do not fit, the panel scrolls until the row is at its top. Opening a cell selects its mode in the editor. The page opens on the first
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

## Fonts

The editor's fourth panel, **Fonts**, holds an optional font for headings and for body text, separately
for Arabic and English. Fonts come from Font Finder (docs/font-finder.md), which **Find fonts in this
image** opens with the picture still on show in the draft. `src/forge/typography.rs` stores a font by its
names, style, axes and its file's digest, never a path or the file, so the panel can say when it is not
on this computer. The colors, their rules and their exports do not depend on it: a theme without fonts is
saved and exported byte for byte as before, which the tests check.

## Accessibility and languages

Every state is shown with an icon and words as well as color: failing cells and pairs carry an alert
icon, a dashed border and a spoken label; a color left out of the draft is struck through and tagged;
a reverted change is dashed and struck through; the chosen source color carries a tick badge, unlike
the keyboard's focus ring. No text is faded to show a state, and the accessibility audit holds the
text of every panel to WCAG AA. The matrix is a grid: the arrow keys, Home and End move between cells
and open nothing, and Enter, Space or a click opens a cell's details beneath its row (each cell says
whether its details are open), and again closes them. The roles list moves with Up, Down, Home and
End; the source picker is a toolbar with one tab stop. The role list and editor scroll independently. The matrix and change log each have a scrollable panel. Left and right follow the reading direction, and spacing uses logical sides, so the layout
mirrors in Arabic. The inline specimen is described as an illustration. Interactive preview controls have accessible names.
The samples' parts are groups, not landmarks, so two panes never repeat the app's landmarks; a frame
with nothing to focus (the sheet of states) takes the keyboard itself, so it can be scrolled. The
inspector works from the keyboard as from the pointer, and its card returns focus where it was.
The audit skips theme colors that deliberately reproduce contrast issues, but checks the interactive
samples separately with all other axe rules enabled. Every string is Arabic source text with an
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
- **Simulated by role, not by pixel.** A color-vision preview repaints the samples' role colors
  with the colors Rust works out, instead of filtering the rendered frame: no filter to redraw on
  every hover, and exact for every flat color. Hover and pressed states, which mix two roles, are
  mixed from the simulated colors, a close approximation.
- **The inspector reports text pairs.** Rust's pairs are read as text (4.5:1) or as graphics (3:1).
  A button's fill against the page is neither, so the card shows the pairs the part's own text and
  icons are read on, and leaves the fill out rather than judge a shape by a text threshold.
- **A sample interface, not PickerHub's own controls.** The preview reuses the app's icons, but its
  buttons, fields and cards are drawn for it. PickerHub's controls take their colors from the app's
  own theme and glass material; dressing them in a theme would mean overriding every variable they
  read, and a missed one would show the app's color as if it were the theme's. The samples draw their colors from the exported roles. Hover states mix those same roles.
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
  colors, generate, exercise the interactive previews in comparison mode (a search down to an empty
  result, the inspector pinned by a click that does not use the sample, the key of roles ringing its
  role, Rust's deuteranopia simulation, a phone's width, the samples in Arabic, a dialog that stays in
  its frame and gives focus back, the store's picture colors and the sheet of states), check the
  saved document, switch to Dark, move through the matrix by keyboard without opening anything,
  open a Dark cell and see Dark selected, open a failing pair's details beneath its row, close
  and reopen them, repair it (focus goes back to the matrix), undo and redo it, ring a role in the
  preview, edit a role, undo the edit, lock a role in Dark and find its source color held in Light,
  paste text and keep the theme open, export CSS, Design Tokens and Tailwind, revert from the log;
  then reopen the library in Arabic, open a role from the preview's key, and check the theme, the
  right-to-left layout and keys, narrow a
  second theme's matrix to the pairs below target and repair them with Fix the safe ones; finally the
  file on disk.
- `tests/ui_tauri.py`: Theme Forge in the page screenshots, the content security policy sweep and
  the accessibility audit.
