"""A narrow window and a finger, in the real Tauri WebView (docs/audit-2026-12-24.md, M1, M2): at 380 px every
page, sheet and state keeps everything inside the window, nothing that is pressed is too small, and no line of
Arabic loses the dots under its letters. The phone companion is walked the same way (companion.py), and so is a
window of the usual size, for what a mouse can use as well: lines that are whole and in their place.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/small_window.py [ar] [en] [wide]      X11 only: the window is resized from outside, as a user would
"""
import ctypes
import json
import sys
import threading
import time

from ui_tauri import APP, run

W, H = 380, 700
X = ctypes.CDLL("libX11.so.6")
X.XOpenDisplay.restype = ctypes.c_void_p


@ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p)
def ignore(_display, _error):
    """A window can go between being listed and being measured."""
    return 0


def resize(done: threading.Event) -> None:
    """Makes the app's window W by H for as long as the test runs."""
    X.XSetErrorHandler(ignore)
    d = ctypes.c_void_p(X.XOpenDisplay(None))
    root = X.XDefaultRootWindow(d)
    while not done.is_set():
        time.sleep(0.2)
        a, b, kids, n = ctypes.c_ulong(), ctypes.c_ulong(), ctypes.POINTER(ctypes.c_ulong)(), ctypes.c_uint()
        X.XQueryTree(d, ctypes.c_ulong(root), ctypes.byref(a), ctypes.byref(b), ctypes.byref(kids), ctypes.byref(n))
        for i in range(n.value):
            g = [ctypes.c_ulong()] + [ctypes.c_int() for _ in range(2)] + [ctypes.c_uint() for _ in range(4)]
            X.XGetGeometry(d, ctypes.c_ulong(kids[i]), *[ctypes.byref(v) for v in g])
            if g[3].value >= 300 and g[4].value >= 300 and (g[3].value, g[4].value) != (W, H):
                X.XMoveResizeWindow(d, ctypes.c_ulong(kids[i]), 0, 0, W, H)
                X.XFlush(d)
        X.XFree(kids)


# Walks every page and the states that hold the most, in one language, and reports the places where something
# sticks out of what it is in, is smaller than 44 px (less the border), or is cut at its lower edge.
SWEEP = r"""(async () => {
  const h = __pickerhub, app = h.app, phone = app.phone, wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const until = async (test, n = 150) => { for (let i = 0; i < n && !test(); i++) await wait(40); return test(); };
  const seenBox = (e) => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.opacity !== "0"; };
  // The part of the window an element may show in: what clips it, up to a box that scrolls sideways or cuts with an ellipsis.
  const room = (e) => { let l = 0, r = innerWidth; for (let p = e.parentElement; p; p = p.parentElement) { const c = getComputedStyle(p); if (c.textOverflow === "ellipsis" || c.clipPath !== "none") return null; if (c.overflowX === "visible") continue; if (/auto|scroll/.test(c.overflowX) && p.scrollWidth > p.clientWidth && p.tagName !== "MAIN") return null; const b = p.getBoundingClientRect(); l = Math.max(l, b.left); r = Math.min(r, b.right); } return [l, r]; };
  const label = (e) => (e.tagName.toLowerCase() + (e.className && typeof e.className === "string" ? "." + e.className.split(" ").filter((c) => !c.startsWith("svelte-")).slice(0, 2).join(".") : "") + " «" + (e.getAttribute("aria-label") || e.textContent.trim()).replace(/\s+/g, " ").slice(0, 26) + "»");
  const says = (e) => e.matches("button, input, select, textarea, img, svg") || [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
  // Chromium before 128 measures what is inside a zoomed box in that box's own pixels, which says nothing of the window.
  const probe = document.body.appendChild(document.createElement("div")); probe.style.cssText = "position:fixed;width:100px;zoom:.5";
  const old = probe.getBoundingClientRect().width > 75; probe.remove();
  const zoomed = (e) => { for (let p = e; old && p; p = p.parentElement) if (+getComputedStyle(p).zoom !== 1) return true; return false; };
  const out = () => $$("body *").filter((e) => says(e) && seenBox(e) && !zoomed(e) && !e.closest(".announce, .sr-only, .sr, [data-specimen]")).filter((e) => { const at = room(e); if (!at) return false; const r = e.getBoundingClientRect(); return r.right > at[1] + 2 || r.left < at[0] - 2; }).filter((e, _, all) => !all.includes(e.parentElement)).map((e) => label(e) + " " + Math.round(e.getBoundingClientRect().left) + "…" + Math.round(e.getBoundingClientRect().right) + " in " + room(e).map(Math.round).join("…"));
  const PRESS = 'button, a[href], select, textarea, summary, [role=option], [role^=menuitem], input:not([type=hidden], [type=file], [type=range]), [role=radio], [role=switch]';
  const small = () => [...new Set($$(PRESS).filter(seenBox).filter((e) => !e.closest("[data-specimen], [aria-hidden=true], .strip, .colors, .shades, .chips:not(.legend *), .studio .views") && !e.matches(".swatch, .knob")).map((e) => (e.matches("input") && e.closest("label")) || e).filter((e) => { const r = e.getBoundingClientRect(); return r.height < 41.5 || r.width < 41.5; }).map((e) => { const r = e.getBoundingClientRect(); return label(e).replace(/ «.*/, "") + " " + Math.round(r.width) + "x" + Math.round(r.height); }))];
  // The two dots under a final ي stand low. A line that is cut to its box has to leave them room: Noto Kufi Arabic
  // needs a line 1.55 times its size, and 1.64 when it is bold.
  const cut = () => $$("body *").flatMap((e) => [...e.childNodes].filter((n) => n.nodeType === 3 && /[\u0620-\u064a]/.test(n.textContent)).slice(-1).map((n) => [e, n])).filter(([e]) => seenBox(e) && !e.closest(".announce, .sr-only, .sr, [data-specimen]")).flatMap(([e, n]) => {
    const c = getComputedStyle(e), drawn = e.offsetHeight ? e.getBoundingClientRect().height / e.offsetHeight : 1, size = parseFloat(c.fontSize) * drawn, low = size * (c.fontWeight >= 550 ? 0.82 : 0.775), line = document.createRange();
    line.selectNodeContents(n); const lines = [...line.getClientRects()].map((r) => (r.top + r.bottom) / 2); if (!lines.length) return [];
    for (let p = e; p && p !== document.body; p = p.parentElement) {
      const s = getComputedStyle(p); if (/auto|scroll/.test(s.overflowY) || s.clipPath !== "none") return []; if (s.overflowY === "visible") continue;
      // Lines past a limit are left out on purpose; what is on show is shown whole, and something is.
      const edge = p.getBoundingClientRect().bottom - parseFloat(s.borderBottomWidth), middle = lines.filter((y) => y < edge).at(-1);
      if (middle === undefined) return [label(e) + " is not seen at all"];
      if (middle + low > edge + 0.6) return [label(e) + " by " + (middle + low - edge).toFixed(1)];
    }
    return [];
  });
  // A name in the other script reads in its own direction, still stands where the interface's lines begin, and when it
  // is too long keeps its beginning. Text of more than a line (.prose) begins where its own lines do.
  const aside = () => $$("bdi, [dir=auto]").filter((e) => seenBox(e) && e.textContent.trim() && !e.closest("input, textarea, .prose, [data-specimen]")).flatMap((e) => {
    const c = getComputedStyle(e), b = e.getBoundingClientRect(), all = document.createRange(), first = document.createRange(); all.selectNodeContents(e);
    const parts = [...all.getClientRects()].filter((r) => r.width), line = parts.filter((r) => Math.abs(r.top - parts[0].top) < r.height / 2);
    if (!line.length || c.textAlign.includes("center")) return [];
    const off = document.documentElement.dir === "rtl" ? b.right - parseFloat(c.paddingRight) - Math.max(...line.map((r) => r.right)) : Math.min(...line.map((r) => r.left)) - b.left - parseFloat(c.paddingLeft);
    if (c.display !== "inline" && off > 3) return [label(e) + " stands " + Math.round(off) + " px in"];
    const texts = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); let n; while ((n = texts.nextNode()) && !n.textContent.trim());
    const at = n.textContent.search(/\S/); first.setStart(n, at); first.setEnd(n, at + 1); const f = first.getBoundingClientRect();
    for (let p = e; p && p !== document.body; p = p.parentElement) {
      const s = getComputedStyle(p); if (/auto|scroll/.test(s.overflowX)) return []; if (s.overflowX === "visible") continue;
      const box = p.getBoundingClientRect(); return f.left < box.left - 2 || f.right > box.right + 2 ? [label(e) + " has lost its beginning"] : [];
    }
    return [];
  });
  // The words of the page's own buttons are read whole; only the names a user gave may end in an ellipsis.
  const short = () => $$(".dock .go .label > span, .dock .act span").filter((e) => e.scrollWidth > e.clientWidth + 1).map(label);
  // The page's main action is the yellow one. A narrow window keeps it above its lower edge, and the rest in a menu
  // beside it (components/Dock.svelte).
  const main = () => $(".dock .go") ?? $$("main .pill-accent").find(seenBox), rest = () => $$(".dock .act").at(-1);
  for (const [name, value] of Object.entries(%s)) await h.setting(name, value);
  // The user's own names are often in the other language than the app's.
  const languages = [%s], own = languages[0] === "en" ? "ألوان المقهى المفضل لدي في الحي القديم" : "Harbour evening by the old stone pier";

  const found = {}, width = %d, narrow = phone || width < 760;
  document.documentElement.classList.toggle("touch", narrow);
  const see = async (where) => { await wait(120); const o = out(), m = $("main"), wide = m.scrollWidth - m.clientWidth, s = narrow ? small() : [], c = [...new Set(cut())], w = short(), a = aside(); if (o.length || wide > 0 || s.length || c.length || w.length || a.length) found[where] = { ...(o.length && { out: o.slice(0, 7) }), ...(wide > 0 && { wide }), ...(s.length && { small: s.slice(0, 14) }), ...(c.length && { cut: c.slice(0, 9) }), ...(w.length && { short: w }), ...(a.length && { aside: a.slice(0, 7) }) }; };
  try {
    if (!(await until(() => innerWidth === width, 500))) throw new Error("The window is " + innerWidth + " px wide, not " + width);
    await app.edit([{ op: "addPalette", name: own, colors: ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B", "#7A3B57", "#87CEEB"] }]);
    app.paletteId = app.ws.palettes.at(-1).id;
    const c = document.createElement("canvas"); c.width = 640; c.height = 400; const g = c.getContext("2d"); ["#1F7A8C", "#E8A33D", "#D9573F", "#F6F1E4"].forEach((f, i) => { g.fillStyle = f; g.fillRect(i * 160, 0, 160, 400); });
    const url = c.toDataURL("image/png"), pic = new File([Uint8Array.from(atob(url.split(",")[1]), (b) => b.charCodeAt(0))], "sea.png", { type: "image/png" });
    const shut = async () => { $("[role=dialog]")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); app.dialog = null; await wait(200); };
    const options = (group) => $$("[role=radio]", $$("main [role=radiogroup]")[group]);
    for (const lang of languages) {
      await h.language(lang);
      // Nothing is asked of a phone that it can't have: it has a camera, and no Font Finder.
      for (let p = 0; p < h.tools; p++) {
        if (phone && p === 8) continue;
        h.page(p); await wait(p === 8 ? 900 : 380); await see(lang + " " + p);
        if (rest()?.getAttribute("aria-haspopup")) { rest().click(); await until(() => $("[role=menu], [role=dialog]")); await see(lang + " " + p + " menu"); await shut(); }
        // The end of the page stands clear of what is kept above the lower edge.
        const m = $("main"), last = $$("main .body > *").at(-1); m.scrollTop = m.scrollHeight; await see(lang + " " + p + " end");
        if (last?.matches(".dock") && last.previousElementSibling && last.previousElementSibling.getBoundingClientRect().bottom > last.getBoundingClientRect().top + 1) found[lang + " " + p + " under the dock"] = label(last.previousElementSibling);
        m.scrollTop = 0;
      }
      if (phone) { h.page(11); await wait(300); await see(lang + " camera"); }
      else { h.page(8); await until(() => $(".example")); $(".example").click(); await until(() => h.fonts.active?.answer && !h.fonts.active.busy, 900); await wait(500); await see(lang + " font result"); h.fonts.close(); }
      h.page(0); await wait(200); app.settingsOpen = true; await wait(500); await see(lang + " settings");
      for (const [i, tab] of $$("[role=dialog] [role=tab], [role=dialog] nav button").entries()) { tab.click(); await wait(200); await see(lang + " settings " + i); }
      app.settingsOpen = false; await wait(250);
      for (const view of ["grid", "list", "deck"]) { await h.setting("libraryView", view); h.page(1); await wait(350); await see(lang + " palettes " + view); }
      await h.setting("libraryView", "grid");
      app.daily.place = "gallery"; h.page(6); await until(() => $(".wall")); await wait(300); await see(lang + " gallery");
      $(".find .round")?.click(); if (await until(() => $("[role=dialog]"), 20)) { await see(lang + " gallery filters"); await shut(); }
      $(".wall button").click(); await until(() => app.daily.place === "one"); await wait(400); await see(lang + " gallery palette"); app.daily.place = "today";
      app.matrix = { name: own, colors: app.palette.colors.map((x) => ({ hex: x.hex, name: x.name })) }; await wait(400); await see(lang + " matrix"); app.matrix = null; await wait(200);
      app.searching = true; h.page(1); await wait(500); await see(lang + " search"); app.searching = false; await shut();
      h.page(3); await wait(200); await h.image(url); await until(() => $(".frame, .spectrum, .result")); await wait(500); await see(lang + " image"); h.colors().result = null;
      for (const hex of ["#1C63C7", "#E7B93F"]) await app.edit([{ op: "setColor", hex }]);
      h.page(5); await wait(300); if (narrow) { $(".tile .words").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })); await wait(300); await see(lang + " history chosen"); }
      h.page(4); await wait(300); $("main summary")?.click(); await wait(200); await see(lang + " gradient in full");
      h.page(7); h.forge.discard(); h.forge.themeId = ""; await wait(200); if (phone) h.forge.pending = pic; else h.drop(url, "sea.png"); await until(() => h.forge.draft); await wait(300); await see(lang + " theme draft");
      main().click(); await until(() => h.forge.themeId); await wait(400);
      for (const panel of phone ? [0, 1, 2] : [0, 1, 2, 3]) { h.forge.panel = panel; await wait(250); await see(lang + " theme panel " + panel); }
      h.forge.panel = 0; await wait(200); h.forge.editing = true; await until(() => $("[role=dialog]")); await wait(200); await see(lang + " theme color"); await shut();
      options(0).at(-1).click(); await until(() => $(".studio .views")); await wait(500);
      for (let i = 0; i < 5; i++) { h.forge.view.scene = i; await wait(250); await see(lang + " theme preview " + i); }
      if (narrow) { $(".brief .round").click(); await until(() => $("[role=dialog]")); await see(lang + " theme preview options"); await shut(); }
      h.forge.view.scene = 0; options(0)[0].click(); await wait(200); main().click(); await wait(600); await see(lang + " theme export"); await shut();
      h.page(9); await wait(200);
      if (phone) { const given = new DataTransfer(); given.items.add(pic); $("input.files").files = given.files; $("input.files").dispatchEvent(new Event("change", { bubbles: true })); } else h.drop(url, "sea.png");
      await until(() => $(".tile img")); await wait(300); await see(lang + " board");
      const b = app.ws.boards[0]; await app.edit([{ op: "setProject", kind: "board", id: b.id, project: own }, { op: "setProject", kind: "palette", id: app.paletteId, project: own }]);
      h.page(10); await wait(400); await see(lang + " projects"); $$(".project").find((x) => x.textContent.includes(own))?.click(); await until(() => app.level); await wait(400); await see(lang + " project");
      if (narrow) { rest().click(); await until(() => $("[role=menu]")); $$("[role=menuitem]").find((x) => /إزالة عناصر|Take things out/.test(x.textContent)).click(); await until(() => $(".removing")); await wait(200); await see(lang + " project removing"); main().click(); await wait(200); }
      main().click(); await until(() => $("[role=dialog]")); await wait(300); await see(lang + " project add"); await shut();
      app.level?.back(); await wait(200);
      h.page(2); await wait(300); $$(".ground [role=radio]")[1]?.click(); await wait(400); await see(lang + " contrast gradient"); $$(".ground [role=radio]")[0]?.click();
      if (!phone) {
        app.captureMenu = {}; await wait(400); await see(lang + " capture"); app.captureMenu = null; await wait(200);
        window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true })); await wait(400); await see(lang + " commands"); await shut(); if ($("#command-list")) window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true }));
      }
      if (narrow) { $(".bottom button:last-child").click(); await wait(300); await see(lang + " more"); await shut(); }
      app.toasts = [];
    }
  } catch (e) { found.ERROR = String(e) + (e.stack || ""); }
  return JSON.stringify(found); })()"""


def walk(language: str, width: int, **settings) -> str:
    """The walk as one expression, for a page that is `width` wide. `settings` are the app's own, as in its library."""
    return SWEEP % (json.dumps({"reduceMotion": True, **settings}), json.dumps(language), width)


def sweep(language: str, **settings) -> None:
    """One language's walk, W by H."""
    done = threading.Event()
    threading.Thread(target=resize, args=(done,), daemon=True).start()
    try:
        text = run(walk(language, W, **settings) + ".then(__pickerhub.report)", wait=0, timeout=170)
    finally:
        done.set()
    found = json.loads(next(line for line in text.splitlines() if line.startswith("{")))
    for where, what in found.items():
        print(f"FAIL {where}: {json.dumps(what, ensure_ascii=False)}")
    assert not found, f"{len(found)} places"
    print(f"PASS {language}: at {W} px everything is inside the window, whole{', and large enough for a finger' * (W < 760 or APP.name.endswith('mobile'))}")


if __name__ == "__main__":
    for job in sys.argv[1:] or ["ar", "en", "wide"]:
        W, H = (1200, 800) if job == "wide" else (380, 700)
        for language in ("ar", "en") if job == "wide" else (job,):
            sweep(language)
