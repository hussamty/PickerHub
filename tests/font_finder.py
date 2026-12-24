#!/usr/bin/env python3
"""Font Finder end to end, through the controls of the real Tauri WebView, on a fixture library.

    cargo build -p pickerhub-app --features custom-protocol,qa
    dbus-run-session -- xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/font_finder.py

The pictures are drawn here by FreeType (through Pillow), not by the app's own rasterizer.

1. In English: a pasted screenshot with an English heading and an Arabic line below it → both read
   and matched, one region by keyboard and one drawn with the pointer → a correction typed while a
   reading runs is kept, and a picture replaced while it is read leaves nothing behind → color
   analysis goes on beside it → a typeface that is on no computer is not named, and open
   alternatives are offered, one of which is saved with its license → the same typeface added from a
   file is then found, with no license claimed and nothing to save → it goes in a theme beside an
   Arabic font, undone and redone, and out as CSS and Flutter → a pack that is no pack is refused.
2. The app reopened on the same library, in Arabic, with that font's file gone: the theme still names
   it and says it is missing; no picture, no text and no region came back.
3. On disk: the saved archive holds the exact catalog file and its license, the library file holds
   both fonts, and nothing in the data folder holds the pictures or the text in them.
"""
import argparse
import base64
import hashlib
import io
import json
import os
import pathlib
import sys
import tempfile
import threading
import time
import zipfile

from PIL import Image, ImageDraw, ImageFont

import wave_font
from ui_tauri import APP, ROOT, run

FONTS = ROOT / "src-tauri/resources/fonts/files"


def picture(size, lines, ground="#ffffff"):
    """[(text, font file or bytes, weight, size, x, baseline, color)] as a data URL."""
    page = Image.new("RGB", size, ground)
    draw = ImageDraw.Draw(page)
    for text, font, weight, px, x, y, color in lines:
        source = io.BytesIO(font) if isinstance(font, bytes) else str(FONTS / font)
        face = ImageFont.truetype(source, px, layout_engine=ImageFont.Layout.RAQM)
        if weight:
            face.set_variation_by_axes([weight])
        arabic = any("\u0600" <= c <= "\u06ff" for c in text)
        draw.text((x, y), text, font=face, fill=color, anchor="ls", direction="rtl" if arabic else "ltr", language="ar" if arabic else "en")
    out = io.BytesIO()
    page.quantize(64, dither=Image.Dither.NONE).save(out, "PNG", optimize=True)
    return "data:image/png;base64," + base64.b64encode(out.getvalue()).decode()


HEAD, BODY, CORRECT = "Harbor lights tonight", "مكتبة الألوان الجديدة", "Harbor lights at dawn"

COMMON = r"""
  const h = __pickerhub, { app, forge, fonts } = h;
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const pause = (ms = 35) => new Promise((r) => setTimeout(r, ms));
  async function until(test, what, tries = 900) {
    for (let i = 0; i < tries; i++) { try { if (test()) return; } catch {} await pause(); }
    throw new Error("timed out waiting for " + what);
  }
  const results = [];
  function check(name, ok, detail = "") { if (!ok) throw new Error(name + (detail ? ": " + detail : "")); results.push(name); }
  const button = (text, root = document) => [...root.querySelectorAll("button")].find((b) => b.textContent.trim().includes(text));
  const press = (target, key, more = {}) => target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }));
  const sheet = () => document.querySelector("[role=dialog]");
  const closed = () => until(() => !sheet(), "the sheet to close");
  const file = (url, name) => new File([Uint8Array.from(atob(url.split(",")[1]), (c) => c.charCodeAt(0))], name, { type: "image/png" });
  function paste(url, name = "shot.png") {
    const data = new DataTransfer(); data.items.add(file(url, name));
    document.body.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
  }
  const settled = (what) => until(() => fonts.active && !fonts.active.busy && (fonts.active.answer || fonts.active.error), what);
  const run = () => fonts.active.answer.runs[fonts.active.run];
  const first = () => run()?.candidates[0];
  function type(input, value) { input.value = value; input.dispatchEvent(new Event("input", { bubbles: true })); }
  const theme = () => app.ws.themes?.find((d) => d.id === forge.themeId);
  const font = (role, script) => theme()?.typography?.[role]?.[script];
"""

FIRST = r"""
(async () => {
""" + COMMON + r"""
  try {
    await h.setting("reduceMotion", true); await h.language("en"); await h.theme("light");
    h.page(8);
    await until(() => button("Choose image"), "the first screen");
    check("The page opens with nothing read", !fonts.source && document.querySelector("#font-start-title"));
    await until(() => fonts.library && !fonts.indexing, "the fonts to be read");
    check("The bundled fonts are ready", fonts.library.families >= 25, String(fonts.library.families));

    // 1. A screenshot with two scripts.
    paste(PAIR);
    await until(() => fonts.source && fonts.searched, "the lines");
    check("Both lines are proposed", fonts.lines.length === 2, JSON.stringify(fonts.lines));
    await settled("the first reading");
    const rows = [...fonts.lines].sort((a, b) => a[1] - b[1]);
    fonts.regions.slice().forEach((r) => fonts.drop(r));
    // The heading, with the keyboard: a new region moved and sized onto it.
    button("New region").click();
    await until(() => document.activeElement?.dataset.region, "the new region to take focus");
    const target = rows[0].map(Math.round);
    for (let i = 0; i < 900; i++) {
      const [x, y, w, hh] = fonts.active.rect, [tx, ty, tw, th] = target;
      const at = document.activeElement;
      if (Math.abs(w - tw) > 1) press(at, w < tw ? "ArrowRight" : "ArrowLeft", { shiftKey: true, ctrlKey: Math.abs(w - tw) > 10 });
      else if (Math.abs(hh - th) > 1) press(at, hh < th ? "ArrowDown" : "ArrowUp", { shiftKey: true, ctrlKey: Math.abs(hh - th) > 10 });
      else if (Math.abs(x - tx) > 1) press(at, x < tx ? "ArrowRight" : "ArrowLeft", { ctrlKey: Math.abs(x - tx) > 10 });
      else if (Math.abs(y - ty) > 1) press(at, y < ty ? "ArrowDown" : "ArrowUp", { ctrlKey: Math.abs(y - ty) > 10 });
      else break;
      if (i % 20 === 0) await pause(1);
    }
    check("A region is placed by keyboard alone", fonts.active.rect.every((v, i) => Math.abs(v - target[i]) <= 2), JSON.stringify([fonts.active.rect, target]));
    await pause(400); await settled("the heading");
    check("The English text is read", fonts.active.answer.transcription.text === HEAD, fonts.active.answer.transcription.text);
    check("The English family is found", first().family === "Montserrat" && run().identity === "likely", JSON.stringify([first().family, run().identity]));
    check("Its weight comes with it", run().candidates[0].weightRange[0] <= 700 && run().candidates[0].weightRange[1] >= 700, JSON.stringify(first().weightRange));
    const head = fonts.active;
    // The Arabic line, with the pointer.
    const view = document.querySelector(".stage .view"), page = view.querySelector("img").getBoundingClientRect(), k = page.width / fonts.source.width;
    view.setPointerCapture = () => {};
    const at = (x, y) => ({ clientX: page.left + x * k, clientY: page.top + y * k, button: 0, pointerId: 7, bubbles: true, cancelable: true });
    const [ax, ay, aw, ah] = rows[1];
    view.dispatchEvent(new PointerEvent("pointerdown", at(ax, ay)));
    view.dispatchEvent(new PointerEvent("pointermove", at(ax + aw / 2, ay + ah / 2)));
    view.dispatchEvent(new PointerEvent("pointermove", at(ax + aw, ay + ah)));
    view.dispatchEvent(new PointerEvent("pointerup", at(ax + aw, ay + ah)));
    await until(() => fonts.regions.length === 2 && fonts.active !== head, "the drawn region");
    await settled("the Arabic line");
    check("The Arabic text is read", fonts.active.answer.transcription.text === BODY, fonts.active.answer.transcription.text);
    check("The Arabic family is found in the English interface", first().family === "Tajawal", first().family);
    const arabic = fonts.active;
    const inked = () => { const c = document.querySelector(".compare canvas"); return c.getContext("2d").getImageData(0, 0, c.width, c.height).data.some((v, i) => i % 4 === 3 && v > 200); };
    await until(inked, "the comparison"); check("The comparison draws the candidate itself", inked());
    button("Overlay").click(); await until(() => document.querySelector(".compare input[type=range]"), "the overlay");
    // Preview text changes the drawing and nothing else.
    const order = run().candidates.map((c) => c.faceId).join();
    type(document.querySelector(".sample input"), "مرحبا"); await pause(500);
    check("Other preview text keeps the ranking", run().candidates.map((c) => c.faceId).join() === order && !arabic.busy);
    type(document.querySelector(".sample input"), "");

    // 2. A correction while another reading runs, then a picture replaced while it is read.
    fonts.select(head);
    fonts.analyse(arabic, 0); await pause(5);
    type(document.querySelector("#font-text"), "Harbor lights tonite"); await pause(40);
    type(document.querySelector("#font-text"), HEAD);
    await until(() => !head.busy && head.answer?.transcription.origin === "user", "the corrected text");
    check("What was typed is what was matched", head.typed === HEAD && head.answer.transcription.text === HEAD && head.answer.runs[0].candidates[0].family === "Montserrat");
    fonts.stop(arabic); fonts.reread(head); await pause(30);
    paste(OTHER, "second.png"); await pause(10);
    const colors = h.image(PAIR, "colors.png");
    await until(() => fonts.source?.name.startsWith("second"), "the second picture");
    await settled("the second picture's text"); await colors; await pause(900);
    check("Only the latest picture's text is on show", fonts.regions.length === 1 && fonts.active.answer.transcription.text === CORRECT, JSON.stringify(fonts.regions.map((r) => r.text)));
    check("Color analysis was not disturbed", h.colors().result.name === "colors" && h.colors().result.colors.length > 1);

    // 3. A typeface that is not here.
    paste(ABSENT, "absent.png");
    await until(() => fonts.source?.name.startsWith("absent"), "the third picture"); await settled("the third picture's text");
    if (fonts.active.answer.transcription.text !== "Quick image 2026") { type(document.querySelector("#font-text"), "Quick image 2026"); await pause(500); await settled("the typed text"); }
    check("A typeface that is not here is not named", run().identity !== "likely", JSON.stringify([run().identity, first()?.family]));
    const open = run().alternatives;
    check("Every alternative is verified open and can be saved", open.length > 0 && open.length <= 3 && open.every((c) => c.license.status === "verifiedOpen" && c.license.actions.includes("saveWithLicense")), JSON.stringify(open.map((c) => c.license)));
    fonts.active.picked = open[0].faceId;
    const saved = await invoke("font_save", { face: open[0].faceId });
    check("An alternative is saved", !!saved, String(saved));
    results.push("SAVED " + JSON.stringify([open[0].family, saved]));
    [...document.querySelectorAll("button.license")][0].click();
    await until(() => /open font license|apache license/i.test(sheet()?.querySelector("pre")?.textContent), "the license").catch((e) => { throw new Error(e.message + ": " + sheet()?.textContent.slice(0, 300)); });
    press(sheet(), "Escape"); await closed();

    // 4. The same typeface, added from a file.
    const added = await fonts.addFonts("file");
    check("A font is added from a file", added?.faces === 1 || added?.source?.faces === 1 || fonts.library.sources.length === 1, JSON.stringify(added));
    await until(() => first()?.family === "PickerHub Wave", "the added typeface"); await settled("it");
    check("Once added, it is found", run().identity === "likely", JSON.stringify(run().identity));
    check("No license is claimed for it", first().license.status === "unknown" && !first().license.actions.length, JSON.stringify(first().license));
    const refused = await invoke("font_save", { face: first().faceId }).then(() => "saved", (e) => e.code);
    check("An unverified font cannot be saved", refused !== "saved", refused);
    const linked = await invoke("font_link", { face: first().faceId, action: "sourcePage" }).then(() => "opened", (e) => e.code);
    check("Nor a source opened for it", linked !== "opened", linked);

    // 5. Into a theme, with an Arabic font beside it.
    h.page(7); await until(() => button("Choose image"), "Theme Forge");
    h.drop(PAIR, "poster.png"); await until(() => forge.draft && !forge.busy, "the draft");
    check("Theme Forge offers its picture's fonts", !!button("Find fonts in this image"));
    document.querySelector(".draft .pill-accent").click();
    await until(() => forge.themeId && theme(), "the theme");
    check("A theme starts without fonts", !theme().typography);
    const before = await invoke("theme_export", { id: forge.themeId, format: "css", modes: ["light"] });
    const plain = JSON.stringify(before);
    h.page(8); await until(() => button("Use in a theme"), "the result again");
    button("Use in a theme").click(); await until(() => button("Add to theme", sheet()), "the theme sheet");
    button("Add to theme", sheet()).click();
    await until(() => font("heading", "latin")?.family === "PickerHub Wave", "the English heading font"); await closed();
    paste(PAIR); await until(() => fonts.source?.name.startsWith("shot") && fonts.searched, "the first picture again");
    fonts.add([...fonts.lines].sort((a, b) => b[1] - a[1])[0]); await settled("the Arabic line again");
    button("Use in a theme").click(); await until(() => button("Add to theme", sheet()), "the theme sheet");
    button("Add to theme", sheet()).click();
    await until(() => font("heading", "arabic")?.family === "Tajawal", "the Arabic heading font"); await closed();
    check("Each script keeps its own font", font("heading", "latin").family === "PickerHub Wave" && !font("body", "latin"));
    await app.undo(); await until(() => !font("heading", "arabic"), "the undo");
    check("Undo takes back one font", font("heading", "latin")?.family === "PickerHub Wave");
    await app.redo(); await until(() => font("heading", "arabic")?.family === "Tajawal", "the redo");
    h.page(7); await until(() => document.querySelector(".inspector"), "the editor");
    forge.panel = 3; await until(() => document.querySelectorAll(".slot canvas").length === 2, "both specimens");
    check("Both directions are previewed", document.querySelector('[data-font="heading-arabic"] .specimen').dir === "rtl" && document.querySelector('[data-font="heading-latin"] .specimen').dir === "ltr");
    button("Export", document.querySelector(".theme-bar")).click();
    await until(() => sheet()?.querySelector("pre")?.textContent.includes("PickerHub Wave"), "the CSS export");
    const css = sheet().querySelector("pre").textContent;
    check("CSS names both fonts and no made-up address", css.includes('"Tajawal"') && !/https?:/.test(css.replace(/\/\*[\s\S]*?\*\//g, "")));
    button("Flutter", sheet()).click();
    await until(() => sheet().querySelector("pre")?.textContent.includes("TextStyle"), "the Flutter export");
    check("Flutter gets text styles without a made-up size", !sheet().querySelector("pre").textContent.includes("fontSize"));
    button("pubspec", sheet()).click(); await until(() => sheet().querySelector("pre")?.textContent.includes("fonts:"), "the pubspec export");
    press(sheet(), "Escape"); await closed();
    document.querySelector('[data-font="heading-arabic"] .round').click(); await until(() => !font("heading", "arabic"), "one font removed");
    await app.undo(); await until(() => font("heading", "arabic"), "it back");
    await app.undo(); await app.undo(); await until(() => !theme().typography, "no fonts again");
    check("Without fonts the colors export as before", JSON.stringify(await invoke("theme_export", { id: forge.themeId, format: "css", modes: ["light"] })) === plain);
    await app.redo(); await app.redo(); await until(() => font("heading", "arabic") && font("heading", "latin"), "both again");

    // 6. A pack that is no pack, and the library's view.
    h.page(8); await until(() => button("Fonts ("), "the page");
    button("Fonts (").click(); await until(() => sheet()?.textContent.includes("PickerHub's open fonts"), "the list of fonts");
    const count = fonts.library.families;
    await fonts.addFonts("pack");
    check("A file that is no pack is refused and changes nothing", fonts.libraryError && fonts.library.families === count, JSON.stringify(fonts.libraryError));
    await until(() => sheet().querySelector("[role=alert]"), "the refusal");
    press(sheet(), "Escape"); await closed();
    check("No content-security refusals", h.violations().length === 0, JSON.stringify(h.violations()));
    await pause(700);
    h.report(JSON.stringify({ results }));
  } catch (e) { h.report(JSON.stringify({ results, error: String(e?.message ?? JSON.stringify(e)), stack: e?.stack })); }
})();
"""

SECOND = r"""
(async () => {
""" + COMMON + r"""
  try {
    await h.language("ar"); await h.theme("dark");
    h.page(8); await until(() => button("اختيار صورة"), "the first screen");
    check("No picture or text came back", !fonts.source && !fonts.regions.length && !document.querySelector("#font-text"));
    await until(() => fonts.library && !fonts.indexing, "the fonts");
    check("The added file is said to be missing", fonts.library.sources[0]?.missing === true, JSON.stringify(fonts.library.sources));
    h.page(7); await until(() => document.querySelector(".inspector"), "the theme");
    forge.panel = 3;
    await until(() => document.querySelector('[data-font="heading-latin"]')?.textContent.includes("غير موجود على هذا الجهاز"), "the missing font's note");
    check("The missing font keeps its name", document.querySelector('[data-font="heading-latin"]').textContent.includes("PickerHub Wave") && !document.querySelector('[data-font="heading-latin"] canvas'));
    check("The font that is here is drawn", !!document.querySelector('[data-font="heading-arabic"] canvas'));
    check("No content-security refusals", h.violations().length === 0, JSON.stringify(h.violations()));
    h.report(JSON.stringify({ results }));
  } catch (e) { h.report(JSON.stringify({ results, error: String(e?.message ?? JSON.stringify(e)), stack: e?.stack })); }
})();
"""


def outcome(name: str, text: str) -> list[str]:
    line = next((x for x in reversed(text.splitlines()) if x.startswith("{")), "")
    if not line:
        sys.exit(f"FAIL {name}: no report\n{text[-1500:]}")
    data = json.loads(line)
    for r in data["results"]:
        if not r.startswith("SAVED"):
            print("ok  ", r)
    if "error" in data:
        sys.exit(f"FAIL {name}: {data['error']}\n{data.get('stack') or ''}")
    return data["results"]


def main():
    argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter).parse_args()
    if not APP.exists():
        sys.exit(f"build it first: {APP}")
    wave = wave_font.make()
    pair = picture((900, 330), [(HEAD, "Montserrat[wght].ttf", 700, 62, 50, 120, "#1b2a41"), (BODY, "Tajawal-Bold.ttf", None, 60, 260, 250, "#1b2a41")])
    other = picture((900, 200), [(CORRECT, "PlayfairDisplay[wght].ttf", 400, 58, 40, 120, "#f4ead7")], ground="#20303a")
    absent = picture((900, 200), [("Quick image 2026", wave, None, 80, 40, 125, "#222222")])
    values = {"PAIR": pair, "OTHER": other, "ABSENT": absent, "HEAD": HEAD, "BODY": BODY, "CORRECT": CORRECT}
    first = "const " + ", ".join(f"{k} = {json.dumps(v)}" for k, v in values.items()) + ";" + FIRST
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        data, outside = pathlib.Path(tmp) / "data", pathlib.Path(tmp) / "outside"
        saves, added = outside / "saved", outside / "wave.ttf"
        saves.mkdir(parents=True)
        data.mkdir()
        added.write_bytes(wave)
        (outside / "choose").write_text(str(added))
        broken = outside / "broken.phfonts"
        broken.write_bytes(b"PK\x03\x04 this is no pack")

        def next_choice():
            """Once the typeface is in, the next file chosen is a broken pack."""
            for _ in range(1500):
                time.sleep(0.1)
                kept = (data / "PickerHub/fonts").glob("*.json")
                if any("wave.ttf" in f.read_text(errors="ignore") for f in kept):
                    (outside / "choose").write_text(str(broken))
                    return

        threading.Thread(target=next_choice, daemon=True).start()
        os.environ.update(PICKERHUB_CHOOSE=str(outside / "choose"), PICKERHUB_SAVES=str(saves))
        done = outcome("first run", run(first, None, wait=0, timeout=170, data=data))
        added.unlink()
        outcome("reopened", run(SECOND, None, wait=0, timeout=90, data=data))

        family, saved = json.loads(next(r for r in done if r.startswith("SAVED"))[6:])
        archive = zipfile.ZipFile(next(saves.glob("*.zip")))
        manifest = (ROOT / "src-tauri/resources/fonts/manifest.json").read_text()
        fonts = [n for n in archive.namelist() if n.endswith((".ttf", ".otf"))]
        notes = [archive.read(n).decode() for n in archive.namelist() if n.endswith(".txt")]
        assert fonts and all(hashlib.sha256(archive.read(n)).hexdigest() in manifest for n in fonts), archive.namelist()
        assert any("SIL OPEN FONT LICENSE" in n.upper() or "APACHE LICENSE" in n.upper() for n in notes), archive.namelist()
        print(f"ok   The saved archive of {family} holds the catalog's own file and its license")

        library = json.loads((data / "PickerHub/workspace.json").read_text())
        kept = json.dumps(library["themes"], ensure_ascii=False)
        assert "PickerHub Wave" in kept and "Tajawal" in kept
        shots = [base64.b64decode(p.split(",")[1])[60:160] for p in (pair, other, absent)]
        texts = [t.encode() for t in (HEAD, BODY, CORRECT)]
        for path in (data / "PickerHub").rglob("*"):
            if path.is_file():
                content = path.read_bytes()
                assert not any(s in content for s in shots + texts), f"left behind in {path.relative_to(data)}"
        print("ok   Neither the pictures nor their text were written to the data folder")


if __name__ == "__main__":
    main()
