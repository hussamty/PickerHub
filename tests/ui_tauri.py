#!/usr/bin/env python3
"""Checks the Tauri interface in the real WebView, on a fixture library (never the user's).

    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/ui_tauri.py [--pages] [--bench]

1. Final yeh: «بني» and «بنى» are drawn large in Noto Kufi at 400 and 700. When WebKit loses the dots
   (newer Kufi builds, docs/tauri-migration-plan.md 5.4) the two render pixel for pixel the same.
2. --pages: every page in Arabic and English, dark and light, saved to dist/qa-tauri.
3. Content security policy: every page, sheet, menu and animation runs without a refusal.
4. --a11y: an axe-core audit of every page and state. It needs a QA interface and no frozen prototypes:
       VITE_QA=1 npm --prefix ui run build
       TAURI_CONFIG='{"app":{"security":{"freezePrototype":false}}}' cargo build -p pickerhub-app --features custom-protocol,qa
5. --bench: frame times on the picker, idle and while the hue slider moves every frame.
"""
import argparse, os, pathlib, re, shutil, signal, subprocess, sys, tempfile, time

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = pathlib.Path(os.environ.get("PICKERHUB_APP", ROOT / "target/debug/pickerhub"))
FIXTURE = ROOT / "crates/store/tests/fixtures/v12-escaped.json"
MESA = pathlib.Path("/usr/share/glvnd/egl_vendor.d/50_mesa.json")
# The tools in the spine, counted where they are listed.
PAGES = len(re.findall(r"\{ title:", (ROOT / "ui/src/lib/tools.ts").read_text()))


def environment(data: pathlib.Path) -> dict[str, str]:
    """What the app is started with: a copy of the fixture library in `data`, and nothing of this machine's own."""
    library = data / "PickerHub"
    if not (library / "workspace.json").exists():
        library.mkdir(parents=True, exist_ok=True)
        shutil.copy(FIXTURE, library / "workspace.json")
    # X11 only: under a Wayland session GTK would open the app on the real desktop, not on Xvfb.
    # Its own config, cache and data folders: the window state and WebKit's files of the PickerHub
    # installed on this machine (same identifier) are never read or overwritten by a test.
    home = data / "xdg"
    env = dict(os.environ, PICKERHUB_DATA_DIR=str(data), GDK_BACKEND="x11", XDG_SESSION_TYPE="x11",
               XDG_CONFIG_HOME=str(home / "config"), XDG_CACHE_HOME=str(home / "cache"), XDG_DATA_HOME=str(home / "data"))
    env.pop("WAYLAND_DISPLAY", None)
    # Drawn by Mesa, as on CI: on Xvfb, NVIDIA's library now and then crashes and takes the page with it.
    if MESA.exists():
        env.setdefault("__EGL_VENDOR_LIBRARY_FILENAMES", str(MESA))
    return env


def run(script: str, shot: pathlib.Path | None = None, wait: int = 1500, timeout: int = 60, data: pathlib.Path | None = None) -> str:
    """Opens the app on a copy of the fixture library, runs `script` and returns what it reported.
    Give `data` to keep the library (and WebView storage) for another run: the app reopened."""
    if data is None:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
            return run(script, shot, wait, timeout, pathlib.Path(tmp))
    env = environment(data) | {"PICKERHUB_EVAL": script, "PICKERHUB_WAIT": str(wait)}
    if shot:
        env["PICKERHUB_SHOT"] = str(shot)
    # A private session bus: the single-instance guard never sees (or raises) a PickerHub the user has open.
    # The answer goes to a file: a service the bus started can outlive the app and would hold a pipe open.
    with tempfile.TemporaryFile("w+") as out:
        app = subprocess.Popen(["dbus-run-session", "--", str(APP)], env=env, stdout=out, stderr=subprocess.DEVNULL, start_new_session=True)
        try:
            app.wait(timeout)
        except subprocess.TimeoutExpired:
            os.killpg(app.pid, signal.SIGKILL)
            app.wait()
            raise
        page_gone(app.pid)
        out.seek(0)
        return out.read()


def page_gone(session: int) -> None:
    """Waits for WebKit's own processes, which end a moment after the app and write its storage and caches until then."""
    for _ in range(100):
        left = 0
        for stat in pathlib.Path("/proc").glob("[0-9]*/stat"):
            try:
                name, rest = stat.read_text().split("(", 1)[1].rsplit(")", 1)
            except OSError:
                continue
            state, _parent, _group, of = rest.split()[:4]
            left += name.startswith("WebKit") and state != "Z" and int(of) == session
        if not left:
            return
        time.sleep(0.05)


def differing(a: Image.Image, b: Image.Image) -> int:
    pa, pb = a.convert("L").tobytes(), b.convert("L").tobytes()
    return sum(1 for x, y in zip(pa, pb) if abs(x - y) > 96)


def final_yeh() -> bool:
    script = """
      const box = document.createElement('div');
      box.style.cssText = 'position:fixed;inset:0;z-index:999;background:#fff;color:#000;display:grid;grid-template-columns:repeat(4,1fr);align-items:center;justify-items:center;font-family:"Noto Kufi Arabic";font-size:120px;line-height:2';
      for (const w of [400, 700]) for (const word of ['\u0628\u0646\u064A', '\u0628\u0646\u0649']) { const s = document.createElement('span'); s.style.fontWeight = w; s.textContent = word; box.append(s); }
      document.body.append(box);
    """
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        path = pathlib.Path(tmp) / "yeh.png"
        run(script, path)
        img = Image.open(path)
    w, h = img.size
    cells = [img.crop((i * w // 4, 0, (i + 1) * w // 4, h)) for i in range(4)]
    ok = True
    for weight, (dotted, dotless) in zip((400, 700), ((cells[0], cells[1]), (cells[2], cells[3]))):
        diff = differing(dotted, dotless)
        good = diff > 200
        ok &= good
        print(f"{'ok  ' if good else 'FAIL'} final yeh at {weight}: «بني» differs from «بنى» in {diff} px")
    return ok


def pages(out: pathlib.Path) -> bool:
    out.mkdir(parents=True, exist_ok=True)
    for lang in ("ar", "en"):
        for theme in ("dark", "light"):
            for page in range(PAGES):
                path = out / f"{lang}-{theme}-{page}.png"
                run(f'__pickerhub.language("{lang}"); __pickerhub.theme("{theme}"); __pickerhub.page({page});', path, wait=1800)
                print(("ok   " if path.exists() else "FAIL ") + str(path.relative_to(ROOT)))
    return all((out / f"{l}-{t}-{p}.png").exists() for l in ("ar", "en") for t in ("dark", "light") for p in range(PAGES))


# Font Finder: its example read and matched, and then each of its views opened in turn. `seen` is
# called with a name for every one of them.
FONT_VIEWS = """
  const fontViews = async (seen) => {
    const ready = async (test) => { for (let i = 0; i < 900 && !test(); i++) await wait(50); };
    const press = (pick) => { const b = [...document.querySelectorAll("button")].find(pick); if (!b) throw new Error("no button: " + pick); b.click(); };
    const shut = async () => { document.querySelector("[role=dialog]")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); await wait(350); };
    h.page(8); await ready(() => document.querySelector(".example")); await seen("font-start");
    document.querySelector(".example").click();
    await ready(() => h.fonts.active?.answer && !h.fonts.active.busy); await wait(700); await seen("font-result");
    document.querySelectorAll(".compare [role=radio]")[1].click(); await wait(300); await seen("font-overlay");
    press((b) => b.matches("button.license")); await ready(() => document.querySelector("[role=dialog] pre")?.textContent); await wait(300); await seen("font-license"); await shut();
    press((b) => b.querySelector("svg.code, .icon") && /^(الكود|Code)$/.test(b.textContent.trim())); await ready(() => document.querySelector("[role=dialog] pre")?.textContent); await wait(300); await seen("font-code"); await shut();
    press((b) => /^(استخدام في مظهر|Use in a theme)$/.test(b.textContent.trim())); await wait(500); await seen("font-apply"); await shut();
    press((b) => /^(الخطوط \\(|Fonts \\()/.test(b.textContent.trim())); await wait(500); await seen("font-library");
    press((b) => /^(إضافة خطوط|Add fonts)$/.test(b.textContent.trim())); await wait(400); await seen("font-import"); h.app.dialog = null; h.app.menu = null; await wait(200); await shut();
    // A region with nothing in it: the page says so.
    h.fonts.add([700, 380, 120, 60]); await ready(() => h.fonts.active && !h.fonts.active.busy); await wait(400); await seen("font-nothing");
    h.fonts.close();
  };
"""

# What Releases 3 to 5 added: a moodboard with one of everything on it, a project, text tested on a gradient
# and a picture, the search over every color and the contrast of every pair. `url` is a small picture.
NEW_VIEWS = """
  const newViews = async (seen, url) => {
    const ready = async (test) => { for (let i = 0; i < 200 && !test(); i++) await wait(50); if (!test()) throw new Error("never came: " + test); };
    const shut = async () => { document.querySelector("[role=dialog]")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); await wait(350); };
    const app = h.app, colors = ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B"];
    await app.edit([{ op: "addPalette", name: "Harbour", colors }]);
    app.paletteId = app.ws.palettes.at(-1).id;
    h.page(9); await wait(300);
    const item = (id, kind, size, more) => ({ id, kind, size, ...more });
    await app.edit([{ op: "saveBoard", board: { id: "tour", name: "Tour", items: [
      item("i1", "color", "small", { colors: ["#D8497B"] }), item("i2", "palette", "wide", { colors, text: "Harbour" }),
      item("i3", "gradient", "wide", { gradient: { id: "g", name: "Dusk", kind: "linear", angle: 90, stops: [{ hex: "#0D2648", pos: 0 }, { hex: "#E7B93F", pos: 100 }] } }),
      item("i4", "note", "small", { text: "Calm, then one loud color" }) ] } }]);
    h.drop(url, "tour.png"); await ready(() => document.querySelector(".tile img")); await wait(500); await seen("moodboard");
    await app.edit([{ op: "setProject", kind: "board", id: "tour", project: "Tour" }, { op: "setProject", kind: "palette", id: app.paletteId, project: "Tour" }]);
    h.page(10); await ready(() => document.querySelector(".project img")); await wait(300); await seen("projects");
    [...document.querySelectorAll(".project")].find((b) => b.textContent.includes("Tour")).click(); await ready(() => document.querySelector(".cards .blank")); await wait(400); await seen("project");
    document.querySelector(".cards .blank").click(); await ready(() => document.querySelector(".sheet")); await wait(400); await seen("project-add"); await shut();
    [...document.querySelectorAll("button")].find((b) => /كل المشاريع|All projects/.test(b.getAttribute("aria-label") || "")).click(); await wait(200);
    h.page(2); await wait(300); document.querySelectorAll(".ground [role=radio]")[1].click(); await wait(400); await seen("text-on-gradient");
    document.querySelectorAll(".ground [role=radio]")[2].click(); await wait(200);
    h.drop(url, "tour.png"); await ready(() => document.querySelector(".verdict")); await wait(400); await seen("text-on-picture");
    document.querySelectorAll(".ground [role=radio]")[0].click();
    app.searching = true; h.page(1); await ready(() => document.querySelector(".sheet")); await wait(400);
    const near = document.querySelector(".sheet .near input"); near.value = "#1C63C7"; near.dispatchEvent(new Event("input", { bubbles: true })); near.dispatchEvent(new Event("change", { bubbles: true }));
    await wait(500); await seen("search"); app.searching = false; await shut();
    app.matrix = { name: "Harbour", colors: colors.map((hex) => ({ hex, name: hex })) }; await wait(500); await seen("matrix"); app.matrix = null; await wait(300);
  };
"""

# Walks every page in both themes and both languages, opens the sheets, menus and dialogs, plays the
# envelope and the image guide, and reports every Content-Security-Policy refusal on the way.
CSP_SWEEP = """
(async () => {
  const h = __pickerhub, wait = (ms) => new Promise((r) => setTimeout(r, ms));
""" + FONT_VIEWS + NEW_VIEWS + """
  await h.setting("reduceMotion", false);
  await h.setting("dailyEnvelope", true);
  for (const lang of ["ar", "en"]) for (const theme of ["dark", "light"]) {
    await h.language(lang); await h.theme(theme);
    for (let p = 0; p < h.tools; p++) {
      h.page(p); await wait(250);
      const select = document.querySelector(".select button, button[aria-haspopup]");
      if (select) { select.click(); await wait(150); document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })); }
    }
  }
  h.app.settingsOpen = true; await wait(300); h.app.settingsOpen = false;
  h.app.captureMenu = {}; await wait(200); h.app.captureMenu = null;
  h.app.choose("x", ["a", "b"]); await wait(200); h.app.dialog = null;
  const c = document.createElement("canvas"); c.width = 64; c.height = 48;
  const g = c.getContext("2d"); g.fillStyle = "#d33"; g.fillRect(0, 0, 32, 48); g.fillStyle = "#3a6"; g.fillRect(32, 0, 32, 48);
  h.page(3); await h.image(c.toDataURL("image/png")); await wait(900);
  // Theme Forge: an image dropped, a theme made from it, each panel and the export sheet.
  h.page(7); await wait(250);
  h.drop(c.toDataURL("image/png"), "sweep.png"); for (let i = 0; i < 100 && !h.forge.draft; i++) await wait(50);
  document.querySelector(".draft .pill-accent")?.click(); for (let i = 0; i < 100 && !h.forge.themeId; i++) await wait(50);
  for (const panel of [1, 2, 3, 0]) { h.forge.panel = panel; await wait(200); }
  document.querySelector(".theme-bar .pill-accent")?.click(); await wait(600);
  document.querySelector("[role=dialog]")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); await wait(400);
  await fontViews(async () => {});
  await newViews(async () => {}, c.toDataURL("image/png"));
  h.page(6); await wait(400);
  [...document.querySelectorAll("button.open")][0]?.click(); await wait(3200);
  h.report(JSON.stringify(h.violations()));
})().catch((e) => __pickerhub.report("ERR " + e + e.stack));
"""


def csp() -> bool:
    text = run(CSP_SWEEP, None, wait=0, timeout=180).strip().splitlines()
    found = text[-1] if text else ""
    good = found == "[]"
    print(f"{'ok  ' if good else 'FAIL'} content security policy: {'no refusals' if good else found or 'no report'}")
    return good


# axe-core on every page in Arabic dark and English light, the sheets, an analysed image and the opened
# envelope. axe ships only in QA interface builds (VITE_QA=1), and it cannot run under Tauri's frozen
# prototypes, so this check needs its own build (see --a11y in the docstring).
A11Y_SWEEP = """
(async () => {
  const h = __pickerhub, wait = (ms) => new Promise((r) => setTimeout(r, ms)), out = {};
""" + FONT_VIEWS + NEW_VIEWS + """
  const add = (where, list) => { for (const v of list || []) { const k = v.id; (out[k] ??= { impact: v.impact, help: v.help, where: [], nodes: new Set() }); out[k].where.push(where); v.nodes.forEach((n) => out[k].nodes.add(n)); } };
  await h.setting("dailyEnvelope", true);
  for (const [lang, theme] of [["ar", "dark"], ["en", "light"]]) {
    await h.language(lang); await h.theme(theme);
    for (let p = 0; p < h.tools; p++) { h.page(p); await wait(400); add(`${lang}-${theme}-${p}`, await h.axe()); }
    h.app.settingsOpen = true; await wait(500); add(`${lang}-${theme}-settings`, await h.axe()); h.app.settingsOpen = false; await wait(300);
    h.app.captureMenu = {}; await wait(400); add(`${lang}-${theme}-capture`, await h.axe()); h.app.captureMenu = null; await wait(300);
  }
  const c = document.createElement("canvas"); c.width = 64; c.height = 48; const g = c.getContext("2d"); g.fillStyle = "#d33"; g.fillRect(0,0,32,48); g.fillStyle = "#3a6"; g.fillRect(32,0,32,48);
  h.page(3); await h.image(c.toDataURL("image/png")); await wait(1500); add("image-result", await h.axe());
  h.page(7); await wait(300);
  h.drop(c.toDataURL("image/png"), "audit.png"); for (let i = 0; i < 100 && !h.forge.draft; i++) await wait(50); await wait(400); add("forge-draft", await h.axe());
  document.querySelector(".draft .pill-accent")?.click(); for (let i = 0; i < 100 && !h.forge.themeId; i++) await wait(50); await wait(600);
  for (const panel of [3, 0, 1, 2]) { h.forge.panel = panel; await wait(500); add(`forge-panel-${panel}`, await h.axe()); }
  document.querySelector(".view-switch [role=radio]:last-child").click(); await wait(250);
  document.querySelector(".studio .modes [role=radio]:last-child").click();
  for (const [i, tab] of [...document.querySelector(".studio [role=radiogroup]").querySelectorAll("[role=radio]")].entries()) {
    tab.click(); await wait(300); add(`forge-preview-${i}`, await h.axe());
  }
  // The inspector's card pinned on a part, a color-vision simulation and a sample's dialog.
  document.querySelector(".studio .tools .inspect").click(); await wait(150);
  const part = document.querySelector(".studio .demo [data-uses~=success]");
  part?.dispatchEvent(new PointerEvent("pointermove", { bubbles: true })); part?.click(); await wait(300);
  add("forge-preview-inspect", await h.axe());
  document.querySelector(".studio .tools .inspect").click(); h.forge.view.vision = 4; await wait(500);
  add("forge-preview-vision", await h.axe()); h.forge.view.vision = 0;
  document.querySelector(".studio [role=radiogroup] [role=radio]:nth-child(2)").click(); await wait(300);
  document.querySelector(".studio .zone .btn")?.click(); await wait(300); add("forge-preview-dialog", await h.axe());
  document.querySelector(".view-switch [role=radio]:first-child").click(); await wait(250);
  document.querySelector(".theme-bar .pill-accent")?.click(); await wait(900); add("forge-export", await h.axe());
  document.querySelector(".sheet")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); await wait(400);
  await fontViews(async (name) => add(name, await h.axe()));
  for (const [lang, theme] of [["en", "light"], ["ar", "dark"]]) {
    await h.language(lang); await h.theme(theme);
    await newViews(async (name) => add(`${lang}-${theme}-${name}`, await h.axe()), c.toDataURL("image/png"));
  }
  // The envelope was asked for at the start and is still sealed; then the palette, its facts and the gallery.
  h.page(6); await wait(300); [...document.querySelectorAll("button.open")][0]?.click(); await wait(4200); add("daily-open", await h.axe());
  h.app.daily.place = "gallery"; await wait(700); add("gallery", await h.axe());
  h.report(JSON.stringify(Object.fromEntries(Object.entries(out).map(([k, v]) => [k, { ...v, nodes: [...v.nodes].slice(0, 8), where: [...new Set(v.where)] }]))));
})().catch((e) => __pickerhub.report("ERR " + e));
"""


def a11y() -> bool:
    import json
    text = run(A11Y_SWEEP, None, wait=0, timeout=280).strip().splitlines()
    try:
        found = json.loads(text[-1])
    except (ValueError, IndexError):
        print("FAIL accessibility: " + (text[-1] if text else "no report"))
        return False
    for k, v in found.items():
        print(f"FAIL accessibility {k} [{v['impact']}] {v['help']}: {', '.join(v['where'][:6])} · {'; '.join(v['nodes'][:3])}")
    if not found:
        print("ok   accessibility: no axe violations on any page, sheet or state")
    return not found


def bench() -> bool:
    text = run("__pickerhub.bench()", None, wait=0, timeout=90).strip()
    print(text or "FAIL no benchmark output")
    return bool(text)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pages", action="store_true")
    ap.add_argument("--bench", action="store_true")
    ap.add_argument("--a11y", action="store_true")
    args = ap.parse_args()
    if not APP.exists():
        sys.exit("build first: cargo build -p pickerhub-app --features custom-protocol,qa")
    ok = final_yeh()
    ok &= csp()
    if args.pages:
        ok &= pages(ROOT / "dist/qa-tauri")
    if args.bench:
        ok &= bench()
    if args.a11y:
        ok &= a11y()
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
