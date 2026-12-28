"""Palette of the day in the real Tauri WebView: today's palette, the studio around it, the gallery, the
archive and what the page sends to the other tools.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/daily_palette.py
"""
import json, os, pathlib, tempfile

from PIL import Image
from ui_tauri import run

HEAD = r"""
(async () => {
  const h = __pickerhub, app = h.app;
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const $ = (s) => document.querySelector(s), $$ = (s) => [...document.querySelectorAll(s)];
  const results = [];
  function check(name, ok, seen) { if (!ok) throw new Error(name + (seen === undefined ? "" : ": " + JSON.stringify(seen))); results.push(name); }
  async function until(test, what) { for (let i = 0; i < 400; i++) { if (test()) return; await wait(30); } throw new Error("Timed out: " + (what ?? test)); }
  const press = (key, more = {}) => window.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }));
  const button = (name, root = document) => [...root.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith(name) || b.getAttribute("aria-label") === name);
  const type = (el, v) => { el.focus(); el.value = v; el.dispatchEvent(new Event("input", { bubbles: true })); el.dispatchEvent(new Event("change", { bubbles: true })); };
  const codes = () => $$(".five .copy b").map((b) => b.textContent);
  const five = (id, set) => set.palettes.find((p) => p.id === id).colors;
  try {
    await h.language("en");
    await h.setting("reduceMotion", true);
    const set = await invoke("collection", { today: new Date().toLocaleDateString("en-CA") });
"""
TAIL = r"""
    check("No content policy refusals", h.violations().length === 0, h.violations());
    await h.report(JSON.stringify({ results }));
  } catch (e) { await h.report(JSON.stringify({ results, error: String(e) + " " + (e.stack ?? "") })); }
})();
"""

TODAY = HEAD + r"""
    app.page = 6;
    await until(() => codes().length === 5, "today's palette");
    const now = new Date(), day = (d) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    const [today] = await invoke("palette_days", { from: day(now), count: 1 });
    const own = five(today, set);
    check("Today's palette is there at once, without a lock or a wait", codes().join() === own.join(), codes());
    check("Its name and reason are shown", $(".studio h2").textContent === set.palettes.find((p) => p.id === today).name.en && $(".studio .note").textContent.length > 10);
    await until(() => app.ws.discoveries.some((d) => d.palette === today), "the archive");
    const kept = app.ws.discoveries.find((d) => d.palette === today);
    check("It joins the archive once, with its colors and the roles older versions show", app.ws.discoveries.filter((d) => d.palette === today).length === 1 && kept.colors.join() === own.join() && kept.light.primary === own[2] && Object.keys(kept.dark).length === 7, kept);

    // Light and dark swap the ground and the ink. Nothing else moves.
    const hero = () => [$(".studio").style.getPropertyValue("--g"), $(".studio").style.getPropertyValue("--i")];
    button("Light").click(); await wait(80);
    const light = hero();
    $$(".end [role=radio]")[1].click(); await wait(80);
    check("Dark swaps ground and ink and keeps the five colors", hero().join() === [...light].reverse().join() && codes().join() === own.join(), [light, hero()]);
    for (const [i, name] of ["Website", "Mobile app", "Posters", "Charts", "Brand"].entries()) {
      $$(".work [role=radio]")[i].click();
      await until(() => $(".scene")?.getAttribute("aria-label") === "Preview: " + name, name);
    }
    check("All five scenes are drawn", true);

    // Make it yours, and undo.
    const locks = () => $$(".five .tools button[aria-pressed]");
    locks()[2].click(); await until(() => locks()[2].getAttribute("aria-pressed") === "true");
    button("Shuffle the unlocked").click();
    await until(() => codes().join() !== own.join(), "a shuffle");
    check("Shuffling keeps the locked color and changes the others", codes()[2] === own[2] && codes()[3] !== own[3], codes());
    check("An edited palette says so", $(".studio h2").textContent.endsWith("(edited)"));
    const mixed = codes().join();
    const slider = $(".tune input");
    slider.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 1 }));
    type(slider, "0.3");
    type(slider, "0.6");
    slider.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, pointerId: 1 }));
    await until(() => codes().join() !== mixed, "the warmth slider");
    document.activeElement.blur();
    press("z", { ctrlKey: true });
    await until(() => codes().join() === mixed, "undoing the slider");
    press("z", { ctrlKey: true });
    await until(() => codes().join() === own.join(), "undoing the shuffle");
    check("Ctrl+Z goes back through the slider and the shuffle", true);
    press("y", { ctrlKey: true });
    await until(() => codes().join() === mixed, "redo");
    app.page = 0; await wait(80); app.page = 6;
    await until(() => codes().join() === mixed, "the work after a visit elsewhere");
    check("Work survives a visit to another tool", true);
    button("Reset").click();
    await until(() => codes().join() === own.join(), "reset");
    check("Reset always returns the original", !$(".studio h2").textContent.endsWith("(edited)") && locks().every((b) => b.getAttribute("aria-pressed") === "false"));

    // Two clicks to a saved palette.
    button("Save palette").click();
    await until(() => app.ws.palettes.some((p) => p.colors.map((c) => c.hex).join() === own.join()) && Object.keys(app.ws.palettes.at(-1).roles).length === 4, "the saved palette");
    await until(() => button("Saved: open it"), "the saved button");
    check("Saving keeps the five colors and their jobs", app.ws.palettes.at(-1).roles.background === own[0] && app.ws.palettes.at(-1).roles.primary === own[2], app.ws.palettes.at(-1).roles);
    await until(() => app.ws.dailyTaste && Object.values(app.ws.dailyTaste).some((n) => n === 2), "taste");
    await until(() => $$(".row-of").length === 2, "the row for you");
    check("A saved palette teaches the row for you", $$(".row-of")[1].querySelectorAll(".poster").length === 6);
    button("Saved: open it").click();
    await until(() => app.page === 1 && app.palette.colors[2].hex === own[2], "the library");
    check("The saved palette opens in the library", true);
    app.page = 6; await until(() => button("Make a gradient"));
    button("Make a gradient").click();
    await until(() => app.page === 4 && app.gradientDraft.stops.length === 3, "the gradient");
    check("A gradient gets the three accents", app.gradientDraft.stops.map((s) => s.hex).join() === own.slice(2).join());
    app.page = 6; await until(() => button("Create a theme"));
    button("Create a theme").click();
    await until(() => app.page === 7 && app.ws.themes?.length, "the theme");
    check("A theme keeps the lead color", app.ws.themes[0].primitives.some((p) => p.hex.toUpperCase() === own[2]) || JSON.stringify(app.ws.themes[0]).toUpperCase().includes(own[2]));
    app.page = 6; await until(() => button("Export"));
    button("Export", $(".actions")).click();
    await until(() => $("[role=menu]"));
    button("Poster to share (PNG)", $("[role=menu]")).click();
    await until(() => $$(".toast").some((x) => x.textContent.includes("File saved")), "the poster");
    check("The poster is saved as a picture", true);
""" + TAIL

GALLERY = HEAD + r"""
    app.page = 6;
    await until(() => codes().length === 5);
    $$(".top [role=radio]")[1].click();
    await until(() => $$(".wall .poster").length === 24, "the gallery");
    const count = () => Number($(".count span").textContent.match(/\d+/)?.[0] ?? 1);
    check("Every palette is open", count() === set.palettes.length, count());
    button("Calm").click();
    await until(() => count() < set.palettes.length);
    const calm = count();
    check("A mood narrows the wall", calm === set.palettes.filter((p) => p.moods.includes("calm")).length, calm);
    button("Blue", $(".dots")).click();
    await until(() => count() < calm);
    check("Filters add up", count() === set.palettes.filter((p) => p.moods.includes("calm") && p.family === "Blue").length, count());
    button("Clear filters").click();
    await until(() => count() === set.palettes.length);
    type($(".search input"), "damascus");
    await until(() => count() === 1 || $(".count span").textContent === "One palette", "the search");
    check("Search finds a palette by name", $(".poster .name").textContent === "Damascus courtyard");
    type($(".search input"), "فناء دمشقي"); await wait(80);
    check("and by its Arabic name", $(".poster .name")?.textContent === "Damascus courtyard");
    type($(".search input"), "zzzz");
    await until(() => $(".none"), "the empty answer");
    button("Clear filters").click();
    await until(() => count() === set.palettes.length);
    type($(".near input"), "#1C63C7");
    await until(() => count() < 60, "close colors");
    check("A color puts the palettes that have it first", $(".poster .name").textContent === "Sidi Bou Said", $(".poster .name").textContent);
    $(".poster .save").click();
    await until(() => app.ws.palettes.some((p) => p.name === "Sidi Bou Said"), "saving from the wall");
    $(".poster .open").click();
    await until(() => $(".studio h2")?.textContent === "Sidi Bou Said", "the palette");
    check("A palette opens from the wall", codes().join() === five("sidi-bou-said", set).join());
    button("Gallery").click();
    await until(() => $(".wall") && count() < 60);
    check("Back in the gallery the filters are still set", $(".near input").value === "#1C63C7");
    button("My archive").click();
    await until(() => $(".archive li"), "the archive");
    const rows = $$(".archive li").map((li) => li.textContent);
    check("The archive keeps what earlier versions discovered", app.ws.discoveries.some((d) => !d.colors) === rows.some((x) => x.includes("Old forest")) , rows);
    press("Escape");

    // Any palette, from any tool, on real work.
    await app.edit([{ op: "addPalette", name: "Two reds", colors: ["#B3263C", "#E0605A"] }]);
    app.paletteId = app.ws.palettes.at(-1).id;
    app.page = 1;
    await until(() => button("Send to another tool"), "the library");
    button("Send to another tool").click();
    await until(() => $("[role=menu]"));
    button("See them on real work", $("[role=menu]")).click();
    await until(() => app.page === 6 && $(".studio h2")?.textContent === "Two reds" && codes().length === 5, "the studio");
    check("Any palette can be shown on real work, and says what was added", $(".studio .note").textContent.startsWith("We added: Background, Text") && codes().includes("#B3263C") && codes().includes("#E0605A"), [$(".studio .note").textContent, codes()]);
""" + TAIL

ENVELOPE = HEAD + r"""
    await h.setting("dailyEnvelope", true);
    app.page = 6;
    await until(() => button("Open today's palette"), "the envelope");
    check("The envelope waits when it is wanted", !$(".studio") && !app.ws.discoveries.some((d) => d.palette));
    button("Open today's palette").click();
    await until(() => $(".studio") && codes().length === 5, "the palette after the envelope");
    await until(() => app.ws.discoveries.some((d) => d.palette));
    check("Opening it shows the palette and archives it", true);
    app.page = 0; await wait(60); app.page = 6;
    await until(() => $(".studio"));
    check("It is opened once a day", !button("Open today's palette"));
""" + TAIL


def report(name: str, script: str, data: pathlib.Path) -> None:
    out = run(script, wait=0, timeout=90, data=data)
    result = json.loads(next(line for line in out.splitlines() if line.startswith('{"results"')))
    for line in result["results"]:
        print(f"PASS {name}: {line}")
    if "error" in result:
        raise AssertionError(result["error"])


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        root = pathlib.Path(tmp)
        saves = root / "saves"
        saves.mkdir()
        os.environ["PICKERHUB_SAVES"] = str(saves)
        report("today", TODAY, root / "today")
        posters = list(saves.glob("*.png"))
        assert len(posters) == 1, posters
        poster = Image.open(posters[0]).convert("RGB")
        assert poster.size == (1600, 2000), poster.size
        assert len(poster.getcolors(1 << 24)) > 100, "the poster is empty"
        print("PASS today: the poster has its size and its picture")

        # What 2.0.1-beta.2 leaves behind: a taste and an archived palette with no colors list.
        old = root / "gallery/PickerHub"
        old.mkdir(parents=True)
        fixture = json.loads((pathlib.Path(__file__).resolve().parent.parent / "crates/store/tests/fixtures/v12-escaped.json").read_text())
        roles = {"background": "#101312", "surface": "#181D1B", "primary": "#3FA377", "accent": "#D9A441", "text": "#F2F5F3", "muted": "#A5B0AB", "border": "#2C3431"}
        fixture["discoveries"] = [{"id": "old-1", "name": "غابة بعد المطر", "english": "Old forest", "createdAt": "2026-12-01T08:00:00Z", "light": roles, "dark": roles}]
        (old / "workspace.json").write_text(json.dumps(fixture, ensure_ascii=False))
        state = old / "daily_palette_state.json"
        state.write_text(json.dumps({"schema_version": 1, "preferences": {"moods": {"retro": 5}}}))
        report("gallery", GALLERY, root / "gallery")
        after = json.loads((old / "workspace.json").read_text())
        assert after["discoveries"][-1] == fixture["discoveries"][0], "the old archive changed"
        assert after["dailyTaste"]["retro"] == 5, after["dailyTaste"]
        assert json.loads(state.read_text())["preferences"]["moods"] == {"retro": 5}
        print("PASS gallery: the old archive and the old taste carry over")
        report("envelope", ENVELOPE, root / "envelope")
