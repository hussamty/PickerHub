"""A narrow window and a finger, in the real Tauri WebView (docs/audit-2026-12-24.md, M1, M2): at 380 px every
page, sheet and state keeps everything inside the window, and nothing that is pressed is too small.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/small_window.py [ar|en]      X11 only: the window is resized from outside, as a user would
"""
import ctypes
import json
import sys
import threading
import time

from ui_tauri import run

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
# sticks out of what it is in, or is smaller than 44 px (less the border).
SWEEP = r"""(async () => {
  const h = __pickerhub, app = h.app, wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const until = async (test, n = 150) => { for (let i = 0; i < n && !test(); i++) await wait(40); return test(); };
  const seenBox = (e) => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.opacity !== "0"; };
  // The part of the window an element may show in: what clips it, up to a box that scrolls sideways or cuts with an ellipsis.
  const room = (e) => { let l = 0, r = innerWidth; for (let p = e.parentElement; p; p = p.parentElement) { const c = getComputedStyle(p); if (c.textOverflow === "ellipsis" || c.clipPath !== "none") return null; if (c.overflowX === "visible") continue; if (/auto|scroll/.test(c.overflowX) && p.scrollWidth > p.clientWidth && p.tagName !== "MAIN") return null; const b = p.getBoundingClientRect(); l = Math.max(l, b.left); r = Math.min(r, b.right); } return [l, r]; };
  const label = (e) => (e.tagName.toLowerCase() + (e.className && typeof e.className === "string" ? "." + e.className.split(" ").filter((c) => !c.startsWith("svelte-")).slice(0, 2).join(".") : "") + " «" + (e.getAttribute("aria-label") || e.textContent.trim()).replace(/\s+/g, " ").slice(0, 26) + "»");
  const says = (e) => e.matches("button, input, select, textarea, img, svg") || [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
  const out = () => $$("body *").filter((e) => says(e) && seenBox(e) && !e.closest(".announce, .sr-only, .sr, [data-specimen]")).filter((e) => { const at = room(e); if (!at) return false; const r = e.getBoundingClientRect(); return r.right > at[1] + 2 || r.left < at[0] - 2; }).filter((e, _, all) => !all.includes(e.parentElement)).map((e) => label(e) + " " + Math.round(e.getBoundingClientRect().left) + "…" + Math.round(e.getBoundingClientRect().right) + " in " + room(e).map(Math.round).join("…"));
  const PRESS = 'button, a[href], select, textarea, summary, [role=option], [role=menuitem], input:not([type=hidden], [type=file], [type=range]), [role=radio], [role=switch]';
  const small = () => [...new Set($$(PRESS).filter(seenBox).filter((e) => !e.closest("[data-specimen], [aria-hidden=true], .strip, .colors, .shades, .chips:not(.legend *), .views") && !e.matches(".swatch, .knob")).map((e) => (e.matches("input") && e.closest("label")) || e).filter((e) => { const r = e.getBoundingClientRect(); return r.height < 41.5 || r.width < 41.5; }).map((e) => { const r = e.getBoundingClientRect(); return label(e).replace(/ «.*/, "") + " " + Math.round(r.width) + "x" + Math.round(r.height); }))];
  await h.setting("reduceMotion", true); await until(() => innerWidth === %d);

  document.documentElement.classList.add("touch");
  const found = {};
  const see = async (where) => { await wait(120); const o = out(), m = $("main"), wide = m.scrollWidth - m.clientWidth, s = small(); if (o.length || wide > 0 || s.length) found[where] = { ...(o.length && { out: o.slice(0, 7) }), ...(wide > 0 && { wide }), ...(s.length && { small: s.slice(0, 14) }) }; };
  try {
    await app.edit([{ op: "addPalette", name: "Harbour evening", colors: ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B", "#7A3B57", "#87CEEB"] }]);
    app.paletteId = app.ws.palettes.at(-1).id;
    const c = document.createElement("canvas"); c.width = 640; c.height = 400; const g = c.getContext("2d"); ["#1F7A8C", "#E8A33D", "#D9573F", "#F6F1E4"].forEach((f, i) => { g.fillStyle = f; g.fillRect(i * 160, 0, 160, 400); });
    const url = c.toDataURL("image/png");
    const shut = async () => { $("[role=dialog]")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); app.dialog = null; await wait(200); };
    for (const lang of [%s]) {
      await h.language(lang);
      for (let p = 0; p < h.tools; p++) { h.page(p); await wait(p === 8 ? 900 : 380); await see(lang + " " + p); }
      h.page(8); await until(() => $(".example")); $(".example").click(); await until(() => h.fonts.active?.answer && !h.fonts.active.busy, 900); await wait(500); await see(lang + " font result"); h.fonts.close();
      h.page(0); await wait(200); app.settingsOpen = true; await wait(500);
      for (const [i, tab] of $$("[role=dialog] [role=tab], [role=dialog] nav button").entries()) { tab.click(); await wait(200); await see(lang + " settings " + i); }
      app.settingsOpen = false; await wait(250);
      for (const view of ["grid", "list", "deck"]) { await h.setting("libraryView", view); h.page(1); await wait(350); await see(lang + " palettes " + view); }
      await h.setting("libraryView", "grid");
      app.daily.place = "gallery"; h.page(6); await until(() => $(".wall")); await wait(300); await see(lang + " gallery"); app.daily.place = "today";
      app.matrix = { name: "Harbour", colors: app.palette.colors.map((x) => ({ hex: x.hex, name: x.name })) }; await wait(400); await see(lang + " matrix"); app.matrix = null; await wait(200);
      app.searching = true; h.page(1); await wait(500); await see(lang + " search"); app.searching = false; await shut();
      h.page(3); await wait(200); await h.image(url); await until(() => $(".frame, .spectrum, .result")); await wait(500); await see(lang + " image"); h.colors().result = null;
      h.page(7); h.forge.discard(); h.forge.themeId = ""; await wait(200); h.drop(url, "sea.png"); await until(() => h.forge.draft); await wait(300); await see(lang + " theme draft");
      $(".draft .pill-accent")?.click(); await until(() => h.forge.themeId && $(".theme-bar")); await wait(300);
      for (const panel of [0, 1, 2, 3]) { h.forge.panel = panel; await wait(250); await see(lang + " theme panel " + panel); }
      $(".view-switch [role=radio]:last-child").click(); await until(() => $(".studio")); await wait(500);
      for (const [i, tab] of $$(".studio [role=radiogroup]:first-of-type [role=radio]").slice(0, 5).entries()) { tab.click(); await wait(250); await see(lang + " theme preview " + i); }
      $(".view-switch [role=radio]:first-child").click(); await wait(200); $(".theme-bar .pill-accent").click(); await wait(600); await see(lang + " theme export"); await shut();
      h.page(9); await wait(200); h.drop(url, "sea.png"); await until(() => $(".tile img")); await wait(300); await see(lang + " board");
      const b = app.ws.boards[0]; await app.edit([{ op: "setProject", kind: "board", id: b.id, project: "Harbour" }, { op: "setProject", kind: "palette", id: app.paletteId, project: "Harbour" }]);
      h.page(10); await wait(400); await see(lang + " projects"); $$(".project").find((x) => x.textContent.includes("Harbour"))?.click(); await wait(500); await see(lang + " project");
      $(".cards .blank")?.click(); await wait(400); await see(lang + " project add"); await shut();
      $$("button").find((x) => /كل المشاريع|All projects/.test(x.getAttribute("aria-label") || ""))?.click();
      h.page(2); await wait(300); $$(".ground [role=radio]")[1]?.click(); await wait(400); await see(lang + " contrast gradient"); $$(".ground [role=radio]")[0]?.click();
      app.captureMenu = {}; await wait(400); await see(lang + " capture"); app.captureMenu = null; await wait(200);
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true })); await wait(400); await see(lang + " commands"); await shut(); if ($("#command-list")) window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true }));
      const more = $(".bottom button:last-child"); if (more) { more.click(); await wait(300); await see(lang + " more"); await shut(); }
      app.toasts = [];
    }
  } catch (e) { found.ERROR = String(e) + (e.stack || ""); }
  h.report(JSON.stringify(found));})()"""


def sweep(language: str) -> None:
    done = threading.Event()
    threading.Thread(target=resize, args=(done,), daemon=True).start()
    try:
        text = run(SWEEP % (W, json.dumps(language)), wait=0, timeout=170)
    finally:
        done.set()
    found = json.loads(next(line for line in text.splitlines() if line.startswith("{")))
    for where, what in found.items():
        print(f"FAIL {where}: {json.dumps(what, ensure_ascii=False)}")
    assert not found, f"{len(found)} places"
    print(f"PASS {language}: at {W} px everything is inside the window and large enough for a finger")


if __name__ == "__main__":
    for language in sys.argv[1:] or ["ar", "en"]:
        sweep(language)
