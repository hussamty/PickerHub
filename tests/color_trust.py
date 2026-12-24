"""The audit's failures in the real Tauri WebView (docs/audit-2026-12-24.md, F1 to F6 and Q1 to Q5): each
is replayed through the page's own controls, and each used to give a wrong color, a wrong result or a
lost palette.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/color_trust.py
"""
import json, os, pathlib, tempfile

from PIL import Image
from ui_tauri import run

CSS = """/* Brand colors */
:root {
  /* the blue; main */ --brand: #336699;
  --radius: 8px;
  --soft: rgb(135 206 235); --deep: oklch(70% 0.1 200);
  --veil: #33669980;
  --z: 100;
  --last: #c8553d
}
"""

SCRIPT = r"""
(async () => {
  const h = __pickerhub, app = h.app;
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const $ = (s) => document.querySelector(s), $$ = (s) => [...document.querySelectorAll(s)];
  const results = [];
  function check(name, ok, seen) { if (!ok) throw new Error(name + (seen === undefined ? "" : ": " + JSON.stringify(seen))); results.push(name); }
  async function until(test, what) { for (let i = 0; i < 120; i++) { if (test()) return; await wait(35); } throw new Error("Timed out: " + (what ?? test)); }
  const type = (el, v) => { el.focus(); el.value = v; el.dispatchEvent(new Event("input", { bubbles: true })); el.dispatchEvent(new Event("change", { bubbles: true })); };
  const press = (key, more = {}) => window.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }));
  const undo = () => press("z", { ctrlKey: true }), redo = () => press("y", { ctrlKey: true });
  const button = (name, root = document) => [...root.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith(name) || b.getAttribute("aria-label") === name);
  const pointer = (el, kind, x, y) => el.dispatchEvent(new PointerEvent(kind, { bubbles: true, pointerId: 1, clientX: x, clientY: y, button: 0, isPrimary: true }));
  try {
    await h.language("en");
    await h.setting("reduceMotion", true);

    // F1 and Q5: the Picker reads what CSS reads, and says what it changed.
    app.page = 0;
    await until(() => $("#hex-field"));
    const enter = async (text, hex) => { type($("#hex-field"), text); $("#hex-field").form.requestSubmit(); await until(() => app.ws.color === hex, text + " as " + hex + ", got " + app.ws.color); };
    await enter("rgb(20% 40% 60%)", "#336699");
    await enter("rebeccapurple", "#663399");
    await enter("hsl(210deg 50% 40%)", "#336699");
    check("Percentages, names and units are read as CSS reads them", true);
    app.contrastBg = "#111111";
    await enter("rgba(255, 0, 0, 0.5)", "#880909");
    await until(() => $(".notes button"), "the blending note");
    check("A blended color says so and offers the solid one", $(".notes").textContent.includes("#111111") && $(".notes button").textContent.includes("#FF0000"), $(".notes").textContent);
    $(".notes button").click();
    await until(() => app.ws.color === "#FF0000", "the solid color");
    check("The solid color is one press away", !$(".notes"));
    await enter("oklch(70 0.1 200)", "#FFFFFF");
    await until(() => $(".notes button"), "the other reading");
    button("Did you mean oklch(70% 0.1 200)?").click();
    await until(() => app.ws.color === "#40B1B7", "the likely color");
    check("A lightness without its percent sign is offered with it", true);

    // F3 and F4: one verdict, never rounded up, for the text's real size.
    app.contrastFg = "#058A25"; app.contrastBg = "#FFFFFF";
    Object.assign(app.tools, { usage: "text", contrastTarget: 4.5, textSize: 16, weight: 400, opacity: 100 });
    app.page = 2;
    await until(() => $(".verdict .ratio"));
    check("4.498 is written 4.49 and fails", $(".verdict .ratio").textContent === "4.49:1" && $(".verdict").classList.contains("fail"), $(".verdict").textContent);
    app.tools.textSize = 48; app.tools.weight = 700;
    await until(() => !$(".verdict").classList.contains("fail"), "large text");
    check("Large bold text needs 3:1", $(".verdict").textContent.includes("3:1"));
    app.contrastFg = "#949494"; app.tools.usage = "ui";
    await until(() => $(".preview .parts"), "the interface sample");
    check("Interface elements need 3:1", !$(".verdict").classList.contains("fail"), $(".verdict").textContent);
    app.tools.usage = "text"; app.tools.textSize = 16; app.tools.weight = 400;
    await until(() => $$(".way").length >= 2, "the fixes");
    const way = $(".way"); const before = app.contrastFg + app.contrastBg;
    way.click();
    await until(() => !$(".verdict").classList.contains("fail"), "the fix");
    check("The first fix reaches the target", app.contrastFg + app.contrastBg !== before);

    // F5: undo on this page takes back the pair, then names the library's step before taking it.
    await app.edit([{ op: "addPalette", name: "Keep me", colors: ["#336699", "#FFFFFF"] }]);
    const kept = () => app.ws.palettes.some((p) => p.name === "Keep me");
    type($("#contrast-fg"), "#123456");
    await until(() => app.contrastFg === "#123456", "the new text color");
    document.activeElement.blur();
    undo();
    await until(() => app.contrastFg !== "#123456", "undoing the pair");
    check("Undo on Contrast takes back the color and keeps the palette", kept());
    redo();
    await until(() => app.contrastFg === "#123456", "redoing the pair");
    for (let i = 0; i < 40 && app.pageSteps.canUndo; i++) { undo(); await wait(10); }
    app.toasts = [];
    undo();
    await until(() => $(".toast .act"), "the warning");
    check("The next undo only says what it would take back", kept() && $(".toast").textContent.includes("Add palette"), $(".toast").textContent);
    $(".toast .act").click();
    await until(() => !kept(), "undoing the palette");
    await until(() => [...$$(".toast")].some((x) => x.textContent.includes("Undone: Add palette")), "what was undone");
    button("Redo", [...$$(".toast")].at(-1)).click();
    await until(kept, "redoing the palette");
    check("A message says what was undone and can bring it back", true);

    // Q1: a drag is one step, and undo goes back to where it began.
    app.gradientDraft = { id: "", name: "Test", type: "linear", angle: 90, stops: [{ hex: "#2856B4", pos: 0 }, { hex: "#87CEEB", pos: 100 }] }; app.gradientBaseline = JSON.stringify(app.gradientDraft); app.page = 4;
    await until(() => $("input.angle"), "the angle");
    const angle = $("input.angle");
    pointer(angle, "pointerdown", 0, 0);
    for (let a = 91; a <= 260; a++) { angle.value = String(a); angle.dispatchEvent(new Event("input", { bubbles: true })); if (a % 20 === 0) await wait(5); }
    await wait(20);
    pointer(angle, "pointerup", 0, 0);
    await until(() => app.gradientDraft.angle === 260, "the drag");
    angle.focus();
    undo();
    await until(() => app.gradientDraft.angle === 90, "one undo for the whole drag, got " + app.gradientDraft.angle);
    check("Undo after a long drag returns to 90°", true);
    // Q3: the bar shows the blend that is chosen.
    app.page = 0; await wait(60);
    app.gradientDraft = { ...JSON.parse(JSON.stringify(app.gradientDraft)), interpolation: "oklch", conic: true }; app.page = 4;
    await until(() => $(".bar .blend"), "the bar");
    check("The stop bar blends like the gradient, and a conic one is drawn", $(".bar .blend").style.getPropertyValue("--blend").includes("in oklch") && $(".preview span").style.background.includes("conic-gradient"), $(".bar .blend").getAttribute("style"));

    app.page = 0; await wait(60);
    app.gradientDraft = { id: "", name: "Out: dusk", type: "linear", angle: 90, interpolation: "", stops: [{ hex: "#2856B4", pos: 0 }, { hex: "#FFD166", pos: 100 }] }; app.page = 4;
    await until(() => button("Export"), "the export button");
    button("Export").click();
    await until(() => $("[role=menu]"));
    button("PNG picture", $("[role=menu]")).click();
    await until(() => $$(".toast").some((x) => x.textContent.includes("File saved")), "the gradient's picture");
    check("A gradient is saved as a picture", true);

    // F6: an ordinary style sheet, seen before it is saved.
    app.page = 1;
    await until(() => $(".toolbar"), "the palettes");
    app.edit([{ op: "addPalette", name: "Target", colors: ["#336699"] }]).then(() => (app.paletteId = app.ws.palettes.at(-1).id));
    await until(() => app.palette?.name === "Target");
    button("Palette tools").click();
    await until(() => $("[role=menu]"));
    button("Import palette", $("[role=menu]")).click();
    await until(() => $("[role=dialog] .swatches"), "the import preview");
    const sheet = $("[role=dialog]").textContent;
    check("The preview counts colors, skipped lines and transparency", /Colors found: 5/.test(sheet) && /lines skipped: 2/.test(sheet) && /solid color: 1/.test(sheet), sheet);
    check("Nothing is saved before it is chosen", app.palette.colors.length === 1);
    button("Save as a new palette", $("[role=dialog]")).click();
    await until(() => app.palette?.name === "brand" && !$("[role=dialog]"), "the imported palette");
    check("Every color of the style sheet is there", app.palette.colors.map((c) => c.hex).join() === "#336699,#87CEEB,#40B1B7,#336699,#C8553D", app.palette.colors.map((c) => c.name + c.hex));

    // Q8: a color the palette already has.
    app.toasts = [];
    app.edit([{ op: "setColor", hex: "#336699" }]).then(() => button("Add selected color").click());
    await until(() => $$(".toast").some((x) => x.textContent.includes("already has this color") && x.querySelector(".act")), "the duplicate notice");
    check("A duplicate is noticed, not added", app.palette.colors.length === 5, app.palette.colors.length);
    check("No content policy refusals", h.violations().length === 0, h.violations());
    await h.report(JSON.stringify({ results }));
  } catch (e) { await h.report(JSON.stringify({ results, error: String(e) + " " + (e.stack ?? "") })); }
})();
"""

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        file = pathlib.Path(tmp) / "brand.css"
        file.write_text(CSS)
        choice = pathlib.Path(tmp) / "choice"
        choice.write_text(str(file))
        os.environ["PICKERHUB_CHOOSE"] = str(choice)
        saves = pathlib.Path(tmp) / "saves"
        saves.mkdir()
        os.environ["PICKERHUB_SAVES"] = str(saves)
        output = run(SCRIPT, wait=0, timeout=90)
        picture = saves / "Out- dusk.png"
        if picture.exists():
            image = Image.open(picture).convert("RGB")
            w, h = image.size
            for x, want in [(0, (0x28, 0x56, 0xB4)), (w // 2, (0x94, 0x94, 0x8D)), (w - 1, (0xFF, 0xD1, 0x66))]:
                seen = image.getpixel((x, h // 2))
                assert max(abs(a - b) for a, b in zip(seen, want)) <= 1, (x, seen, want)
            print("PASS The picture has the gradient's own colors")
    result = json.loads(next(line for line in output.splitlines() if line.startswith('{"results"')))
    for name in result["results"]:
        print("PASS", name)
    if "error" in result:
        raise AssertionError(result["error"])
