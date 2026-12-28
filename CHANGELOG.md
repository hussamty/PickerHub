# 2.1.0-beta.2 — a phone app for one hand, its own updates, and plainer Arabic

**The phone app**

- Work every page with a thumb. The color, the palette or the picture comes first; the page's main action stands in yellow above the bottom bar however far you scroll, with at most two more beside it, each under its name. The rest is in one menu, **Options**.
- Pull menus, choices and sheets down to close them. They rise from the bottom of the screen, where the hand is. **More** lists every tool by what it is for, with the settings after them.
- See where you are. An open project, theme or palette puts its name in the title, and going back closes it before it leaves the page.
- Update from inside the app: **Settings → Check for updates**, the same button as on the desktop. It fetches the new version, shows how far it is, and Android asks before it installs; the library stays. For this the app now has permission to use the network and to ask for an installation. It goes online when you press that button and at no other time. 2.1.0-beta.1 has no such button, so this version is installed by hand, over it, once.
- Take things out of a project in a step of its own, **Options → Take things out**. No card carries a cross any more that a thumb hits by mistake. A thing on a moodboard has one button in place of two, and its size stands in that menu by name.
- Go straight from the message about a new theme to the colors in it that can't be read together: press **Show**, here and on the desktop.
- Keep the page clear of the system bars, and Back working, after the system's text size is changed while the app is open. The page follows the new size at once.
- Come back to the page you left after leaving with Back, on Android 11 and older too.
- Read long names, the titles of menus and what to type in a search field whole on phones with an older web view. They ran over their cards, or were not there at all.

**Arabic that needs no explaining**

- Read what a thing does in its name: ملتقط الألوان is now منتقي الألوان, تحليل الصور is ألوان من صورة, محرّر التدرجات is تدرج الألوان, باقة اليوم is لوحة اليوم, صانع السمات is تصميم المظهر, أدوار الألوان are ألوان الواجهة, إرسال إلى… is استخدام في…, and التحقق من التحديثات is البحث عن التحديثات. About 450 names, hints and messages were put in plainer words, the same ones everywhere.
- Meet color names people use: أحمر برتقالي for زنجفري, أزرق ياقوتي for ياقوتي, أخضر رمادي for أخضر مريمي. Colors already in your library take the new names when the app gave them the old ones. Names you typed stay.
- Read the 120 daily palettes' Arabic names and notes in the same plain words.
- See every letter whole. No line cuts the dots under a last ي any more, on the phone, on the desktop or in larger text.

**The desktop app**

- Get the phone's page layouts in a narrow window. The wide one is as it was.
- See how far an update's download is, and why one came to nothing, beside the button. A second press works; it used to need a new check.

# 2.1.0-beta.1 — palettes worth using, projects and a phone companion

**Palette of the day**

- Open a new palette every day from a hand-picked collection of 120, each with its own poster, in place of the locked envelope and its generated colors. Every palette is open all the time in a gallery that narrows by word, mood, use, hue, weight, edition or a color it should have. The envelope stays as an option in Settings.
- See any palette at work on a website, an app, posters, charts and a brand, in Arabic or English, light or dark. Make it yours: lock colors, shuffle the rest, or make it warmer, deeper or livelier, with the contrast solved around the colors and never by moving them.
- Say yes, once, to seven new palettes a week from the project's releases: one small signed file, nothing sent about you. Off until you answer, and absent from builds without a key.

**Projects and one set of roles**

- Keep everything for one job in a **project**: palettes, themes, gradients, fonts and moodboards. Export it all as one ZIP with a page that shows the project in any browser, offline, and files for the web, Adobe apps, GIMP, Tailwind and Design Tokens. The same file opens the whole project in PickerHub on another computer.
- Open a palette's roles in Theme Forge. The seven roles palettes had are now the thirteen of a theme, in light and dark, with its checks, repairs and exports; the seven keep their exact colors, and a change on either side reaches the other. The library is copied aside first, as `workspace.v2.0-backup.json`.
- Collect pictures, colors, palettes, gradients and notes on **moodboards**, and turn a board into the palette it comes down to. Pictures are kept on your computer only, smaller and without the place and camera data photos carry. A backup now brings them along, as a ZIP.
- Find any color or word across your palettes, moodboards and the gallery with one search. Everything that shows colors can now send them to every other tool from the same menu.
- Show a palette of up to 24 colors as a QR code that any phone's camera reads, and import one from a picture of it.
- Find the tools in the side bar by what they are for: Collect, Build and Check.

**Color you can trust**

- Read pictures in their own color profile, so photos from phones and Adobe RGB files give their true colors. Open AVIF too, and SVG, GIF, BMP and HEIC where the system can draw them. Pick the original pixel, not the preview's.
- Type a color in any field in any CSS form, HSV or CMYK. What had to be changed to fit is said. Choose colors everywhere with the same spectrum, palette and eyedropper.
- Test text on a gradient or a picture. The worst place under the text decides, and the ways out that are offered really pass: an overlay, another place or another color, with the CSS for it.
- See what a contrast result means for the size and weight of your text, fix a failing pair in one press, and compare every pair of a palette in a matrix that can be filtered, simulated for color blindness and saved as CSV.
- Import palettes from CSS, SCSS, Less, JSON, Design Tokens, CSV, text, GPL, SVG, ASE and ACO, with a preview of what was read and what was not.
- Build gradients in three shapes with see-through stops, blended in sRGB, OKLab or OKLCH, and save them as CSS, SVG or PNG. Harmonies turn in OKLCH, so their colors look equally bright, and square and tetradic join them.

**Every window and a phone**

- Work in a window as narrow as 380 px: the pages reflow and the tools move to a bar at the bottom. Under a finger, everything that is pressed is at least 44 px.
- Take PickerHub on an Android phone. The companion reads colors with the camera, sets them right by a sheet of white paper, saves a palette from a QR code or a photo, and has the same daily palettes, contrast checks, projects and library as the desktop. It has no permission to use the network. Its package is on the releases page.

**Undo, names and small things**

- Take back a slider's drag, a contrast pair or a gradient step with Ctrl+Z, before the library's own steps. Deleting happens at once and offers Undo in the message.
- Do more from Ctrl+K: a theme, a gradient or a contrast check from any palette, a new project, an import.
- Write color names in the interface's language in every exported file.
- Bring the window's page back by itself on Linux when a graphics driver ends its process, in place of a blank window. The library and its undo steps are untouched.
- Allow a theme for every palette. A library with more than 32 themes can't be opened by 2.0.1-beta.2, which says that it comes from a newer version and leaves it as it is.

# 2.0.1-beta.2 — Font Finder

- Find the font in a picture with **Font Finder**, the ninth tool (Ctrl+9). Choose, paste or drop a picture, or capture a part of the screen; mark a line of Arabic or English text and PickerHub compares its letters with the fonts on your computer and with 26 open families that come with the app. It works offline: no account, no service, and the picture is never saved.
- Correct the text it read and the match runs again. Compare the picture's letters with a font side by side or laid over them, and see why an answer is certain, close or not known. A font that is not on your computer or in the catalog cannot be named; the page says so and offers up to three open fonts that look like it.
- Save an open font together with its license, open its official page, or copy its CSS, Tailwind v4, Design Tokens or Flutter code. A font counts as open only when its file matches a reviewed one, byte for byte.
- Add a font file, a folder or a PickerHub font pack in Font Finder's **Fonts**. Nothing is installed in the system.
- Give a theme its fonts in Theme Forge: headings and body text, separately for Arabic and English. Every choice can be undone, themes without fonts are stored and exported exactly as before, and exports gain Flutter text styles and a pubspec part.
- Send the picture open in Image Analysis or Theme Forge to Font Finder with **Find fonts in this image**.
- Building from source now needs a C++ compiler: the text recognizer, Tesseract 5.5.1, is compiled into the app.

# 2.0.1-beta.1 — Theme Forge's preview studio

- Try a theme on five sample screens in Interactive preview: a dashboard, settings, a store, a bilingual reader and a new sheet of states that shows every button, field, choice, message and badge in each of its states at once. The dashboard's search filters its projects down to an empty result, its bell opens the notifications and its sections scroll into view; the settings confirm a deletion in a dialog; the store's cover comes in the picture's own colors and adding to the cart shows a toast with Undo.
- Inspect any part of a sample to see the roles it paints, their HEX values and the contrast Rust measured for it. Pin the card with a click or Enter to copy a role's CSS variable or open the role in the editor. A key of the roles on screen stands beside the frames: pointing at a role rings it wherever it is used, and choosing it opens it in the editor.
- Preview a theme as people with protanopia, deuteranopia, tritanopia or achromatopsia may see it, worked out by Rust, at desktop, tablet or phone width, and in Arabic or English whatever the interface's language. Each frame scrolls on its own, shows its width and how many of its mode's pairs pass, and in Compare both modes scroll together.
- Switch between Edit and Interactive preview with one control in the theme's header.
- Keep the app's start as quick as before: the preview's code loads only once Theme Forge's editor is open, and the main bundle is smaller than in beta.18.
- Remove a stray outline from the sample's secondary buttons.

# 2.0.0-beta.18 — Theme Forge workspace

- Follow three steps from image to theme. Drop a picture, paste one or try the built-in Sunset Bay print. Select colors beside the original image and see the palette strip change with the selection.
- Recognize saved themes by their light and dark covers, original colors and contrast status. Search libraries of four or more themes by name, source or HEX.
- Edit roles beside a live sample. Copy a role’s HEX value or CSS variable name, inspect contrast in a wider matrix and review individual edits in the change log.
- Open Interactive preview to explore monthly reports, validate a form, change the quantity in a sample shop or read in Arabic and English. Compare Light and Dark with synchronized controls. Sample interactions stay in memory and never edit the theme.
- Review the output filename and the exact CSS, Design Tokens or Tailwind v4 text before saving. Copy and Save wait for the current format and mode selection to finish loading.

# 2.0.0-beta.17 — a clearer Theme Forge

2.0.0-beta.16 was built but not published: its supply-chain check found new security advisories against serde_json, the library PickerHub reads JSON with. Its changes ship here, with serde_json updated.

- Open a contrast cell's details and repairs right beneath its row, where the eye already is, instead of below the whole matrix, and scroll the inspector to them when they do not fit. Opening a cell shows its mode in the preview, and activating it again closes its details. The arrow keys, Home and End now move between cells without opening them, so the preview no longer flips between Light and Dark as the keyboard passes.
- Narrow the contrast matrix to the pairs below target. A pair leaves the list as soon as it is repaired and the next one opens; once nothing is below target, every pair shows again. The first repair that breaks nothing else is marked Recommended and carries the accent Apply button: it is the one Fix the safe ones would apply.
- Ring every part of the preview that uses a role while the pointer or the keyboard is on that role in the Roles panel, so a role is seen where it lives.
- Keep the inspector in view beside the preview: it fits the window, its tabs stay at its top, and its panel scrolls on its own, starting at the top of each panel. The Light and Dark switch floats above the preview while it scrolls.
- Gather the theme's name, how many pairs pass in each mode, its actions and the picture's colors into one header. Each mode's count opens the contrast matrix.
- Stop fading text to show a state. A color left out of the draft is struck through and tagged Left out, a reverted change is dashed and struck through at full strength, and the chosen source color carries a tick badge, readable on light and dark colors, instead of an outline that looked like the keyboard's focus ring. Tags and pair labels use full-strength ink, and pairs are named in full, such as Text on Background.
- Show each saved theme on the start screen with a light and a dark half, and a progress bar while a picture is being read.
- Group the export sheet's mode switches under a label, and line up Use the picker's color with a role's other actions.
- Update serde_json to 1.0.157, which fixes three advisories about reading untrusted JSON (RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659), and serde to 1.0.230, replacing a yanked release.

# 2.0.0-beta.15 — Theme Forge

- Add Theme Forge, the eighth tool (Ctrl+8), which turns a screenshot, moodboard or any picture into the color foundation of a design system. Drop the picture anywhere in the window, paste it, choose it, take the one open in Image analysis or start from a built-in example, leave out any extracted color you don't want, and generate. The picture's colors are kept exactly as extracted, and thirteen roles (background, surface, border, text, muted text, primary and accent with the text on each, focus, success, warning and danger) each take a color by a fixed rule explained in plain words, so the same picture always gives the same theme. Everything runs on the device, and the picture itself is never stored: only its name, size and a fingerprint of its pixels.
- Give every theme a Light and a Dark mode in which each role keeps its source's hue and moves to the lightness that role needs, rather than an inverted copy. A dark picture opens in its Dark mode first.
- Check fourteen pairs in each mode against WCAG 2.2, with APCA beside each as advice, in a matrix moved with the arrow keys, Home and End. A failing pair carries an alert icon, a dashed border and words, never color alone. Its repairs move one color along lightness only, keep its hue, and say how visible the change is, which text colors move with it and which passing pairs it would break; Fix the safe ones applies every repair that breaks nothing else, as one undo step.
- Edit any role by hand, point it at another of the picture's colors, lock it in a mode or reset it to its rule. Every repair, edit, reassignment and reset is logged with its own Revert, on top of Ctrl+Z and Ctrl+Y. Themes are saved in the library with its atomic writes and backups, up to 32 of them, and a theme written by a newer PickerHub keeps its library from being written back short.
- Preview a theme on a sample interface (navigation, cards, buttons and their states, form fields focused, in error and disabled, badges, messages, a small chart, and a card in the other reading direction), then export it as CSS variables, Design Tokens (W3C format 2025.10) or a Tailwind v4 theme, exactly as previewed. Either mode can also be saved as a palette in the library, for the other tools.
- Import Design Tokens files whose colors point at other tokens, such as Theme Forge's own, by following each alias to its color.
- When a newer picture replaces one still being read, drop the older read quietly, in Image analysis as in Theme Forge, instead of reporting it as an error.

# 2.0.0-beta.14 — a mark of its own and a quicker start

- Give PickerHub a mark of its own: a yellow P drawn in one even stroke, whose bowl is a square lens holding a single white pixel, the color you picked, and whose stem ends in a 45-degree cut, the point that picks. Each size is drawn for its own pixels, from the hand-placed 16-pixel icon to the macOS icon, which now sits on Apple's icon grid. The title bar shows it drawn for each screen density, the tray has its own image (on macOS a template that follows the menu bar), and the envelope's seal carries it. The wordmark stays Latin in both languages.
- Open the workbench sooner: from launch to the first painted workbench, 14 to 17 percent faster in our measurements. The window shows as soon as the page is laid out and its fonts are in, instead of after a fixed 120 ms wait; the first requests to Rust go out while the shell is still being built, and the fonts load alongside the script. Everything on screen looks and behaves as before.
- Give the window the theme's canvas color as its own background, so any area the page has not painted yet, while starting or resizing, shows that color instead of the web view's default white.
- Load only the lens in the eyedropper's windows: a pick loads 116 KB of script instead of the whole workbench's 356 KB.
- Spend less on each page change and edit. Icons are prepared once for the app instead of once per icon shown; text that depends only on the language is not worked out again whenever the library changes; History asks for its color names, and Palette of the day checks its contrast, only when their colors change; the title bar asks for the window's state one question at a time while it is resized; and the buttons' hover sheen no longer takes a compositor layer each in WebView2. Remove an unused animation helper and two unused icons.

# 2.0.0-beta.13 — a shared glass material system

- Give glass surfaces four shared recipes: thin for compact surfaces, regular for panels, thick for overlays, and interactive for controls. Tune the tint, diffusion and top-left lighting separately for light and dark themes, with visible background color and sharper edges.
- Separate material thickness from elevation, pairing contact and ambient shadows so a floating surface can stay light without losing its place above the page.
- Bring existing glass panels, navigation, dialogs, menus and controls onto the shared material tokens while preserving their layout and behavior. Keep color swatches, images and other exact-color content opaque.
- Give interactive glass a restrained hover sheen, a firmer pressed edge and persistent keyboard focus. Preserve selected, disabled and validation states, with reduced-motion, reduced-transparency and forced-colors treatments.
- Provide readable solid surfaces when backdrop filtering is unavailable, and share diffusion across nested surfaces to keep rendering cost restrained.

# 2.0.0-beta.12 — a mirrored workbench and a tray that keeps up

- Keep the tray's Show/Hide item true to the window. Closing the window to the tray now offers Show PickerHub at once (on Linux it kept offering Hide), and minimizing, restoring and the tray's own Show and Hide keep it in step.
- Mirror the whole layout for English: the side menu sits on the left, the title bar starts with PickerHub on the left, and the card deck, the theme switch and the color actions follow. In Arabic the window buttons move to the left, and undo and redo point along the reading direction.
- Drop an image anywhere in the window to extract its colors. Other files are refused with a message, and a dropped file or link no longer replaces the interface.
- Update the color's name, values and harmony live while the HSV and OKLCH sliders move, not only on release.
- Show focus rings for keyboard navigation only. The ring no longer stays on Settings after the sheet closes.
- Remove the square around the custom hand cursor on Windows, and the system pointer that showed on top of it over slider thumbs.
- Keep every contrast checker control in place at any text size, and give Settings one fixed size whose sections scroll inside it.
- Open the side menu more calmly, with the yellow marker growing from a circle into its row in step with the panel.
- Shorten helper and status text in both languages.

# 2.0.0-beta.11 — an aligned side menu and a quicker hand

- Line each side menu label up with its icon when the menu opens; every label sat one row below its icon, so the current tool's yellow pill looked misplaced.
- Make the open side menu nearly opaque, so page text no longer shows through it.
- Move the custom hand cursor in the same frame as the mouse instead of one frame behind, switch its poses at once without showing two hands, and settle its size changes in 110 ms without a bounce. It is smaller and less tilted at rest, with a thinner outline, and it updates its pose when a click or key changes what is under a still pointer.

# 2.0.0-beta.10 — a calmer workbench

- Center every tool icon on its marker in the side menu; the current tool's yellow pill sat about 10 pixels below its icon.
- Draw the theme switch in the theme's own colors, a knob in a recessed track, instead of a black well. It keeps following the theme after you toggle it with the keyboard.
- Open actions as a real menu that grows out of the control you pressed: one column, arrow keys, Home and End, a first letter to jump, Escape to close, and focus back where it was. Export formats are named for what each file is for, with the extension beside it.
- Fit the palettes toolbar on one row. Rename, project, roles, contrast matrix, import, project search, remove duplicates and delete live in the palette tools menu; grid, list and cards are one segmented switch.
- Browse a dropdown with the arrow keys without changing the value until you press Enter.
- Find tools, palettes and colors in the command launcher as a list, with the highlighted row announced to screen readers. Ctrl+1 to Ctrl+7 open the tools in menu order and Ctrl+, opens Settings (⌘ on macOS); these and Ctrl+K, Z and Y now work under Arabic and other keyboard layouts.
- Group Settings into sections beside the controls. The light and dark choice rests while the system appearance is followed.
- Give image analysis a drop target to aim at, and lay out the gradient editor as preview, stops, the selected stop, shape and blending, then its code and actions. Radial shapes and positions are translated.
- Show one focus ring everywhere; on swatches it is the eyedropper's yellow loupe, visible on any color. Arabic captions and labels are larger, headings lighter, and every movement shares one easing curve and five durations. A new tool's page rises into place.
- Dim the room's pools of light so colors read truer. Announce failures at once to screen readers, and other news once. Larger text now enlarges the Arabic interface too. Show a deck card's family only when it differs from its name.
- Reply to settings changes with the changed fields instead of the whole library, send the tray labels once at startup, and save the session once it settles instead of on every slider step. Remove four commands nothing called, and keep the test hooks out of release builds.
- Format the Rust workspace with rustfmt and check it in CI.

# 2.0.0-beta.9 — pure CSS design and UI performance

- Replaced `colorjs.io` with zero-dependency TypeScript colorimetry, removing external runtime dependencies and reducing bundle overhead.
- Replaced the background canvas worker with pure CSS `oklab` radial gradients and shifted drawer, sheet, select, toggle, and ambient transitions onto GPU-composited `transform`/`opacity` and CSS keyframes with no idle 60fps canvas loop or heavy `backdrop-filter` passes.
- Switched pointer handling to default hardware native CSS cursors (with custom hand cursor available as an opt-in preference) and optimized custom cursor hit-testing and animations.
- Delivered 0 ms slider previews, faster PNG preview encoding, and UI polish plus legacy English name translation fixes across Picker, Contrast, Library, Images, Gradients, Daily, and Deck views.

# 2.0.0-beta.8 — color workbench and save recovery

- Edits are acknowledged after the library is written to disk. If saving fails, retry the edit or export a recovery backup. Undo preserves appearance and view preferences.
- Keep swatch selections when favoriting and reordering, search Cards by name or HEX, and open project search results at the matching swatch or role. Large palettes render a bounded set of navigation buttons.
- Open the command launcher with Ctrl+K (⌘K on macOS). Restore the previous tool and draft, pin the sidebar, and choose a neutral canvas or the system cursor.
- Edit colors in OKLCH, paste CSS colors, compare alpha-composited WCAG and APCA results, and generate semantic roles with a live preview.
- Keep gradient drafts across tool changes, undo stop edits, reverse or distribute stops, and export CSS with OKLab or OKLCH interpolation.
- Compare images, adjust the extracted color count, and inspect named pixels with a loupe. New image requests supersede earlier analyses.
- Export Tailwind v4 themes, tonal scales, SVG swatches, and Adobe ASE and ACO files. Preview imports from CSS/SCSS color variables, GPL and supported design tokens.
- Correct Arabic and English color labels and improve keyboard focus, dialogs, and compact RTL layouts. The Tauri app continues to read existing libraries and backups after the removal of the Avalonia implementation.

# 2.0.0-beta.7 — the tray

- Add "Minimize to tray on close" in Settings: closing the window then hides it in the system tray and PickerHub keeps running. It is off by default, and closing still quits on a desktop without a tray icon.
- Tidy the tray menu into Pick a color, Show or Hide PickerHub, Settings and Quit PickerHub. Pick and edit, quick pick and multi-pick are no longer in the tray; quick pick stays on the global shortcut.
- Double-click the tray icon on Windows to open the window. Launching PickerHub again also brings a hidden window back, and only one copy runs at a time.
- Remember the window's place, size and maximized state across sessions, and always open to a window, even after a session that ended in the tray.

# 2.0.0-beta.6 — a dithered room and a sharp envelope

- Paint the background at your screen's full resolution with a true dither, so its wide soft gradients show neither bands nor any pattern.
- Keep the daily palette's envelope sharp while it leans toward the pointer: its paper edges, seal and title no longer soften.

# 2.0.0-beta.5 — a smooth side menu

- Open and close the side menu smoothly again on high-resolution screens: its glass is built from shapes the graphics card draws without repainting them on every frame, and it still reads as one body with its curved top and bottom.
- Draw the side menu's highlights flat: a plain yellow fill for the current tool and a soft tint under the pointer, with no white or yellow halo around the text and buttons.

# 2.0.0-beta.4 — one glass

- Draw every floating surface in one glass: the same tint per layer, sheen, rim, blur and shadow, defined once. The side menu is now one body of that glass, its curved top and bottom included, with one rim all the way round and the same look with full glass on or off.
- Replace the fine dot pattern over the background and the glass with smooth pools of light.
- Let yellow buttons and the current menu item carry their emphasis with their fill alone, without a yellow glow.
- Draw the image guide's leaders more slowly and smoothly: each eases out of its mark and into its label, one after another, with the arrowhead growing in.
- Keep the gradient editor's stop handles inside their panel.
- Add the steps for upgrading from 1.x to the README.

# 2.0.0-beta.3 — updates that install

- Install updates from the Debian package: its signature now names the version it was signed for, which the updater requires, so Check for updates no longer fails with "Could not install the update" before asking for a password. Releases now stop if any update signature lacks its version. Copies installed from the 2.0.0-beta.1 or beta.2 .deb update to this version from Settings.
- Open the install confirmation, and every other confirmation or prompt, above the sheet that asked for it instead of behind Settings.
- In full glass, draw the side menu in the same glass as the panes: their sheen, rim, blur and shadow.
- Show Menu at the top of the side menu as a header rather than a button; the menu opens under the pointer or keyboard focus and closes when you leave it.

# 2.0.0-beta.2 — the hand cursor

- Replace the system cursor with a hand drawn by the interface while a mouse is in use: brand black with a white rim, so it reads on either theme and any color. It rests leaning back, points upright over anything clickable, presses with a yellow ring from the click, opens and grips over sliders and dragged handles, and steps aside for a hollow ring on the spectrum and the image guide, so the pixel under it stays in view. The index fingertip is the exact click point in every pose. Text fields keep the system I-beam, and touch, pens and forced colors keep the system cursor.
- List each release file in `SHA256SUMS` by the name it is downloaded as, so `sha256sum -c SHA256SUMS` works in a folder of downloads.
- Make the end-to-end pick test wait for the app instead of clicking at a fixed moment, build the X11 test examples only on Linux, and archive the 1.x workflow (docs/ci-cd.md explains the pipeline).

# 2.0.0-beta.1 — PickerHub on Tauri

- Rebuild the app on Tauri 2: Rust for everything below the interface, and an interface in Svelte 5, TypeScript and Tailwind CSS 4 in the system WebView. Same seven tools, same look, same Arabic-first layout. The 1.x Avalonia app still builds unchanged beside it.
- Keep libraries interchangeable: 2.0 reads and writes `workspace.json` schema 2, the palette-of-the-day state and full backups exactly as 1.x does, keeps fields it does not know, takes the same `desktop.lock`, and saves a copy of the 1.x library before its first write. Tested by opening 2.0-written libraries in 1.x.
- Pick colors with the native samplers in `crates/capture`: X11, the Wayland portal (or the GNOME Color Picker extension), Windows and macOS. The tray offers pick and copy, pick and edit, quick pick and multi-pick; the optional global shortcut works on X11, Windows and macOS, and through the GlobalShortcuts portal on Wayland.
- Ship far smaller: the release binary needs no .NET runtime.
- Use Noto Kufi Arabic 2.102. Later builds lose the dots of a final yeh in WebKit («بني» drawn as «بنى»); a WebView check guards it.
- Bring back the live magnifier lens on X11 and Windows, and the screen-sharing lens on Wayland, now on every monitor; a capture-mode button beside the eyedropper on Wayland chooses the system picker or the live lens and starts or ends screen sharing.
- Open the palette of the day as 1.x did: the foil envelope drawn in two layers, its flap swinging back on its hinge to show the lining, the cards dealt into a fan and settled into a row, confetti at two depths, and a floor light and shadow.
- Keep the local timing log (off by default): operation names and error codes only, bounded and written off the main thread, and included in the support report.
- Tighten the content security policy: no inline styles, no plugins, no base or form targets. A WebView check walks every page, sheet and animation and fails on any refusal.
- Pass an axe-core audit on every page and state; headings, field labels, focus kept inside sheets and returned on close, and arrow keys in segmented choices.
- Prepare releases: the final name PickerHub with the `pickerhub` package, which upgrades 1.x in place and replaces the 2.0 alphas; signed updates checked only on request; and a release workflow that writes the update manifest and signs the Windows and macOS installers when their certificates are set (docs/release.md). A manual beta checklist is in docs/beta-checklist.md.

# 1.2.0 — compact image palettes and copying from color actions

- Open a picture with more than five colors in compact view: the guide marks and labels only its five most dominant colors, largest first. A Show all toggle beneath the picture brings back every color and then offers Show top 5; the guide redraws in place with its leader motion, so the page keeps its scroll position, and reduced motion switches at rest. Each new picture opens in compact view again.
- Save palette and export take the colors on show: the five most dominant in compact view, every color after Show all.
- Copy a color's code from its color actions, in the format chosen in Settings, wherever the actions open: image labels, sampled pixels and palette swatches.

# 1.1.0 — image color guide and perceptual color names

- Name colors by how they look. One classifier in the engine reads each color in OKLCH and names everything in the app: the editor, palettes, the library, the image guide, sampled pixels and the daily cards. A color is gray only when its chroma is genuinely low, so a muted or dark purple such as #7B5EA7 is now Medium purple, not Gray; faintly tinted grays keep their tint (Purple gray, Slate gray, Taupe), and in the dark, where a little chroma shows plainly, a dark brown or an eggplant is named brown or purple rather than a tinted gray. Purple, violet, magenta, blue, brown and pink each have their own family with fixed hue, lightness and chroma limits, and colors near a limit are compared with the neighbouring family too, so names do not flip between nearly equal colors.
- Name image colors from a robust representative: each color is its group's weighted OKLab median, snapped to a shade that occurs in the picture, so shadows, highlights, compression fringes and noise do not pull it toward gray. Nearly transparent pixels are no longer counted.
- Show the sampled pixel's name beside its code. Swatches saved by 1.0, and palette files exported from it, take the new names once when they still carry their old automatic name; names you typed are kept.
- Show an analyzed image's colors where they are instead of as a list of bars. Each color gets a glass mark inside its own area of the picture and a leader out to a glass label with its name, code and share; the picture sits in a frosted-glass frame. Leaders draw outward one after another and the labels settle as they arrive.
- Locate every color in the engine: `extract_at` segments the picture by nearest color and marks each color at the deepest point of its largest region, so a mark never lands on an edge between colors.
- Route the leaders without collisions: labels stand in evenly spaced columns, the marks are split at their median so no leader crosses sides, and a least-total-length matching leaves no two leaders crossing; a leader that would graze another mark bends round it. The self-test checks 800 random layouts; the UI test checks a real picture in both themes and languages.

# 1.0.0 — contrast handoff and image pixel sampling

- Send a swatch directly to the text or background input of Contrast Check. Save both colors as semantic roles in a palette, with confirmation when overwriting existing roles.
- Sample original image pixels by clicking the preview or using the keyboard. Copy the sample, open it in the Color Editor, or send it to Contrast Check. Very large pasted bitmaps use the bounded preview and are labeled accordingly.
- Include the distinct tray actions, reusable Wayland sharing session, decision focus, and compact palette layout introduced in 0.8.1.

# 0.8.1 — tray actions, Wayland sharing and compact palettes

- Pick and copy returns to the current tool and confirms the copied format. Pick and edit selects HEX in the Color Editor and preserves the clipboard. Quick Pick copies silently and keeps the workbench hidden.
- Start Wayland screen sharing from the tray or Capture Mode. All pick actions reuse the live session. Permission and recovery decisions bring PickerHub forward and take keyboard focus.
- Show the first palette swatches in compact windows. Move duplicate removal into Palette Tools and preserve the swatch controls when a search leaves the visible results unchanged.

# 0.8.0 — quicker picking, compact palettes and project search

- Add Quick Pick to the tray and global shortcut settings. It copies the selected color and leaves the foreground window in focus. Copy confirmations show the color and format, and multi-pick confirmations include the count.
- Show the Wayland capture mode and active sharing beside the eyedropper. Change mode, stop sharing, or switch to the system picker after a live-capture error. Capture shortcuts respect open dialogs.
- Correct linear and radial gradient preview geometry to match the generated CSS. Preview hue and spectrum changes while editing the color.
- Keep HEX, copy, and add-to-palette actions visible at compact sizes. Move search and paging above the swatches and render 24 swatches at a time.
- Search across projects, palettes, favorites, colors, and semantic roles. Import PickerHub JSON palettes with a preview, either as a new palette or by merging and skipping duplicate colors.
- Add a build identifier to diagnostics and record startup, capture, clipboard, and search timings when local logging is enabled.

# 0.7.0 — typography, window state and the daily envelope

- Set the interface in Plus Jakarta Sans for Latin and Noto Kufi Arabic for Arabic, in place of IBM Plex Sans Arabic. Both are geometric, low in contrast and share a 536-unit x-height, so mixed lines read as one face. Each ships as Regular, Medium, SemiBold and Bold instances; Noto Kufi Arabic's line box is tightened to 1.08/0.52 em so Arabic sits centred in pills and buttons. `scripts/fonts.py` cuts the instances from the upstream variable fonts.
- Put every size on one type scale (11, 12.5, 13, 14, 15, 17, 20, 24, 28), use SemiBold for headings and Medium for controls, set Arabic at 1.7 and Latin at 1.5 line height, and track large Latin headings in slightly. Arabic is never letter-spaced.
- Even out spacing: 24-pixel pane padding, 20-pixel gaps between page sections, 12-pixel gaps inside them, and a clear rhythm between the page title and its content.
- Fix the maximized window controls: the middle action now restores a maximized window to its previous size instead of disappearing, so Minimize is never mistaken for Restore. A real-pointer UI test clicks Restore and checks the window state.
- Redesign the palette-of-the-day envelope with exact geometry: one corner radius for every outer corner, a filleted V mouth and flap tip, a flap that turns in perspective onto a pinstriped lining, a seal carrying the PickerHub mark, debossed type, real blurred shadows and dithered gradients. The envelope now sinks and fades instead of falling past the stage, so nothing is cut off at its edge.
- Add `--preview-envelope` (and a launcher action on Linux) to open the envelope in a temporary library: replay it with the button or R, in either language or theme, without touching your own library.
- Keep every tool in the navigation rail on screen in short windows: rows shrink to fit, down to 30 pixels, and the minimum window height is now 480. UI tests check that every page fits its width and that top-bar actions never overlap, from 560 to 1680 pixels wide in both languages.
- Fix the native picker test, which still clicked where the eyedropper sat before the one-row top bar; it now finds the button by its brand yellow.
- Replace the mascot with an original PickerHub mark: an eyedropper written as one broad-nib stroke in the shape of a P. A rounded rubber bulb grows from a slim neck where the bowl meets the stem, the body sweeps round the eyedropper's lens of pixels, and the stem narrows smoothly into a fine tip from which a white drop of the picked colour falls. `scripts/mark.py` generates the source; every PNG, ICO and ICNS size is regenerated, and the envelope's seal reads the same source.
- Read English from the left everywhere: the color specimen puts its name at the left and its code and actions at the right, daily cards start with the first role at the left with left-aligned labels, codes in lists sit at the left, and the card pager's arrows point the English way. Every daily palette now has an English story, so the English page shows no Arabic. UI tests check each language's reading order.
- Keep Arabic headings at the right after a change of language: the page heading, the error banner and the daily cards used to keep the direction they were built with, so switching from English to Arabic in Settings left Arabic headings at the far left. Direction now lives on the surfaces that hold text and follows every switch, and names set inside sentences are bidi-isolated. The colour-vision labels in the contrast matrix are translated, so Arabic no longer shows English words at the left.
- Move status news out of the top bar into a toast: a frosted-glass pane that rises from the bottom corner where reading starts (right in Arabic, left in English), shows a swatch when the message names a color, and dismisses itself after a few seconds. UI tests check its corner in both languages, its dismissal, and the headings after a runtime language switch.
- Arrange the top bar as one row: identity, eyedropper and status on the leading side; undo, redo, theme and window actions on the trailing side. This returns 40 pixels of height to the page.
- Give undo and redo curved-arrow icons that mirror with the language, and make the window actions borderless.
- Drop the status, then the wordmark, as the window narrows; actions always remain.

# 0.6.1 — header, navigation and application identity

- Hide the maximize/resize button while maximized; restore by double-clicking the titlebar. Native macOS controls remain unchanged.
- Group the titlebar and toolbar in one aligned glass surface; reserve the upper row for window movement and controls, and simplify status at compact widths.
- Use a continuous 460 ms sidebar transition with a 160 ms pointer-exit grace period, reversible without restarting the animation. Reduced motion remains immediate.
- Use the new mascot consistently in the titlebar, window, tray, executable and app bundles. Add Linux panel-size icons and verify Windows PE icon resources, macOS bundle icons and Debian launcher assets in CI.

# Unreleased

- Add the PickerHub mascot as the app icon: a glossy drop of color with eyes, brand yellow on a brand-black tile. It is the window and taskbar icon, the Windows executable icon, the macOS bundle icon and the Linux launcher icon, and it sits beside the wordmark in the title bar.
- Install the launcher icon into the hicolor theme from the Debian package and ship `pickerhub.png` in the Linux archive.
- Add `scripts/icons.py`, which renders `desktop/Assets/icon.svg` into the PNG, ICO and ICNS files.

# 0.6.0 — native workbench and image input

- Paste image pixels or a single image file with Ctrl+V / Cmd+V, or drag a PNG, JPEG or WebP onto Image Analysis. Shared cancellable analysis preserves the previous result on failure.
- Fill palette grid/list cards and history deck fronts with the exact swatch color and contrast-aware text.
- Keep card navigation responsive during a flip; invalidate stale animation callbacks and bound the visible card stack.
- Use the shared glass material for in-window tooltips, menus and sheets; refit open overlays when resizing.
- Fix clipped bottom actions by bounding the viewport and keeping bottom spacing inside the scrollable content. Add rounded custom scrollbars with stable drag targets.
- Default branded Linux/Windows titlebar with drag, double-click maximize/restore, minimize, close and edge/corner resizing. Keep native macOS window controls.
- Honor an explicit X11 session even if a native library populates a Wayland display hint.
- Add image clipboard/drop/cancellation, rapid card navigation, real wheel/thumb scrolling and window-manager interaction regressions in Arabic and English.

# 0.5.1 — glass and liquid consistency

- Replace fragile blur-threshold button links with curved, outlined bridges that remain visible in dark and light themes and respond to keyboard focus.
- Align popup themes with the workbench; use a shared glass finish for tooltips, fields and selected menu rows.
- Constrain dropdowns to the available space above or below their anchor.
- Add real pointer and menu bounds checks, with Arabic/English light/dark preview captures.

# 0.5.0 — testing release

- A second launch activates the existing window instead of opening a locked library.
- Continuous picking shows a count and six recent colors inside the live lens.
- Clipboard acknowledgements no longer delay returning to the app or the next pick.
- Cached Wayland streams retain the last frame when the desktop is static.
- Compact color editor, expandable extra formats, wrapping history, responsive navigation and reset scroll on tool changes.
- Optional local, bounded diagnostics with explicit export; no automatic reporting.
- Public MIT repository and native Windows/macOS/Linux build checks. Unsigned preview packages, not a signed production release.

# سجل التغييرات

## 0.4.1 — استقرار الالتقاط والإعدادات

- إصلاح انهيار التطبيق عند عرض رسالة خطأ ثانية، مع اختبار إعادة إنتاج السبب.
- إبقاء جلسة العدسة مفتوحة خلال الالتقاط المتعدد، وتحديث البكسل حتى دون تحريك المؤشر.
- تطبيق خيارات النسخ واللغة والمظهر فوراً، واحترام النسخ التلقائي عبر الاختصار العام.
- حفظ المكتبة على عامل خلفي متسلسل، مع دمج التغييرات السريعة وانتظار اكتمال الحفظ عند الإغلاق وإظهار فشل الحفظ مع إعادة المحاولة.
- تسريع التراجع والإعادة بدمج إعادة الرسم، وإغلاق القائمة الجانبية عند العودة من القطّارة.
- إصلاح قص زر الاختيار وزوايا حقول الأرقام، وإزالة تمدد الأزرار الذي كان يحرك العناصر المجاورة.
- تقليل إعادة رسم العدسة للبكسلات الثابتة وإدارة موارد تظليل Skia صراحةً.
- تهيئة حافظة X11 على الجلسات الجديدة، وإظهار رقم الإصدار في الإعدادات وتوحيده مع الحزمة.

## 0.4.0 — مرشح محلي للإصدار

- نسخ تلقائي قابل للضبط، قائمة نظام واختصارات عامة اختيارية، والتقاط عدة ألوان متتابعة إلى اللوحة.
- رسائل خطأ دائمة مع استعادة المكتبة، نسخ سليمة تلقائية، تراجع وإعادة، ونسخ احتياطية تشمل حالة الباقات اليومية.
- شبكة وقائمة قابلة للبحث، مفضلة ومشاريع وتحديد متعدد ونقل وتصدير وحذف وإزالة المكرر.
- تحليل صور في الخلفية وإلغاء التحليل، مخابئ محدودة، وحفظ تركيز محرر الألوان أثناء التعديل.
- واجهة إنجليزية اختيارية، اتباع مظهر النظام وتقليل الشفافية، مع الحفاظ على العربية.
- أدوار دلالية وCSS وDesign Tokens للفواتح والدواكن، مصفوفة تباين ومعاينات رؤية الألوان وأرشيف للباقات، مع OKLCH ووسم CMYK بالتقريبي.
- ترقية المكتبة إلى الصيغة 2، اختبارات ترقية واستعادة وحزم مستقلة، ومسار توقيع وتوثيق Windows/macOS يحتاج بيانات الناشر.

## غير منشور — تغييرات التصميم السابقة

- تجربة جديدة ثلاثية الأبعاد لـ«باقة اليوم»: ظرف لامع يميل نحو المؤشر، يُفتح غطاؤه وتخرج منه البطاقات واحدة تلو الأخرى مع قصاصات زينة، ثم تستقر في صف وتبقى قابلة للتحويم والنسخ.
- إصلاح إغلاق التطبيق فجأة بعد دقائق من الاستخدام: أسطح تمويه الزجاج صارت تُنشأ وتُحرَّر على خيط الرسم وحده، ولم تعد تتراكم في الذاكرة.
- تحليل الصور يستخرج حتى 16 لوناً بذكاء: يجمع الدرجات المتشابهة في لون واحد ويُبقي الألوان الصغيرة المميّزة التي كانت تضيع.
- قطّارة بهوية التطبيق: عدسة سوداء بإطار أصفر للبكسل المختار، بتحديث 60 إطاراً وتكبير انسيابي.
- خلفية ناعمة بلا حلقات أو حواف ظاهرة في التدرج.
- خط IBM Plex Sans Arabic للواجهة كلها بدل Noto Sans Arabic.
- رسالة الحالة تعود إلى وضعها بعد خمس ثوانٍ، وحواف الألواح وظلالها لم تعد تُقصّ عند أطراف منطقة التمرير.
- «باقة اليوم»: باقة ألوان مستوحاة من الطبيعة تُفتح من مغلّف مرة كل 24 ساعة، بأدوار جاهزة ونسختين داكنة وفاتحة، وتعمل محلياً دون اتصال.
- هوية لونية جديدة من ألوان TrineHub: أسود ‎#111111‎ وأصفر ‎#FFF000‎ وأبيض، بوضع داكن أساسي ووضع فاتح معكوس يبقى فيه الأصفر ثابتاً.
- أسطح زجاجية للواجهة، مع تمويه حقيقي لما خلف شريط التنقل وبطاقات الألوان.
- شريط تنقل زجاجي ملتصق بحافة النافذة: يتّسع عند المرور عليه، ويُثبَّت بالنقر على المقبض، وتتبع المؤشرَ فيه كبسولة تمييز.
- بطاقات ألوان زجاجية متراكبة تنفرج عند المرور عليها وتُقلب لإظهار قياسات اللون.
- عناصر تحكم سائلة: الأزرار تنتفخ وتنضغط وتندمج مع جاراتها، والقوائم تنبثق من حقولها.
- مفتاح جديد للمظهر في الشريط العلوي: يُنقر أو يُسحب، ويتحوّل فيه القمر إلى شمس.
- نوافذ الإعدادات والتأكيد والتسمية وقوائم الاختيار صارت ألواحاً زجاجية داخل النافذة بالحركة نفسها.
- صفحة الملتقط تظهر كاملة دون تمرير، وعنوان الصفحة ووصفها في سطر واحد.
- استجابة أسرع: تمويه الزجاج بربع الدقة وعلى معالج الرسوميات، وحركات أقصر، وتبديل المظهر دون إعادة بناء الصفحة.
- نقل ألوان الواجهة وحالات عناصر التحكم إلى desktop/Theme.axaml، وخيار «تقليل الحركة» في الإعدادات.

## 0.3.5 · 2026-11-13

- اختيار لون واحد على Wayland باستخدام عدسة GNOME Color Picker أو منتقي الألوان النظامي.
- إتاحة العدسة الحية ومشاركة الشاشات وتبديل النوافذ أثناء الالتقاط كخيار صريح في الإعدادات.

## 0.3.4 · 2026-11-13

- عرض البكسلات الحية وتبديل النوافذ باستخدام Alt+Tab أثناء اختيار اللون على Linux وWindows.
- إعادة تركيز مدخلات القطّارة بعد تبديل النافذة على Wayland حتى يلغي Esc الاختيار.
- اختيار الشاشات عبر بوابة المشاركة مرة لكل جلسة، مع زر إيقاف المشاركة وإعادة اختيار الشاشات في الإعدادات.

## 0.3.1 · 2026-11-13

- إخفاء نافذة التطبيق أثناء الالتقاط واستعادتها بعد الاختيار أو الإلغاء أو رفض الإذن.
- عدسة مشتركة على Linux وWindows تعرض شبكة البكسلات والعينة وقيم HEX وRGB مع حركة المؤشر.
- التقاط لقطة ثابتة بعد إخفاء النافذة ودعم التكبير بالعجلة والتنقل بالأسهم.

## 0.3.0 · 2026-11-13

- إعادة بناء الواجهة بأدوات جانبية ثابتة ومحرر تشبع وسطوع وتدرج لوني تفاعلي.
- صيغ قابلة للنسخ بمحاذاة واضحة، وقوائم سياقية للوحات، ومعاينة تباين مجاورة للنتائج.
- توحيد الوضعين الفاتح والداكن، وتحسين النوافذ الصغيرة، وإضافة أيقونات Tabler.

## 0.2.0 · 2026-11-13

- تطبيقات سطح مكتب أصلية ذاتية الاحتواء لثلاثة أنظمة، مع محرك Rust محلي ومكتبة ملفات مستقلة.
- زر القطّارة متاح في جميع الصفحات، مع التقاط النظام مباشرةً واختصار F8.
- تدعم الاستعادة ملفات مكتبة الإصدار 0.1.

## 0.1.0 · 2026-11-13

- إصدار أول لمحرك Rust وواجهة عربية محلية تدعم المظهرين.
- قطّارة نظام ومعاينة شاشة قابلة للتكبير مع شبكة بكسلات وتحكم بلوحة المفاتيح.
- سبع صيغ للألوان، وأسماء عربية وإنجليزية، وست قواعد للتناغم.
- لوحات قابلة للترتيب والنقل والتصدير، وسجل قابل للضبط ونسخ احتياطية.
- تحليل صور PNG وJPEG وWEBP، وفحص تباين النصوص، ومحرر تدرجات خطية ودائرية.
- حزم محمولة للأنظمة الثلاثة وحزمة Debian ودليل تثبيت واختبارات محرك وواجهة.
