"""The phone companion (mobile/, ui/src/mobile) in a desktop window: the camera page on frames drawn here, files in
and out, going back, the way each page is worked with a thumb, a newer version found and fetched, and every page at the
width of a phone, upright and on its side. What only Android can answer (its camera, its share sheet, its system bars,
its installer) is checked on a phone: docs/mobile.md.

    npm --prefix ui run build:mobile
    cargo build -p pickerhub-mobile --features custom-protocol,qa
    python3 tests/companion.py [flow] [ar] [en] [side] [large]

`python3 tests/companion.py a11y` audits what only the phone has, and every page in its layout, with axe-core. As for
`ui_tauri.py --a11y`, the interface needs VITE_QA=1 and the app needs its prototypes unfrozen.
"""
import json
import os
import pathlib
import sys
import tempfile
import threading

ROOT = pathlib.Path(__file__).resolve().parent.parent
os.environ.setdefault("PICKERHUB_APP", str(ROOT / "target/debug/pickerhub-mobile"))

import small_window  # noqa: E402
from daily_palette import HEAD, TAIL, report  # noqa: E402

PHONE = HEAD + r"""
    await until(() => window.__phone, "the hooks");
    const { camera, pickWith } = window.__phone;
    // Frames of a wide camera: three stripes, or what a test draws.
    const frame = Object.assign(document.createElement("canvas"), { width: 1280, height: 720 });
    const x = frame.getContext("2d", { willReadFrequently: true });
    const stripes = (...colors) => colors.forEach((c, i) => { x.fillStyle = c; x.fillRect((i * 1280) / colors.length, 0, 1280 / colors.length + 1, 720); });
    stripes("#1C63C7", "#E7B93F", "#D8497B");
    await until(() => $(".blank h2"), "a phone without a camera");
    check("Without a camera it says so, and offers a photo", !!button("Colors from a photo") && $(".blank h2").textContent === "No camera available", $(".blank")?.innerText);
    // On the first page there is nowhere to go back to, but a sheet still closes, as often as one is opened.
    for (let i = 0; i < 2; i++) { $(".bottom button:last-child").click(); await until(() => $("[role=dialog] .tiles")); history.back(); await until(() => !$("[role=dialog]"), "the sheet closed by going back"); }
    history.back(); await wait(200);
    check("Going back on the first page closes a sheet, and only then leaves the app", app.page === 11 && history.state?.page === 11, history.state);

    // Android's question about the camera hides the page while it is on screen, and one that was refused twice
    // is never shown again: the app asks once, and then leaves it to the user.
    let asked = 0, refuse;
    const cover = (on) => { Object.defineProperty(document, "hidden", { configurable: true, get: () => on }); document.dispatchEvent(new Event("visibilitychange")); };
    Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: { getUserMedia: () => { asked++; return new Promise((_, no) => (refuse = () => no(new DOMException("refused", "NotAllowedError")))); } } });
    let may = { allowed: false, ask: true }; const ask = camera.permission; camera.permission = async () => may;
    button("Retry").click(); await until(() => asked === 1, "the question");
    cover(true); refuse(); await wait(60); cover(false); await wait(300);
    check("A refusal is taken as the answer", asked === 1 && $(".blank h2")?.textContent === "The camera isn't allowed", { asked, page: $(".blank")?.innerText });
    may = { allowed: true, ask: true };
    cover(true); await wait(60); cover(false); await until(() => asked === 2, "the camera, allowed in the phone's settings meanwhile");
    refuse(); await until(() => $(".blank h2"));
    delete document.hidden; camera.permission = ask;
    camera.source = frame;
    button("Allow the camera").click();
    await until(() => $(".panel .code")?.textContent === "#E7B93F", "the middle stripe, got " + $(".panel .code")?.textContent);
    await until(() => $(".panel strong").textContent.length > 2, "its name");
    check("The ring reads what it is on, and names it", $(".panel strong").textContent.length > 2 && $(".how").textContent === "As the camera sees it", $(".panel strong").textContent);

    // The view shows the middle of a wide frame. A touch moves the ring, and the color follows.
    const stage = $(".stage"), box = stage.getBoundingClientRect();
    const touch = (fx, fy) => stage.dispatchEvent(new PointerEvent("pointerdown", { clientX: box.left + box.width * fx, clientY: box.top + box.height * fy, pointerType: "touch", pointerId: 1, isPrimary: true, bubbles: true }));
    stripes("#1C63C7", "#1C63C7", "#1C63C7", "#1C63C7", "#D8497B", "#D8497B", "#D8497B", "#D8497B");
    touch(0.2, 0.3);
    await until(() => camera.hex === "#1C63C7", "the left side, got " + camera.hex);
    $(".shutter").click();
    await until(() => camera.taken.length === 1, "a color taken");
    touch(0.8, 0.3);
    await until(() => camera.hex === "#D8497B", "the right side, got " + camera.hex);
    $(".shutter").click(); $(".shutter").click();
    await until(() => camera.taken.length === 2 && app.ws.color === "#D8497B", "the second color");
    check("Each press keeps the color, once, and selects it in the app", camera.taken.join() === "#1C63C7,#D8497B" && app.ws.color === "#D8497B", camera.taken);
    button("Save as palette").click();
    await until(() => $("[role=dialog] form input"));
    const named = $("[role=dialog]").getBoundingClientRect();
    check("A sheet with a field stands clear of the keyboard, so it doesn't move when that opens", named.bottom < innerHeight / 2, [named.top, named.bottom, innerHeight]);
    const field = $("[role=dialog] form input"); field.value = "Street"; field.dispatchEvent(new Event("input", { bubbles: true })); await wait(40);
    $("[role=dialog] form").requestSubmit();
    await until(() => app.ws.palettes.some((p) => p.name === "Street" && p.colors.length === 2), "the palette");
    check("They become a palette, and the row is empty again", camera.taken.length === 0);

    // Under a warm lamp, white paper sets the colors right.
    stripes("#FFE1A8");
    await until(() => camera.hex === "#FFE1A8", "the paper, got " + camera.hex);
    button("White paper").click();
    await until(() => camera.hex === "#FFFFFF" && $(".how").textContent === "Set by white paper", "white, got " + camera.hex);
    check("White paper under a lamp becomes white", button("White paper").getAttribute("aria-pressed") === "true");
    stripes("#201C15"); await until(() => camera.hex !== "#FFFFFF");
    button("White paper").click(); await wait(60);
    button("White paper").click();
    await until(() => $$(".toast").some((t) => t.textContent.includes("white paper in good light")), "the refusal");
    check("A dark place is not taken for paper", !camera.gains);

    // A palette in a QR code, as the desktop app shows it.
    const code = await invoke("palette_code", { name: "Harbour", colors: ["#F5F8FC", "#0D2648", "#1C63C7"] });
    x.fillStyle = "#6E7B80"; x.fillRect(0, 0, 1280, 720); x.fillStyle = "#F4F4F0"; x.fillRect(400, 120, 480, 480);
    x.save(); const unit = 480 / (code.size + 8); x.translate(400 + 4 * unit, 120 + 4 * unit); x.scale(unit, unit); x.fillStyle = "#181818"; x.fill(new Path2D(code.path)); x.restore();
    await until(() => $(".found strong")?.textContent === "Harbour", "the code");
    button("Save", $(".found")).click();
    await until(() => app.ws.palettes.some((p) => p.name === "Harbour" && p.colors.length === 3), "its palette");
    await wait(1200);
    check("A palette in a code is saved in one press, and not offered again", !$(".found"));

    // The whole view as a picture.
    stripes("#1C63C7", "#E7B93F", "#D8497B");
    button("Whole scene").click();
    await until(() => app.page === 3 && $(".result"), "the picture");
    check("The whole scene is read as a picture", $$(".result .label").length >= 3);
    check("The camera is off once its page is left", camera.status === "off");

    // Going back.
    const back = async (page) => { history.back(); await until(() => app.page === page, "page " + page + ", got " + app.page); };
    $('.bottom [data-tool="6"]').click(); await until(() => app.page === 6);
    $(".bottom button:last-child").click(); await until(() => $("[role=dialog] .tiles"));
    const tools = $$("[role=dialog] .tiles button").map((b) => b.textContent.trim());
    check("The other tools are one press away, without the one a phone can't have", tools.length === 12 && tools.includes("Camera") && tools.at(-1) === "Settings" && !tools.includes("Font Finder"), tools);
    history.back(); await until(() => !$("[role=dialog]"), "the closed sheet");
    check("Going back first closes what is open", app.page === 6);
    await back(3); await back(11);
    check("and then returns through the pages", true);

    // What a page is for stands right above the bottom bar, however far the page is scrolled.
    const street = app.ws.palettes.find((p) => p.name === "Street").id;
    await app.edit([{ op: "setProject", kind: "palette", id: street, project: "Corner café" }]);
    app.paletteId = street;
    const far = {};
    for (const p of [0, 1, 3, 4, 5, 6]) {
      app.page = p; await until(() => $(".dock .go"), "the main action of page " + p);
      const main = $("main"), foot = $(".bottom").getBoundingClientRect().top;
      for (const at of [0, main.scrollHeight]) {
        main.scrollTop = at; await wait(120);
        const dock = $(".dock").getBoundingClientRect(), go = $(".dock .go").getBoundingClientRect();
        if (dock.bottom > foot + 1 || foot - dock.bottom > 24 || go.height < 43) far[p + "@" + at] = [dock.top, dock.bottom, foot, go.height].map(Math.round);
      }
    }
    check("The main action of a page stands above the bottom bar, wherever the page is scrolled", !Object.keys(far).length, far);

    // A project opens inside its page: the title names it, and going back leaves it before the page.
    app.page = 10; await until(() => $(".project")); $(".project").click();
    await until(() => $(".top h1")?.textContent === "Corner café", "the project's own title, got " + $(".top h1")?.textContent);
    // Things leave it in a step of its own, so that no card carries a cross the rest of the time.
    const removing = async () => { $$(".dock .act").at(-1).click(); await until(() => $("[role=menu]")); $$("[role=menuitem]").find((b) => b.textContent.includes("Take things out")).click(); await until(() => $(".cards.removing"), "the crosses"); };
    await removing(); history.back(); await until(() => !$(".cards.removing"), "the end of the step");
    check("Going back ends the taking out before it leaves the project", $(".top h1").textContent === "Corner café", $(".top h1").textContent);
    await removing(); $(".out").click(); await until(() => !app.ws.palettes.find((p) => p.id === street)?.collection, "the palette out of its project"); await wait(60);
    check("What is taken out of a project stays in the library", app.ws.palettes.some((p) => p.id === street) && !$(".cards.removing"));
    await app.edit([{ op: "setProject", kind: "palette", id: street, project: "Corner café" }]); app.toasts = [];
    if (!app.level) { await until(() => $(".project"), "the project again"); $(".project").click(); await until(() => app.level); }
    history.back(); await until(() => $(".project"), "the list of projects");
    check("Going back leaves a project before it leaves the page", app.page === 10 && $(".top h1").textContent === "Projects", $(".top h1").textContent);

    // Holding a color chooses it, and presses then add to the choice instead of copying.
    app.page = 5; await until(() => $$(".tile .words").length >= 2, "the color history"); app.toasts = []; await wait(40);
    $(".tile .words").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
    await until(() => app.level, "the choice"); $$(".tile .words")[1].click(); await wait(80);
    check("Holding a color starts a choice of several", $$(".tile .words[aria-pressed=true]").length === 2 && !$(".toast"), $$(".tile .words").map((b) => b.getAttribute("aria-pressed")));
    history.back(); await until(() => !app.level); await wait(60);
    check("Going back lets the choice go", app.page === 5 && !$(".tile .words[aria-pressed=true]"));

    // Menus and sheets rise from the lower edge, and a finger pulls them down again.
    const drag = async (grip, by) => {
      const box = grip.getBoundingClientRect(), send = (type, y) => grip.dispatchEvent(new PointerEvent(type, { clientX: box.left + 90, clientY: box.top + 12 + y, pointerId: 1, isPrimary: true, bubbles: true, cancelable: true }));
      grip.setPointerCapture = () => {};
      send("pointerdown", 0); for (let y = 0; y <= by; y += by / 5) { send("pointermove", y); await wait(30); } send("pointerup", by); await wait(260);
    };
    app.page = 1; await until(() => button("Palette tools"));
    button("Palette tools").click(); await until(() => $("[role=menu]"));
    const menu = $("[data-rises]").getBoundingClientRect();
    check("A menu rises from the lower edge, as wide as the screen", Math.abs(menu.bottom - innerHeight) < 2 && menu.width > innerWidth - 2, [menu.bottom, menu.width]);
    await drag($("[data-rises] .title"), 30); check("A short pull leaves it", !!$("[role=menu]"));
    await drag($("[data-rises] .title"), 160); check("A long one closes it", !$("[role=menu]"));
    $(".bottom button:last-child").click(); await until(() => $("[role=dialog] .tiles"));
    await drag($("[data-rises] .head"), 160); check("and a sheet the same", !$("[role=dialog]"));

    // A file from the phone, and one to share.
    pickWith(async () => new File([JSON.stringify({ name: "From a friend", colors: [{ name: "Sea", hex: "#1B3A5C" }, { name: "Sand", hex: "#E9D8B4" }] })], "لوحة.json", { type: "application/json" }));
    button("Palette tools").click(); await until(() => $("[role=menu]")); button("Import palette", $("[role=menu]")).click();
    await until(() => app.importing?.palette.name === "From a friend", "the file");
    check("A picked file is read", app.importing.palette.colors.length === 2);
    app.importing = null; await wait(80);
    pickWith(async () => null);
    await app.importPalette();
    check("Picking nothing changes nothing", !app.importing && !$$(".toast.error").length);
    app.paletteId = app.ws.palettes.find((p) => p.name === "Street").id; await wait(80);
    app.toasts = [];
    button("Export", $(".dock")).click(); await until(() => $("[role=menu]")); button("JSON file", $("[role=menu]")).click();
    await wait(500);
    check("Sharing a file says nothing it can't know", !$$(".toast").some((t) => /saved/i.test(t.textContent)));
    app.settingsOpen = true; await until(() => button("Share a backup"));
    button("Share a backup").click(); await wait(500);
    check("The settings are the phone's own", !$("[role=dialog]").innerText.includes("F8") && $("[role=dialog]").innerText.includes("goes online only when you press"));
""" + TAIL

# The settings against a folder that stands for the release (mobile/src/update.rs). What Android asks before it installs
# can only be seen on a phone.
UPDATE = HEAD + r"""
    const card = () => $("[role=dialog] .about"), press = (name) => button(name, card()).click();
    app.page = 6; app.settingsOpen = true; await until(() => card() && button("Check for updates", card())?.disabled === false, "the button");
    check("The settings open with the version and the button that looks for a newer one", card().innerText.includes(app.version), card().innerText);
    press("Check for updates");
"""
FOUND = UPDATE + r"""
    await until(() => button("Download and install", card()), "the offer, got " + card().innerText);
    check("A newer version is named, with its size", /Version .?9\.9\.9.? is available \(2\.0 MB\)/.test(card().innerText) && card().innerText.includes("Two notes."), card().innerText);
    press("Download and install"); await until(() => $("[role=dialog] progress"), "the download");
    const seen = new Set(); while ($("[role=dialog] progress")) { seen.add($("[role=dialog] progress").value); await wait(30); }
    check("Its download shows how far it is", seen.size > 4 && Math.max(...seen) <= 1, [...seen]);
    await until(() => button("Download and install", card()), "the offer again");
    check("Declined at the last question, the offer stays", !$(".problem"));
    app.settingsOpen = false; await until(() => !$("[role=dialog]")); app.settingsOpen = true; await until(card);
    check("and is still there when the settings open again", !!button("Download and install", card()));
""" + TAIL
LATEST = UPDATE + r"""
    await until(() => card().innerText.includes("You have the latest version"), "the answer, got " + card().innerText);
    check("With nothing newer it says so, and can be asked again", !!button("Check for updates", card()) && !button("Download and install", card()));
""" + TAIL
OFFLINE = UPDATE + r"""
    await until(() => $(".problem", card()), "the reason");
    check("Without a connection it says so by the button, which can be pressed again", /Make sure you are online/.test($(".problem").textContent) && !button("Check for updates", card()).disabled, $(".problem").textContent);
""" + TAIL

AUDIT = HEAD + r"""
    await until(() => window.__phone, "the hooks");
    const { camera } = window.__phone, found = {};
    const look = async (name) => { await wait(350); const v = await h.axe(); if (!v) throw new Error("this interface was built without axe-core"); if (v.length) found[name] = v; };
    const frame = Object.assign(document.createElement("canvas"), { width: 1280, height: 720 }), x = frame.getContext("2d");
    x.fillStyle = "#E7B93F"; x.fillRect(0, 0, 1280, 720); x.fillStyle = "#1C63C7"; x.fillRect(0, 0, 500, 720);
    await app.edit([{ op: "addPalette", name: "Harbour", colors: ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B"] }]);
    app.paletteId = app.ws.palettes.at(-1).id;
    for (const [lang, theme] of [["ar", "dark"], ["en", "light"]]) {
      await h.language(lang); await h.theme(theme); app.page = 11; await until(() => $(".blank h2"));
      for (const state of ["none", "refused"]) { camera.status = state; await look(`${lang} camera ${state}`); }
      camera.source = frame; camera.status = "off"; await camera.start($("video"));
      await until(() => $(".panel .code")?.textContent === "#E7B93F", "the live view"); $(".shutter").click(); await until(() => $(".kept")); app.toasts = [];
      await look(`${lang} camera`);
      camera.code = { name: "Harbour", colors: ["#F5F8FC", "#0D2648", "#1C63C7"] }; await until(() => $(".found")); await look(`${lang} code`); camera.putAside(); camera.taken = [];
      $(".bottom button:last-child").click(); await until(() => $("[role=dialog] .tiles")); await look(`${lang} tools`); history.back(); await until(() => !$("[role=dialog]"));
      app.settingsOpen = true; await until(() => $("[role=dialog]")); await look(`${lang} settings`); app.settingsOpen = false; await until(() => !$("[role=dialog]"));
      for (const p of [0, 1, 2, 3, 4, 5, 6, 7, 9, 10]) { app.page = p; await wait(300); await look(`${lang} page ${p}`); }
      camera.stop(); camera.source = null;
    }
    check("Nothing for a screen reader or a weak eye to stumble on, on any page", !Object.keys(found).length, found);
""" + TAIL

def flow(root: pathlib.Path) -> None:
    os.environ["XDG_CACHE_HOME"] = str(root / "cache")
    report("phone", PHONE, root / "library")
    shared = {p.name: p for p in root.rglob("files/out/*")}
    assert json.loads(shared["Street.json"].read_text())["name"] == "Street", shared
    assert any(n.startswith("PickerHub-backup") for n in shared), shared
    print("PASS phone: the palette and the backup are ready to be shared, and nothing else is")
    assert len(shared) == 2, shared
    for version, script in (("9.9.9", FOUND), ("1.0.0", LATEST), ("", OFFLINE)):
        release = root / f"release-{version}"
        release.mkdir()
        os.environ.pop("PICKERHUB_RELEASE", None)
        if version:
            os.environ["PICKERHUB_RELEASE"] = str(release)
            (release / "latest.json").write_text(json.dumps({"version": version, "notes": "Two notes.", "pub_date": "2026-12-26T00:00:00Z", "platforms": {}}))
            (release / f"PickerHub_{version}_android-arm64.apk").write_bytes(bytes(2 << 20))
        report("update", script, root / f"update-{version}")
    os.environ.pop("PICKERHUB_RELEASE", None)


def walk(language: str, size: tuple[int, int] = (360, 640), **settings) -> None:
    small_window.W, small_window.H = size
    small_window.sweep(language, **settings)


if __name__ == "__main__":
    jobs = sys.argv[1:] or ["flow", "ar", "en", "side", "large"]
    for job in jobs:
        if job == "flow":
            with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
                flow(pathlib.Path(tmp))
        elif job == "a11y":
            with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
                report("phone", AUDIT, pathlib.Path(tmp))
        elif job == "side":
            walk("ar", (860, 400))
        elif job == "large":
            walk("ar", comfortableText=True)
        else:
            walk(job)
