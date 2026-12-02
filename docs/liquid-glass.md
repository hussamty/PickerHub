# Liquid Glass material system

PickerHub 2.0.0-beta.13 uses a CSS approximation of liquid glass. The existing Svelte components,
Tailwind utilities, layout dimensions, breakpoints, languages, keyboard behavior and exact-color
previews remain the owners of their behavior. Material definitions live in `ui/src/app.css`.

## Audit before implementation

The baseline was inspected in Linux WebKitGTK with an isolated fixture library. The light picker
panels appeared almost opaque white; dark panels had a bright perimeter with little difference in
thickness. The Settings dialog was visibly opaque. Other concerns below were inferred from source.

| Component or shared primitive | File path | Observed issue | Proposed tier or change |
| --- | --- | --- | --- |
| Shared panels | `ui/src/app.css`, `ui/src/pages/*.svelte` | Visual: little material hierarchy. Source: one blur, uniform rim and single ambient shadow. | Regular; independent elevation. |
| Title bar | `ui/src/components/TitleBar.svelte` | Source: nearly opaque dense recipe shared with popups. | Thin, elevated. |
| Settings and dialog primitive | `ui/src/components/Sheet.svelte` | Visual: opaque. Source: local canvas override conflicts with documented glass intent. | Thick, live diffusion, floating elevation. |
| Navigation | `ui/src/components/Spine.svelte` | Source: duplicated material and reduced-transparency rules. | Regular, elevated, existing Full glass opt-in. |
| Menus and dropdowns | `ui/src/components/{Menu,Select}.svelte` | Source: dense fill without diffusion; independent option states. | Thick, live diffusion, elevated; derived inner radii. |
| Toasts, drop notice, save recovery | `ui/src/components/{Toasts,DropImage}.svelte`, `ui/src/App.svelte` | Source: same generic dense recipe. | Thick, floating; interactive toast. |
| Image guide | `ui/src/components/ImageGuide.svelte` | Source: local frame and label material; arbitrary image backgrounds. | Regular frame; thick, elevated interactive labels. |
| Deck reverse and dot selector | `ui/src/components/DeckView.svelte` | Source: duplicated optics, documented transformed-WebKit blur limitation. | Opaque thick reverse; regular dot selector. |
| Buttons, fields, choices, switches | `ui/src/app.css`, `ui/src/components/{Choice,Toggle,ThemeSwitch}.svelte` | Source: separate tint-only treatments and faint boundaries. | Interactive; share ancestor diffusion. |
| Capture/color/artwork surfaces | Pages, `ui/src/lens/`, `DailyStage`, `HandCursor` | Intentional data colors and artwork. | Retain original rendering. |

No SVG turbulence, shader, animated blur or custom tooltip implementation was found. Native `title`
tooltips remain native. Generic `panel`, `surface`, `overlay`, `card`, gradients, pseudo-elements and
canvas drawing were included in the audit, not just elements already named `glass`.

## Recipes and tokens

| Recipe | CSS | Intended use | Diffusion |
| --- | --- | --- | --- |
| Thin | `glass-thin` | Compact chrome and secondary surfaces | 10px blur, 135% saturation |
| Regular | `glass` or `glass-regular` | Panels, cards, image frame, navigation | 18px blur, 145% saturation |
| Thick | `glass-thick` | Dialogs, menus, floating notices and image labels | 26px blur, 155% saturation |
| Interactive | `glass-interactive`, or shared `pill`/`round`/`field` | Actions, inputs and interactive surfaces | Extends its base; no extra blur |

- `--glass-{thin,regular,thick}-{tint,fallback,blur,saturation}` define transmission, solid fallback
  and diffusion. Dark and light tints are tuned independently. `--glass-brightness` is 104% dark and
  100% light. Tints remain strong enough to protect text on arbitrary backdrops.
- `--glass-sheen`, `--glass-light`, `--glass-soft-light`, `--glass-edge`, `--glass-press-light` and
  `--glass-lighting` establish one top-left source. The upper-left inset rim catches light; the
  lower-right edge is shaded. The border is a restrained boundary, not a white outline.
- `--glass-contact` and `--glass-ambient` feed `--glass-shadow-small`, `--glass-shadow` and
  `--glass-shadow-floating`. Apply `glass-elevated` or `glass-floating` independently of thickness.
- `--glass-control-{line,fill,hover,shadow}`, `--glass-pressed-shadow`, `--glass-interactive-sheen`,
  `--glass-hover-duration`, `--glass-press-duration` and `--glass-ease` define interaction.
- `--glass-muted` supplies readable secondary text inside materials. Brand primary actions and
  selected states remain opaque yellow with black text.
- Per-element `--glass-fill`, `--glass-fallback`, `--glass-filter`, `--glass-elevation`,
  `--glass-material-background` and `--glass-material-shadow` compose a recipe. These reset on each
  material element so a nested regular surface does not inherit its parent's thick recipe.
- `--glass-grain-opacity` is zero. Static grain and edge refraction were considered but omitted:
  these small neutral surfaces show no useful banding improvement, and distortion must not affect
  the colors this product measures.

`glass` preserves the existing positioned, bordered, 22px panel API. `glass-surface` supplies only
the optics for components that own their geometry. `glass-live` explicitly enables live diffusion;
`glass-opaque` retains a solid material. Full glass continues to opt page panels and the spine into
live filtering. Nested controls and labels do not get separate backdrop filters. Menus and dialogs
cross panel boundaries and opt in explicitly.

Decoration never uses the host's overflow clip. A button's sheen is a pointer-transparent
pseudo-element with its own inherited curvature; only opacity and a one-pixel transform animate.
Outer focus rings and anchored popups remain free to overflow. Menu inner radii are calculated from
the outer radius and existing 6px inset (18−6 and 16−6), preserving geometry. No pointer tracking or
new framework render loop is introduced.

## Migration coverage and intentional exceptions

The shared regular primitive covers Picker adjustment/formats/harmony cards; Contrast controls and
results; Gradient editor and saved list; History empty/limit panels; Daily story; Library pane;
Images drop/comparison/result panels; ImageGuide frame; and DeckView's dot selector.

The shared Sheet migration covers Settings, confirmation/prompt dialogs, CaptureOptions,
CommandPalette, ProjectSearch, Matrix, Roles, and Daily archive/brand sheets. Menu, Select, TitleBar,
Spine, ImageGuide labels, DeckView reverse, Toasts, DropImage and the recovery banner were migrated
directly. All consumers of `pill`, `round` and `field` inherit interactive optics; Choice, Toggle and
ThemeSwitch use the same control tokens locally. Selected navigation remains an opaque marker.

These are intentional exceptions:

- Swatches, color chips, Library cards, deck fronts, gradient previews/stops, the HSV square/hue rail,
  contrast examples, Daily role cards, Roles examples and Matrix cells display exact data colors.
- DeckView's measurement reverse remains solid: WebKit cannot reliably blur the backdrop inside
  the transformed card. It shares rim and elevation but explicitly disables filtering.
- The theme knob, primary yellow actions, selected accents, destructive confirmation and native
  close-hover fill retain their state colors.
- ImageGuide's canvas precision discs retain black/white rings and an exact center pixel; leaders
  and the sampled image are never refracted. The envelope/paper/foil/confetti and custom cursor are
  artwork, not application material. The capture lens remains opaque over arbitrary screen content.
- Browser-native tooltips are outside the CSS material system.

## Accessibility, fallbacks and verification

Solid backgrounds are the baseline. A single `@supports` block progressively enables transmission
and live filters, with both standard and WebKit-prefixed properties. Removing that block tests the
actual shipped fallback. The app's Reduce transparency preference and the system's
`prefers-reduced-transparency` use solid recipes and no filters. Forced colors use system surfaces,
control boundaries, selected colors and keyboard outlines. Existing reduced-motion preferences
remove transitions while retaining state changes.

`tests/glass_material.py` exercises the actual WebKit build with isolated fixture data. It verifies
material/elevation independence, nested controls, an open overlay/dropdown, focus, selected and
disabled states, reading direction and fallback behavior. Its screenshot probes compare foreground
tokens with rendered composites over black, white and busy color backgrounds in both themes.
They are a bounded contrast check, not a claim about every possible backdrop or all text in the app.
The WebKit snapshot API omits composited backdrop filters in this environment. The material test
therefore samples native X11 window captures; matching `*-webview.png` files retain the API output
to make the difference inspectable. Native captures confirm progressively stronger diffusion
without blurring foreground content.
Narrow screenshots resize only the isolated Xvfb window; production still enforces its desktop
minimum size and no mobile package is implied.

Validation results and platform limits are recorded with the release. Real Windows WebView2 and
macOS WKWebView interaction must be distinguished from cross-platform compilation and Linux
WebKit testing. Installer builds and update signatures are produced by GitHub Actions.

### Local verification for beta.13

- Svelte/TypeScript check: no errors or warnings. All 9 frontend tests passed. Production and QA
  builds passed (the QA-only axe chunk exceeds Vite's size advisory; it is absent from production).
- Rust formatting, Clippy with warnings denied, and all 65 non-display-dependent workspace tests
  passed. CI additionally runs the existing native capture, portal, tray and persistence suites.
- Existing workbench regressions passed. All 28 page/language/theme captures were generated;
  final Arabic yeh rendering and the content-security-policy sweep passed. Axe found no violations
  across its page, sheet and image/envelope states.
- The material suite passed 23 behavior/fallback/pointer assertions and all 18 native composite
  probes. The minima were 8.73:1 primary text, 5.05:1 secondary text and 3.70:1 input boundaries.
  The pressed control's embedded color chip retained its exact RGB value.
- Native desktop and 390×844 captures covered both themes, picker, Settings, an RTL nested
  dropdown and a pressed control. Settings adapts and scrolls at 390px; existing desktop chrome
  and page content crop below the supported 900px minimum. No breakpoint changes were made.
- Chromium media emulation covered workbench/Settings in both themes with forced colors and
  reduced transparency (8 cases, 46 computed assertions), plus screenshot review. Explicit
  system-colored selection scopes prevent Chromium's automatic text backplates from hiding
  highlighted labels. This uses captured fixture DOM and the shipped CSS, not native Windows UI.
- On this Xvfb machine, repeated sidebar/menu/sheet/hover scenarios remained around 60fps with
  17–18ms p95 frame gaps. Page cycling ranged from 51.5fps (normal) to 61.0fps (Full glass), versus
  53.5/61.2 before. Concurrent QA and single-run variation prevent attributing those small changes
  conclusively. Live popup diffusion adds work; large-pane filtering stays opt-in.
- No real Windows/macOS interaction, mixed-DPI/HDR display, screen-reader, installer upgrade or
  preceding-release update-install test was performed locally. Those are distinct from CI builds
  and updater signature checks.
