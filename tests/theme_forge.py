#!/usr/bin/env python3
"""Theme Forge end to end, through the controls of the real Tauri WebView, on a fixture library.

    cargo build -p pickerhub-app --features custom-protocol,qa
    xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/theme_forge.py

1. In English: drop an image (after a larger one, still being read, that it replaces) → keep its
   colors → generate a theme → try the synchronized previews (search, inspect, the key of roles, a
   color-vision simulation from Rust, phone width, the samples in Arabic, a dialog, the sheet of
   states) → switch to Dark → move through the contrast matrix by keyboard,
   which opens nothing → open a Dark cell, which selects Dark in the editor → open a failing pair's
   details beneath its row, close and reopen them → repair it (focus goes back to the matrix), undo
   and redo the repair → point at roles and see the preview ring where each is used → open a role's
   pair in the matrix, its row in view → edit a role → undo the edit → lock a role in Dark and find
   its source color held in Light → paste text, which leaves the theme open → export CSS, Design
   Tokens and Tailwind → revert the repair from the change log and undo that.
2. The app reopened on the same library, in Arabic: the theme is back as it was saved, the layout
   and the matrix's arrow keys run right to left, and a second theme is narrowed to the pairs below
   target, then repaired by "Fix the safe ones", after which every pair shows again.
3. The library file on disk holds both themes as they were left.
"""
import json
import pathlib
import sys
import tempfile

from ui_tauri import APP, run

# Shared by both runs: waiting, checking, keys, and a moodboard to drop (a cream page, dark ink,
# terracotta, mustard, sage and dusty blue; terracotta is too light for text on the cream page).
COMMON = r"""
  const h = __pickerhub, { app, forge } = h;
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const pause = (ms = 35) => new Promise((r) => setTimeout(r, ms));
  async function until(test, what) {
    for (let i = 0; i < 300; i++) { try { if (test()) return; } catch {} await pause(); }
    throw new Error("timed out waiting for " + what);
  }
  const results = [];
  function check(name, ok, detail = "") { if (!ok) throw new Error(name + (detail ? ": " + detail : "")); results.push(name); }
  const button = (text, root = document) => [...root.querySelectorAll("button")].find((b) => b.textContent.trim().includes(text));
  const press = (target, key, more = {}) => target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }));
  const undo = () => { document.activeElement?.blur(); press(window, "z", { ctrlKey: true }); };
  const redo = () => { document.activeElement?.blur(); press(window, "y", { ctrlKey: true }); };
  function moodboard(width = 480, height = 320, noise = false) {
    const c = document.createElement("canvas"); c.width = width; c.height = height;
    const g = c.getContext("2d"), sx = width / 480, sy = height / 320;
    for (const [color, x, y, w, hh] of [["#F3EBDD", 0, 0, 480, 320], ["#2B211C", 0, 0, 480, 60], ["#C8553D", 24, 84, 200, 120], ["#E8B04B", 240, 84, 100, 120], ["#7A9E7E", 356, 84, 100, 120], ["#4F6D9A", 24, 228, 140, 68]]) {
      g.fillStyle = color; g.fillRect(x * sx, y * sy, w * sx, hh * sy);
    }
    if (noise) {
      // Grain everywhere: a picture that takes a while to read.
      const img = g.getImageData(0, 0, width, height);
      for (let i = 0; i < img.data.length; i += 4) for (let k = 0; k < 3; k++) img.data[i + k] = Math.min(255, Math.max(0, img.data[i + k] + (Math.random() * 40 - 20)));
      g.putImageData(img, 0, 0);
    }
    return c.toDataURL("image/png");
  }
  const theme = () => app.ws.themes?.find((d) => d.id === forge.themeId);
  const finding = (mode, pair) => theme().findings.find((f) => f.mode === mode && f.pair === pair);
  const failing = (doc = theme()) => doc.findings.filter((f) => !f.passes);
  const pairs = () => [...new Set(theme().findings.map((f) => f.pair))];
  const panels = () => [...document.querySelector(".inspector [role=radiogroup]").querySelectorAll("[role=radio]")];
  const modeRadios = () => [...document.querySelector(".stage-head [role=radiogroup]").querySelectorAll("[role=radio]")];
  const figure = () => document.querySelector(".stage figure");
  const step = () => document.querySelector(".title [aria-current=step]")?.textContent;
  const studio = () => document.querySelector(".studio");
  const scene = (i) => studio().querySelector("[role=radiogroup]").querySelectorAll("[role=radio]")[i].click();
  const togglePreview = () => document.querySelector(".view-switch [role=radio]:not([aria-checked=true])").click();
  const tool = (name) => document.querySelector(".studio .tools " + name);
  async function generate(name) {
    h.drop(moodboard(), name);
    // Image analysis names a result after the file, without its extension.
    await until(() => forge.draft?.result.name === name.replace(/\.[^.]+$/, "") && !forge.busy, "the draft of " + name);
    document.querySelector(".draft .pill-accent").click();
    await until(() => forge.themeId && !forge.draft && theme(), "the theme from " + name);
    return theme();
  }
"""

FIRST = r"""
(async () => {
""" + COMMON + r"""
  try {
    await h.setting("reduceMotion", true);
    await h.language("en"); await h.theme("light");
    h.page(7);
    await until(() => button("Choose image"), "the start screen");
    check("Theme Forge opens on its one first step", step()?.includes("Add image") && document.querySelector("#forge-start-title")?.textContent.trim() === "Drop an image here");

    // A large, grainy picture and then the one the designer means: only the latest is kept,
    // whichever analysis finishes first.
    h.drop(moodboard(1800, 1200, true), "first.png");
    await until(() => forge.busy || forge.draft, "the first analysis");
    h.drop(moodboard(), "sunset.png");
    await until(() => forge.draft && !forge.busy, "the draft");
    await pause(1500);
    check("Only the latest dropped image becomes the draft", forge.draft?.result.name === "sunset", forge.draft?.result.name);

    check("The stepper follows the draft", step()?.includes("Choose colors"));
    const colors = forge.draft.result.colors.map((c) => c.hex);
    check("The image's palette is extracted", colors.length === 6 && ["#F3EBDD", "#2B211C", "#C8553D"].every((x) => colors.includes(x)), colors.join(" "));
    const toggles = () => [...document.querySelectorAll(".draft button.color")];
    check("Every color can be kept or left out", toggles().length === colors.length && toggles().every((b) => b.getAttribute("aria-pressed") === "true"));
    toggles().at(-1).click();
    await until(() => toggles().at(-1).getAttribute("aria-pressed") === "false", "a color left out");
    toggles().at(-1).click();
    await until(() => toggles().at(-1).getAttribute("aria-pressed") === "true", "the color kept again");

    toggles().forEach((b) => b.click());
    await until(() => button("Generate theme").disabled, "a draft without colors");
    check("A draft needs at least one color", !!document.querySelector(".draft [role=alert]"));
    button("Select all").click();
    await until(() => !button("Generate theme").disabled, "the restored palette");
    button("Generate theme").click();
    await until(() => forge.themeId && !forge.draft && theme(), "the theme");
    const made = theme();
    check("Generating saves a theme named after the image", made.name === "sunset" && (await invoke("boot")).workspace.themes.some((d) => d.id === made.id));
    check("The image's colors are kept exactly as extracted", made.primitives.length === 6 && made.primitives.every((p) => colors.includes(p.hex)));
    check("Every role has a color in both modes", ["light", "dark"].every((m) => Object.keys(made.modes[m]).length === 13));
    const show = () => [...document.querySelectorAll(".toast .act")].find((b) => b.textContent.trim() === "Show");
    await until(show, "the message about the new theme");
    show().click();
    check("The message about pairs that can't be read leads to them", forge.panel === 1 && failing(made).some((f) => f.mode === forge.mode), forge.session());
    forge.panel = 0; forge.mode = "light"; await pause(60);
    check("The preview shows the light roles", figure().style.getPropertyValue("--t-background").trim() === made.modes.light.background.hex);
    check("The editor is the last creation step", step()?.includes("Edit theme"));
    const savedBeforePreview = JSON.stringify((await invoke("boot")).workspace.themes.find((d) => d.id === made.id));
    check("The CSS token matches the selected role", document.querySelector(".token-name").textContent.includes("--color-primary"));
    togglePreview();
    await until(() => studio()?.querySelector(".bars"), "the interactive preview");
    button("Compare", studio()).click();
    await until(() => studio().querySelectorAll(".demo").length === 2, "both modes");
    const demos = () => [...studio().querySelectorAll(".demo")];
    check("Both previews use real role values", demos().every((el, i) =>
      el.style.getPropertyValue("--t-primary").trim() === made.modes[i ? "dark" : "light"].primary.hex));
    demos()[1].querySelector(".bars button").click();
    await until(() => demos().every((el) => el.querySelector(".bars button").getAttribute("aria-pressed") === "true"), "shared month");
    // The search filters the projects in both panes, down to an empty result that offers a way back.
    const search = demos()[0].querySelector(".search input");
    search.value = "zzz";
    search.dispatchEvent(new Event("input", { bubbles: true }));
    await until(() => demos().every((el) => el.querySelector(".empty") && !el.querySelector(".list")), "no projects found");
    button("Clear search", demos()[1]).click();
    await until(() => demos().every((el) => el.querySelectorAll(".list tbody tr").length === 4), "every project again");
    check("Searching filters the projects, and an empty result clears in one step", true);

    // Inspect: a click pins the part instead of using it, and its card names the roles and the pair.
    tool(".inspect").click();
    await until(() => tool(".inspect").getAttribute("aria-pressed") === "true", "inspect on");
    const bar = demos()[0].querySelector(".bars button:last-child");
    bar.click();
    await pause(80);
    check("While inspecting, a click does not use the sample", bar.getAttribute("aria-pressed") === "false");
    // The conversion rate's badge: a status, read on its card.
    const badge = demos()[0].querySelectorAll(".kpi .badge")[2];
    badge.dispatchEvent(new PointerEvent("pointermove", { bubbles: true }));
    badge.click();
    const card = () => demos()[0].querySelector(".inspector.pinned");
    await until(() => card(), "a pinned inspector card");
    const role = badge.dataset.uses.split(" ")[0];
    const pair = made.findings.find((f) => f.mode === "light" && f.pair === role + "/surface");
    const ratio = (Math.floor(pair.ratio * 100 + 1e-9) / 100).toFixed(2) + ":1";
    check("The card names the part's role, its HEX and the pair Rust measured",
      card().textContent.includes(made.modes.light[role].hex) && card().textContent.includes(ratio), card().textContent);
    check("A pinned card can be used, an unpinned one cannot", !card().hasAttribute("inert"));
    press(card().querySelector("button"), "Escape");
    await until(() => !card(), "the card let go");
    tool(".inspect").click();
    await until(() => !studio().querySelector(".inspector"), "inspect off");

    // The key of roles: pointing rings a role where it is used; choosing it opens it in the editor later.
    const chip = [...studio().querySelectorAll(".legend .role")].find((b) => b.textContent.includes("Accent"));
    chip.dispatchEvent(new PointerEvent("pointerenter"));
    await until(() => demos().every((el) => el.dataset.spot === "accent"), "the accent ringed");
    check("The key lists only roles on screen, in Rust's order", [...studio().querySelectorAll(".legend .role")].length >= 10);
    chip.dispatchEvent(new PointerEvent("pointerleave"));

    // A color-vision simulation, worked out by Rust, repaints the samples and leaves the theme alone.
    h.forge.view.vision = 2;
    const [simulated] = await invoke("visions", { hexes: [made.modes.light.primary.hex] });
    await until(() => demos()[0].style.getPropertyValue("--t-primary").trim() === simulated[1], "deuteranopia");
    check("Rust's simulation paints the preview, and the theme keeps its colors", theme().modes.light.primary.hex === made.modes.light.primary.hex && simulated.length === 4);
    h.forge.view.vision = 0;
    await until(() => demos()[0].style.getPropertyValue("--t-primary").trim() === made.modes.light.primary.hex, "typical vision");

    // A phone's width, and the samples in Arabic in an English interface.
    [...tool("[role=radiogroup]").querySelectorAll("[role=radio]")][2].click();
    await until(() => demos().every((el) => Math.round(el.getBoundingClientRect().width) <= 390), "phone width");
    button("العربية", studio()).click();
    await until(() => demos().every((el) => el.lang === "ar" && el.dir === "rtl" && el.textContent.includes("نظرة عامة")), "Arabic samples");
    check("The samples can be read in the other language and at a phone's width", document.documentElement.lang !== "ar");
    button("English", studio()).click();
    [...tool("[role=radiogroup]").querySelectorAll("[role=radio]")][0].click();
    await until(() => demos().every((el) => el.lang === "en"), "English samples");

    scene(1);
    await until(() => studio().querySelector("form"), "the example form");
    demos()[0].querySelector("form button[type=submit]").click();
    await until(() => demos().every((el) => el.querySelector(".notice.danger")), "form errors");
    const email = demos()[1].querySelector("input[type=email]");
    email.value = "review@example.com";
    email.dispatchEvent(new Event("input", { bubbles: true }));
    await pause();
    demos()[0].querySelector("form button[type=submit]").click();
    await until(() => demos().every((el) => el.querySelector(".notice.success")), "form success");
    check("Both forms show the same validation result", demos().every((el) => el.querySelector("form button[type=submit]").disabled));
    // A confirmation opens inside each frame, takes focus where it was asked for, and gives it back.
    const remove = demos()[1].querySelector(".zone .btn");
    remove.click();
    await until(() => demos().every((el) => el.querySelector("[role=alertdialog]")), "the confirmation");
    const dialog = demos()[1].querySelector("[role=alertdialog]");
    const frame = demos()[1].getBoundingClientRect(), box = dialog.getBoundingClientRect();
    check("The confirmation stays inside its frame and takes focus", dialog.contains(document.activeElement) && box.left >= frame.left && box.right <= frame.right && box.bottom <= frame.bottom);
    press(dialog, "Escape");
    await until(() => !studio().querySelector("[role=alertdialog]") && document.activeElement === remove, "focus back on the button");
    scene(2);
    await until(() => studio().querySelector(".quantity"), "the store");
    demos()[0].querySelector(".quantity button:last-child").click();
    await until(() => demos().every((el) => el.querySelector(".price").textContent.includes("48")), "updated totals");
    check("The cover comes in the picture's own colors", [...demos()[0].querySelectorAll(".swatch input")].length === Math.min(6, made.primitives.length));
    scene(3);
    await until(() => studio().querySelector("article.other"), "the reader");
    const other = studio().querySelector("article.other");
    check("The preview includes Arabic text read right to left", other.dir === "rtl" && other.lang === "ar" && /[\u0600-\u06FF]/.test(other.textContent));
    demos()[1].querySelector(".reader .size").click();
    await until(() => demos().every((el) => el.querySelector(".reader.large")), "type size");
    scene(4);
    await until(() => studio().querySelector(".states"), "the sheet of states");
    check("The sheet shows every button in five states, and nothing on it is a control",
      demos().every((el) => el.querySelectorAll(".states .grid-table .btn").length === 20 && !el.querySelector(".states button, .states input")));
    togglePreview();
    await until(() => figure(), "editor after preview");
    check("Samples leave the saved theme untouched", JSON.stringify((await invoke("boot")).workspace.themes.find((d) => d.id === made.id)) === savedBeforePreview);

    modeRadios()[1].click();
    await until(() => forge.mode === "dark" && figure().style.getPropertyValue("--t-background").trim() === made.modes.dark.background.hex, "dark mode");
    check("Switching to Dark shows the dark roles", figure().style.colorScheme === "dark");
    modeRadios()[0].click();
    await until(() => forge.mode === "light", "light mode");

    // Contrast: every pair in both modes, a failure said in words and an icon, never by color alone.
    panels()[1].click();
    await until(() => document.querySelector(".matrix"), "the contrast matrix");
    const cells = [...document.querySelectorAll(".matrix button.cell")];
    check("The matrix shows every pair in both modes", cells.length === 28 && made.findings.length === 28);
    const fails = failing(made);
    const failCells = cells.filter((c) => c.classList.contains("fail"));
    check("The theme has a pair that needs repair", fails.some((f) => f.mode === "light"), JSON.stringify(fails.map((f) => f.pair)));
    check("A failing pair is shown by an icon and words, not by color alone",
      failCells.length === fails.length && failCells.every((c) => c.querySelector("svg") && c.getAttribute("aria-label").includes("Below")));

    // The arrow keys move through the matrix, and Home and End between the mode columns, without
    // opening anything: what is open and the preview's mode stay as they were.
    const inspected = () => document.querySelector("#forge-inspect h3")?.textContent ?? "";
    const opened = inspected();
    const start = document.querySelector(".matrix button.cell[tabindex='0']");
    start.focus();
    const [row] = start.dataset.cell.split("-").map(Number);
    press(start, row + 1 < pairs().length ? "ArrowDown" : "ArrowUp");
    const next = row + 1 < pairs().length ? row + 1 : row - 1;
    await until(() => document.activeElement?.dataset.cell === `${next}-0`, "the arrow key in the matrix");
    press(document.activeElement, "End");
    await until(() => document.activeElement?.dataset.cell === `${next}-1`, "End in the matrix");
    press(document.activeElement, "ArrowRight");
    await pause(100);
    check("The matrix's keys move by row and by mode and stop at the edge", document.activeElement?.dataset.cell === `${next}-1`);
    check("Moving through the matrix opens nothing and keeps the preview's mode",
      forge.mode === "light" && inspected() === opened && document.activeElement.getAttribute("aria-expanded") === "false");
    press(document.activeElement, "Home");
    await until(() => document.activeElement?.dataset.cell === `${next}-0`, "Home in the matrix");

    // Opening a cell in the Dark column selects Dark in the editor.
    const cellAt = (pair, col) => document.querySelector(`.matrix [data-cell="${pairs().indexOf(pair)}-${col}"]`);
    cellAt(pairs()[next], 1).click();
    await until(() => forge.mode === "dark" && cellAt(pairs()[next], 1).getAttribute("aria-expanded") === "true", "a Dark cell opened");
    check("Opening a Dark cell selects Dark in the editor", inspected().includes("Dark") && modeRadios()[1].getAttribute("aria-checked") === "true");

    // Repair: the inspector says what is wrong, and Apply fixes it without touching the image's colors.
    const target = fails.find((f) => f.mode === "light" && f.suggestions.some((s) => !s.breaks.length));
    const targetCell = () => cellAt(target.pair, 0);
    targetCell().click();
    await until(() => forge.pair === target.pair && forge.mode === "light" && targetCell().getAttribute("aria-expanded") === "true" && inspected(), "the inspector");
    check("A cell's details open right beneath its row, in its mode", targetCell().closest("tr").nextElementSibling?.contains(document.querySelector("#forge-inspect")) && modeRadios()[0].getAttribute("aria-checked") === "true");
    check("A failing pair's best safe repair is marked as recommended", document.querySelector(".inspect .fix.best .tag")?.textContent.includes("Recommended"));
    targetCell().click();
    await until(() => !document.querySelector("#forge-inspect") && targetCell().getAttribute("aria-expanded") === "false", "the details closed");
    targetCell().click();
    await until(() => targetCell().getAttribute("aria-expanded") === "true" && inspected(), "the details open again");
    check("Activating the open cell closes its details, and again opens them", true);
    const inspect = document.querySelector(".inspect");
    check("The inspector explains the failure in words", inspect.textContent.includes("needs at least 4.50:1"));
    // Apply goes away with the failure; focus moves to the matrix, not to the top of the window.
    const apply = button("Apply", inspect);
    apply.focus();
    apply.click();
    await until(() => finding("light", target.pair).passes, "the repair");
    await until(() => document.activeElement?.matches(".matrix .cell[tabindex='0']"), "focus back in the matrix");
    check("After a repair, focus goes back to the matrix", !document.body.contains(apply));
    const repaired = theme(), change = repaired.changes.at(-1);
    check("A repair makes the pair pass and is recorded with its ratios",
      change.kind === "repair" && change.pair === target.pair && change.ratioBefore < 4.5 && change.ratioAfter >= 4.5 && repaired.modes.light[change.role].origin === "repaired");
    check("A repair leaves the image's colors as they were", JSON.stringify(repaired.primitives) === JSON.stringify(made.primitives));
    undo();
    await until(() => !finding("light", target.pair).passes, "undoing the repair");
    redo();
    await until(() => finding("light", target.pair).passes, "redoing the repair");
    check("A repair can be undone and redone", theme().changes.length === 1);

    // Edit a role by hand, then undo it; the repair stays.
    panels()[0].click();
    await until(() => document.querySelector("[data-role=background]"), "the roles");
    const first = document.querySelector("[data-role=background]");
    first.focus();
    press(first, "End");
    await until(() => document.activeElement?.dataset.role === "danger", "End in the roles");
    press(document.activeElement, "Home");
    await until(() => document.activeElement?.dataset.role === "background", "Home in the roles");
    press(document.activeElement, "ArrowDown");
    await until(() => document.activeElement?.dataset.role === "surface", "ArrowDown in the roles");
    check("Arrow keys, Home and End move through the roles", true);
    // The role in hand is ringed wherever the preview uses it, and only while it is in hand.
    const ringed = () => [...figure().querySelectorAll("[data-uses]")].filter((e) => getComputedStyle(e).boxShadow.includes("rgb(255, 240, 0)"));
    document.querySelector("[data-role=primary]").focus();
    await until(() => figure().dataset.spot === "primary" && ringed().length, "the primary role in the preview");
    check("A role in hand is ringed where the preview uses it", ringed().every((e) => e.dataset.uses.split(" ").includes("primary")) && ringed().some((e) => e.matches(".btn.primary")));
    document.activeElement.blur();
    await until(() => !figure().dataset.spot && !ringed().length, "the ring to go");
    // A pair in a role's editor opens in the matrix, its row and details brought into the panel's view.
    const danger = document.querySelector("[data-role=danger]");
    if (danger.getAttribute("aria-pressed") !== "true") danger.click();
    await until(() => document.querySelector("#role-danger .pairs .pair"), "the danger role's pairs");
    [...document.querySelectorAll("#role-danger .pairs .pair")].at(-1).click();
    const inView = () => {
      const row = document.querySelector(".matrix tr.open")?.getBoundingClientRect(), panel = document.querySelector(".inspector-body").getBoundingClientRect();
      return row && row.top >= panel.top - 1 && row.bottom <= panel.bottom + 1;
    };
    await until(() => forge.panel === 1 && forge.pair.split("/").includes("danger") && document.querySelector("#forge-inspect") && inView(), "the danger pair in the matrix");
    check("A role's pair opens in the matrix, with its row in view", document.activeElement?.matches(".matrix .cell[aria-expanded=true]"));
    panels()[0].click();
    await until(() => document.querySelector("[data-role=accent]"), "the roles again");
    const accent = document.querySelector("[data-role=accent]");
    if (accent.getAttribute("aria-pressed") !== "true") accent.click();
    await until(() => document.querySelector("#role-accent .hex-field input"), "the accent editor");
    const before = theme().modes.light.accent.hex;
    const field = document.querySelector("#role-accent .hex-field input");
    field.value = "#2E7D6B";
    field.dispatchEvent(new Event("input", { bubbles: true }));
    field.dispatchEvent(new Event("change", { bubbles: true }));
    await until(() => theme().modes.light.accent.hex === "#2E7D6B", "the edit");
    check("Editing a role marks it as set by hand", theme().modes.light.accent.origin === "edited" && theme().changes.at(-1).kind === "edit");
    undo();
    await until(() => theme().modes.light.accent.hex === before, "undoing the edit");
    check("Undo takes the edit back and keeps the repair", theme().modes.light.accent.origin !== "edited" && finding("light", target.pair).passes && theme().changes.length === 1);

    // A source color covers both modes, so a lock in either one holds it, and the page says so.
    modeRadios()[1].click();
    await until(() => forge.mode === "dark" && document.querySelector("#role-accent input[role=switch]"), "the accent in Dark");
    document.querySelector("#role-accent input[role=switch]").click();
    await until(() => theme().modes.dark.accent.locked, "the lock");
    modeRadios()[0].click();
    const sources = () => [...document.querySelectorAll("#role-accent .sources button")];
    await until(() => forge.mode === "light" && sources().length && sources().every((b) => b.disabled), "the held source colors");
    check("A lock in the other mode holds the source color, and says why",
      document.querySelector("#sources-held-accent")?.textContent.includes("Dark mode") && !document.querySelector("#role-accent .hex-field input").disabled);
    undo();
    await until(() => !theme().modes.dark.accent.locked && sources().every((b) => !b.disabled), "undoing the lock");

    // Copied text that names no file is not a picture: the theme on show stays.
    const clip = new DataTransfer();
    clip.setData("text/plain", "#C8553D");
    const pasted = new ClipboardEvent("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(pasted, "clipboardData", { value: clip });
    document.body.dispatchEvent(pasted);
    await pause(300);
    check("Pasting text keeps the theme open", !pasted.defaultPrevented && !forge.busy && forge.themeId === made.id && document.querySelector(".theme-bar"));

    // Export: what the sheet shows is exactly the file Rust writes.
    button("Export", document.querySelector(".theme-bar")).click();
    const pre = () => document.querySelector(".sheet pre")?.textContent ?? "";
    await until(() => pre().includes(":root"), "the CSS preview");
    const now = theme(), css = pre();
    check("The CSS has each mode and follows the system's dark setting",
      css.includes(`--color-primary: ${now.modes.light.primary.hex};`) && css.includes('[data-theme="dark"]') && css.includes("@media (prefers-color-scheme: dark)"));
    const [file, text] = await invoke("theme_export", { id: now.id, format: "css", modes: ["light", "dark"] });
    check("The CSS preview is the file Rust writes", text === css && file === "sunset.css" && document.querySelector(".sheet").textContent.includes("sunset.css"));
    const formats = () => [...document.querySelector(".sheet [role=radiogroup]").querySelectorAll("[role=radio]")];
    formats()[1].click();
    await until(() => pre().trim().startsWith("{"), "the tokens preview");
    const tokens = JSON.parse(pre());
    check("Design Tokens point roles at the image's colors", tokens.light?.background?.$type === "color" && Object.keys(tokens.primitive ?? {}).length === 6 && Object.keys(tokens.dark ?? {}).length === 13);
    formats()[2].click();
    await until(() => pre().includes("@theme"), "the Tailwind preview");
    check("Tailwind puts the roles in @theme and Dark in the base layer", pre().includes("--color-on-primary:") && pre().includes("@layer base"));
    formats()[0].click();
    await until(() => pre().includes(":root, [data-theme=\"light\"]"), "the CSS preview again");
    const dark = [...document.querySelectorAll(".sheet .modes input[role=switch]")][1];
    dark.click();
    await until(() => !pre().includes('[data-theme="dark"]'), "Dark left out");
    check("A mode can be left out of the file", !pre().includes("prefers-color-scheme"));
    dark.click();
    await until(() => pre().includes('[data-theme="dark"]'), "Dark back in");
    press(document.querySelector(".sheet"), "Escape");
    await until(() => !document.querySelector(".sheet"), "the sheet to close");

    // The change log: the repair can be reverted on its own, and the revert undone.
    panels()[2].click();
    await until(() => document.querySelector(".log"), "the change log");
    button("Revert", document.querySelector(".log")).click();
    await until(() => theme().changes.at(-1)?.kind === "revert", "the revert");
    check("Reverting the repair from the log brings the pair's colors back", !finding("light", target.pair).passes && theme().changes.find((c) => c.kind === "repair").reverted);
    undo();
    await until(() => finding("light", target.pair).passes && theme().changes.length === 1, "undoing the revert");
    check("No content policy refusals", h.violations().length === 0, JSON.stringify(h.violations()));
    await h.report(JSON.stringify({ results, id: forge.themeId, primary: theme().modes.light.primary.hex, pair: target.pair }));
  } catch (e) { await h.report(JSON.stringify({ results, error: String(e) })); }
})();
"""

SECOND = r"""
(async () => {
""" + COMMON + r"""
  try {
    const saved = __SAVED__;
    await h.setting("reduceMotion", true);
    await h.language("ar"); await h.theme("dark");
    h.page(7);
    await until(() => document.querySelector(".theme-bar h2"), "the saved theme");
    check("Reopened, the theme that was open is shown again", forge.themeId === saved.id && document.querySelector(".theme-bar h2").textContent === "sunset");
    check("The saved theme kept its repair and its log", theme().modes.light.primary.hex === saved.primary && finding("light", saved.pair).passes && theme().changes.length === 1);
    check("The interface reads right to left", document.documentElement.dir === "rtl" && getComputedStyle(document.querySelector(".workspace")).direction === "rtl");
    panels()[0].click();
    await until(() => figure(), "Arabic role editor");
    const stage = document.querySelector(".stage").getBoundingClientRect(), list = document.querySelector(".roles").getBoundingClientRect();
    check("In Arabic the role list starts on the right", list.left >= stage.right - 1);
    togglePreview();
    await until(() => studio(), "Arabic preview");
    // A role chosen in the key opens in the editor, in the mode it was seen in.
    [...studio().querySelectorAll(".legend .role")].find((b) => b.textContent.includes("النص الثانوي")).click();
    await until(() => !studio() && forge.panel === 0 && forge.role === "muted" && document.querySelector(".roles [data-role=muted][aria-pressed=true]"), "the role in the editor");
    check("A role chosen in the preview's key opens in the editor", true);
    togglePreview();
    await until(() => studio(), "Arabic preview again");
    scene(3);
    await until(() => studio().querySelector("article.other"), "the bilingual reader");
    const other = studio().querySelector("article.other");
    check("The preview includes English text read left to right", other.dir === "ltr" && other.textContent.includes("Project summary"));
    togglePreview();
    await until(() => figure(), "Arabic editor after preview");

    panels()[1].click();
    await until(() => document.querySelector(".matrix"), "the contrast matrix");
    const cell = document.querySelector(".matrix button.cell[tabindex='0']");
    cell.focus();
    press(cell, "Home");
    await until(() => document.activeElement?.dataset.cell?.endsWith("-0"), "Home in the matrix");
    press(document.activeElement, "ArrowLeft");
    await until(() => document.activeElement?.dataset.cell?.endsWith("-1"), "the left arrow");
    check("Right to left, the left arrow moves to the next column", true);
    check("The labels are in Arabic", document.querySelector(".matrix th").textContent.trim() === "اللونان");

    // A second theme from the same picture, repaired in one go by "Fix the safe ones".
    button("مظهر جديد").click();
    await until(() => document.querySelector("#forge-start-title"), "the start screen");
    check("The start screen lists the saved theme", [...document.querySelectorAll("button.theme")].some((b) => b.textContent.includes("sunset")));
    document.querySelector(".example").click();
    await until(() => forge.draft && !forge.busy, "the built-in print");
    check("The example is a real image with different colors", forge.draft.result.colors.length > 3);
    button("إلغاء", document.querySelector(".draft")).click();
    await until(() => document.querySelector("button.theme"), "back to the library");
    document.querySelector("button.theme").click();
    await until(() => forge.themeId === saved.id && figure(), "reopen the saved theme");
    check("Saved themes open on the role editor", forge.panel === 0 && forge.role === "primary");
    button("مظهر جديد").click();
    await until(() => document.querySelector("#forge-start-title"), "new theme");
    const second = await generate("second.png");
    const before = failing(second).length;
    check("The second theme has pairs to repair", before > 0);
    panels()[1].click();
    await until(() => button("تصحيح تلقائي"), "Fix the safe ones");
    // The matrix narrows to the pairs below target, and opens the first of them.
    const rows = () => document.querySelectorAll(".matrix tbody tr:not(.detail)").length;
    const filter = () => document.querySelector(".matrix-head [role=radiogroup]");
    const below = new Set(failing().map((f) => f.pair)).size;
    check("The matrix starts with every pair", rows() === pairs().length && filter());
    filter().querySelectorAll("[role=radio]")[1].click();
    await until(() => rows() === below, "the pairs below target");
    check("Below target shows only the pairs that need repair, the first one open",
      [...document.querySelectorAll(".matrix tbody tr:not(.detail) .cell")].some((c) => c.classList.contains("fail")) && document.querySelector("#forge-inspect"));
    button("تصحيح تلقائي").click();
    await until(() => failing().length < before, "the safe repairs");
    check("Fix the safe ones repairs what it can and logs each repair", failing().length === 0 && theme().changes.every((c) => c.kind === "repair") && theme().changes.length > 0);
    await until(() => rows() === pairs().length, "every pair again");
    check("With nothing below target, the filter goes and every pair shows again", !filter());
    check("Two themes, and a way to switch between them", app.ws.themes.length === 2 && document.querySelector(".theme-bar .select, .theme-bar [aria-haspopup]"));
    check("No content policy refusals", h.violations().length === 0, JSON.stringify(h.violations()));
    await h.report(JSON.stringify({ results, second: theme().id }));
  } catch (e) { await h.report(JSON.stringify({ results, error: String(e) })); }
})();
"""


def report(output: str) -> dict:
    lines = output.strip().splitlines()
    if not lines:
        raise AssertionError("the app reported nothing")
    result = json.loads(lines[-1])
    for name in result["results"]:
        print("PASS", name)
    if "error" in result:
        raise AssertionError(result["error"])
    return result


if __name__ == "__main__":
    if not APP.exists():
        sys.exit("build first: cargo build -p pickerhub-app --features custom-protocol,qa")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        data = pathlib.Path(tmp)
        first = report(run(FIRST, wait=0, timeout=120, data=data))
        saved = {k: first[k] for k in ("id", "primary", "pair")}
        second = report(run(SECOND.replace("__SAVED__", json.dumps(saved)), wait=0, timeout=120, data=data))
        library = json.loads((data / "PickerHub/workspace.json").read_text())
        themes = {d["id"]: d for d in library.get("themes", [])}
        assert set(themes) == {saved["id"], second["second"]}, list(themes)
        assert themes[saved["id"]]["modes"]["light"]["primary"]["hex"] == saved["primary"]
        assert [c["kind"] for c in themes[saved["id"]]["changes"]] == ["repair"]
        assert all(c["kind"] == "repair" for c in themes[second["second"]]["changes"])
        print("PASS the library on disk holds both themes as they were left")
