"""One system in the real Tauri WebView (docs/audit-2026-12-24.md, I4, I6, D5): a palette's roles are a theme,
the side bar groups the tools by what they are for, and a project holds everything one job needs, goes out as
one file and comes back whole. Backups carry the moodboards' pictures.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/one_system.py
"""
import base64, io, json, os, pathlib, re, tempfile, zipfile

from PIL import Image

from daily_palette import HEAD, TAIL, report

SEVEN = {"background": "#101418", "surface": "#1B2127", "primary": "#5B93E6", "accent": "#E7B93F", "text": "#F2F5F8", "muted": "#A9B4BF", "border": "#3A444E"}

ROLES = HEAD + r"""
    // A library from 2.0.1-beta.2: one palette with its seven roles, for a dark page.
    const SEVEN = %s;
    const brand = () => app.ws.palettes.find((p) => p.name === "Brand");
    const menu = async (name) => { button("Palette tools").click(); await until(() => $("[role=menu]")); button(name, $("[role=menu]")).click(); };
    const same = (a, b) => JSON.stringify(Object.entries(a).sort()) === JSON.stringify(Object.entries(b).sort());
    app.paletteId = brand().id;
    app.page = 1;
    await until(() => button("Palette tools"));
    check("Nothing changes before the roles are opened", !app.ws.themes?.length && !brand().theme && same(brand().roles, SEVEN));
    await menu("Color roles");
    await until(() => app.page === 7 && $("#forge-theme-title")?.textContent === "Brand", "the roles in Theme Forge");
    const theme = () => app.ws.themes[0];
    check("They open as a theme, dark as they were made", h.forge.mode === "dark" && app.ws.themes.length === 1 && brand().theme === theme().id);
    check("The seven keep their exact colors", Object.entries(SEVEN).every(([r, hex]) => theme().modes.dark[r].hex === hex) && same(brand().roles, SEVEN), brand().roles);
    check("The other six are made, in both modes", ["light", "dark"].every((m) => Object.keys(theme().modes[m]).length === 13));
    check("It speaks of a palette, not of a picture", $("#forge-palette-title").textContent === "Your palette's colors" && !/image|picture/i.test($(".inspector").innerText), $(".inspector").innerText.match(/.*(image|picture).*/i)?.[0]);
    await until(() => $$(".toast").some((x) => x.textContent.includes("The roles of Brand are now in Theme Forge")), "the message");

    // An edit on either side reaches the other, and one undo takes back both.
    $('.roles [data-role="primary"]').click();
    await until(() => $("#role-primary input"));
    type($("#role-primary input"), "#77AAFF");
    await until(() => brand().roles.primary === "#77AAFF", "the palette's role");
    check("A role changed in Theme Forge changes the palette", theme().modes.dark.primary.hex === "#77AAFF");
    await app.travel(false);
    await until(() => brand().roles.primary === SEVEN.primary, "undo");
    check("One undo takes both back", theme().modes.dark.primary.hex === SEVEN.primary);
    app.contrastFg = "#FFFFFF"; app.contrastBg = "#0B0E11"; app.page = 2;
    await until(() => button("Save both roles in Brand"), "the button");
    button("Save both roles in Brand").click();
    await until(() => theme().modes.dark.text.hex === "#FFFFFF", "the theme's text");
    check("A pair saved from the contrast page is in the theme", theme().modes.dark.background.hex === "#0B0E11" && brand().roles.text === "#FFFFFF" && theme().modes.dark.border.hex === SEVEN.border);

    // Opened again it is the same theme, and the way back is one click.
    app.page = 1;
    await until(() => button("Palette tools"));
    await menu("Color roles");
    await until(() => app.page === 7);
    check("Opened again it is the same theme", app.ws.themes.length === 1);
    app.paletteId = app.ws.palettes.find((p) => p.name !== "Brand").id;
    const back = $(".identity .pill");
    check("The theme names its palette", back.textContent.trim() === "Brand" && back.title === "These are the roles of Brand");
    back.click();
    await until(() => app.page === 1 && app.palette.name === "Brand", "the palette");

    // A palette with no roles gets them from its colors; one with no colors says what it needs.
    await app.edit([{ op: "addPalette", name: "Sketch", colors: ["#FFF7E8", "#23303A", "#D8497B"] }, { op: "addPalette", name: "Blank", colors: [] }]);
    const named = (n) => app.ws.palettes.find((p) => p.name === n);
    app.paletteId = named("Blank").id; await wait(60);
    await menu("Color roles");
    await until(() => $$(".toast").some((x) => x.textContent.includes("Add a color to the palette first")), "what it needs");
    check("An empty palette is told to add a color", app.page === 1 && app.ws.themes.length === 1);
    app.paletteId = named("Sketch").id; await wait(60);
    await menu("Color roles");
    await until(() => app.page === 7 && $("#forge-theme-title")?.textContent === "Sketch");
    check("A palette without roles gets all of them", Object.keys(named("Sketch").roles).length === 7 && h.forge.mode === "light");
    await app.edit([{ op: "deleteTheme", id: named("Sketch").theme }]);
    check("Deleting its theme leaves the palette its colors", !named("Sketch").theme && Object.keys(named("Sketch").roles).length === 7);

    // The side bar: three groups, every tool once, and the numbers people know.
    await h.setting("pinnedNavigation", true); await wait(120);
    const groups = $$(".spine [role=group]").map((g) => [g.getAttribute("aria-label"), [...g.querySelectorAll("[data-tool]")].map((b) => Number(b.dataset.tool))]);
    check("The side bar groups the tools", groups.map((g) => g[0]).join() === "Collect,Build,Check", groups);
    const listed = groups.flatMap((g) => g[1]);
    check("Every tool is in it once", listed.length === h.tools && new Set(listed).size === h.tools, listed);
    press("3", { ctrlKey: true });
    await until(() => app.page === 2, "Ctrl+3");
    const top = (s) => $(s).getBoundingClientRect().top;
    await wait(400);
    check("Shortcuts keep their numbers, and the marker is on the tool", Math.abs(top(".spine .marker.active") - top('.spine [data-tool="2"]')) < 2, [top(".spine .marker.active"), top('.spine [data-tool="2"]')]);
""" % json.dumps(SEVEN) + TAIL

def picture(color: str) -> str:
    out = io.BytesIO()
    Image.new("RGB", (640, 400), color).save(out, "PNG")
    return "data:image/png;base64," + base64.b64encode(out.getvalue()).decode()


PROJECT = HEAD + r"""
    await app.edit([
      { op: "addPalette", name: "Brand", colors: ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B"] },
      { op: "addPalette", name: "Packaging", colors: ["#FFF7E8", "#3A2A20", "#A8562E"] },
      { op: "saveGradient", gradient: { id: "g1", name: "Dusk", type: "linear", angle: 90, stops: [{ hex: "#0D2648", pos: 0 }, { hex: "#E7B93F", pos: 100 }] } },
    ]);
    const named = (n) => app.ws.palettes.find((p) => p.name === n);
    const answer = async (text) => { await until(() => $("[role=dialog] form input")); const i = $("[role=dialog] form input"); i.value = text; i.dispatchEvent(new Event("input", { bubbles: true })); await wait(40); $("[role=dialog] form").requestSubmit(); await wait(80); };
    const inMenu = async (name) => { await until(() => $("[role=menu]")); button(name, $("[role=menu]")).click(); };
    const cards = () => $$(".cards strong").map((x) => x.textContent);
    const offered = (name) => $("[role=dialog]") && button(name, $("[role=dialog]"));
    app.page = 10;
    await until(() => button("New project"));
    check("A palette's project from before is a project here", $$(".project strong").map((x) => x.textContent).join() === "عملاء", $$(".project strong").map((x) => x.textContent));

    button("New project").click();
    await answer("Harbour café");
    await until(() => $("#project-name")?.textContent === "Harbour café", "the new project");
    check("A new project opens with its moodboard, and offers the rest", app.ws.boards[0].collection === "Harbour café" && cards().join() === "Harbour café,Add a palette,Add a theme,Add a gradient", cards());

    // Several things from the library at once.
    button("Add a palette").click();
    await until(() => $$("[role=dialog] li input").length >= 3, "the library's palettes");
    const row = (name) => $$("[role=dialog] li label").find((l) => l.querySelector(".name").textContent === name).querySelector("input");
    row("Brand").click(); row("Packaging").click();
    await until(() => offered("Add (2)"));
    offered("Add (2)").click();
    await until(() => !$("[role=dialog]") && named("Packaging").collection === "Harbour café", "both palettes");
    check("Two palettes are added in one step", app.ws.palettes.filter((p) => p.collection === "Harbour café").length === 2);
    await app.travel(false);
    await until(() => !named("Brand").collection && !named("Packaging").collection);
    check("and taken back in one", true);
    await app.travel(true);
    await until(() => named("Brand").collection === "Harbour café");

    // A theme made here belongs here.
    button("Add a theme").click();
    await until(() => offered("Theme from Brand"), "the offer");
    offered("Theme from Brand").click();
    await until(() => app.page === 7 && app.ws.themes?.length === 1, "the theme");
    check("The theme of a palette is in the palette's project", app.ws.themes[0].collection === "Harbour café");
    app.page = 4;
    await until(() => $$("li .item").length);
    $$("li .item").find((b) => b.textContent.includes("Dusk")).click();
    await until(() => button("Project…"), "the gradient's project");
    button("Project…").click();
    await inMenu("Harbour café");
    await until(() => app.ws.gradients.find((g) => g.id === "g1").collection === "Harbour café");
    await wait(60);
    check("A gradient joins from its editor, which stays saved", !$(".unsaved") && !!button("Harbour café"));

    // Its moodboard, with a picture.
    app.page = 10;
    await until(() => $("#project-name"));
    $$(".cards .thing").find((b) => b.textContent.includes("Moodboard")).click();
    await until(() => app.page === 9 && $(".empty .starts"), "the moodboard");
    h.drop(%s, "Sea.png");
    await until(() => app.ws.boards[0].items.length === 1 && $(".tile img"), "the picture");

    // Names, once each.
    app.page = 10;
    await until(() => button("Project actions"));
    check("A project shows everything in it", cards().join() === "Brand,Packaging,Brand,Dusk,Harbour café", cards());
    const act = async (name) => { button("Project actions").click(); await inMenu(name); };
    await act("Rename"); await answer("عملاء");
    await until(() => $$(".toast").some((x) => x.textContent.includes("already a project")), "the refusal");
    check("A name another project has is refused", $("#project-name").textContent === "Harbour café");
    await act("Rename"); await answer("Harbour");
    await until(() => $("#project-name").textContent === "Harbour", "the new name");
    check("A renamed project keeps everything", ["palettes", "themes", "gradients", "boards"].every((k) => app.ws[k].some((x) => x.collection === "Harbour")) && !JSON.stringify(app.ws).includes("Harbour café\",\"items") && cards().length === 5);
    await act("Ungroup and keep contents");
    await until(() => !$("#project-name"), "the list");
    check("Taken apart, everything stays in the library", !!named("Brand") && !named("Brand").collection && app.ws.themes.length === 1);
    $$(".toast .act").at(-1).click();
    await until(() => $("#project-name")?.textContent === "Harbour", "the project again");
    button("Export project").click();
    await until(() => $$(".toast").some((x) => x.textContent.includes("Saved Harbour.zip")), "the file");
    check("It goes out as one file", true);
    await invoke("backup_export");

    // A palette for a phone: a QR code of its name and colors.
    app.paletteId = named("Brand").id; app.page = 1;
    await until(() => button("Send to another tool"));
    button("Send to another tool").click();
    await inMenu("QR code for a phone");
    await until(() => $("[role=dialog] svg[role=img] path"), "the code");
    check("A palette is shown as a QR code", $("[role=dialog] svg[role=img]").getAttribute("aria-label") === "QR code of Brand");
    offered("Save as picture").click();
    await until(() => $$(".toast").some((x) => x.textContent.includes("File saved") || x.textContent.includes("Saved")), "the picture");
    await wait(300);
""" % json.dumps(picture("#1F7A8C")) + TAIL

OPENED = HEAD + r"""
    app.page = 10;
    await until(() => button("Open project…"));
    for (const name of ["Harbour", "Harbour 2"]) {
      app.projectsOpen = ""; app.page = 0; await wait(60); app.page = 10; await wait(120);
      button("All projects")?.click(); await wait(80);
      button("Open project…").click();
      await until(() => $("#project-name")?.textContent === name, name);
    }
    const mine = (kind) => app.ws[kind].filter((x) => x.collection === "Harbour");
    check("It opens elsewhere with everything in it", ["palettes", "themes", "gradients", "boards"].map((k) => mine(k).length).join() === "2,1,1,1", ["palettes", "themes", "gradients", "boards"].map((k) => mine(k).length));
    check("Opened twice, it is there twice", app.ws.palettes.filter((p) => p.collection === "Harbour 2").length === 2 && new Set(app.ws.palettes.map((p) => p.id)).size === app.ws.palettes.length);
    check("The palette still has its roles", mine("palettes")[0].theme === mine("themes")[0].id);
    await until(() => $(".glimpse img"), "the picture");
    check("The moodboard has its picture", $(".glimpse img").naturalWidth === 640 || (await $(".glimpse img").decode(), $(".glimpse img").naturalWidth === 640));
    await app.travel(false);
    await until(() => !app.ws.palettes.some((p) => p.collection === "Harbour 2"));
    check("Opening a project can be taken back", mine("palettes").length === 2);
""" + TAIL

CODE = HEAD + r"""
    await app.importPalette();
    await until(() => $("[role=dialog] .swatches"), "the palette in the picture");
    const said = $("[role=dialog]").innerText;
    check("A picture of a code brings the palette back", app.importing.palette.name === "Brand" && app.importing.palette.colors.map((c) => c.hex).join() === "#F5F8FC,#0D2648,#1C63C7,#E7B93F,#D8497B", said);
""" + TAIL

NO_CODE = HEAD + r"""
    await app.importPalette();
    await until(() => $$(".toast").some((x) => x.textContent.includes("no QR code")), "what is wrong");
    check("A picture without one says so, and where its colors can be read", $$(".toast").at(-1).textContent.includes("Image analysis"));
""" + TAIL

RESTORED = HEAD + r"""
    const s = await invoke("backup_restore");
    app.set(s);
    app.page = 9;
    await until(() => $(".tile img"), "the picture");
    check("A restored backup brings its pictures", app.ws.palettes.some((p) => p.name === "Packaging"));
    const before = JSON.stringify(app.ws);
    localStorage.setItem("restored", before.length);
""" + TAIL


def projects(root: pathlib.Path) -> None:
    saves = root / "saves"
    saves.mkdir()
    os.environ["PICKERHUB_SAVES"] = str(saves)
    report("project", PROJECT, root / "first")
    with zipfile.ZipFile(saves / "Harbour.zip") as z:
        names = z.namelist()
        assert z.testzip() is None
        for want in ["index.html", "project.json", "palettes/Brand.css", "palettes/Packaging.ase", "themes/Brand.tokens.json", "gradients/Dusk.svg", "moodboards/Harbour café/01 Sea.jpg"]:
            assert want in names, (want, names)
        page = z.read("index.html").decode()
        assert "<script" not in page and not re.search(r"https?://(?!www\.w3\.org)", page), "the page stands alone"
        assert "--color-1-" in z.read("palettes/Brand.css").decode() and not re.search(r"[\u0600-\u06FF]", z.read("palettes/Brand.css").decode()), "names in the interface's language"
        assert json.loads(z.read("project.json"))["name"] == "Harbour"
    print("PASS project: the file has the page, every format and the pictures")
    choice = root / "choice"
    os.environ["PICKERHUB_CHOOSE"] = str(choice)
    choice.write_text(str(saves / "Harbour.zip"))
    report("opened", OPENED, root / "second")
    with zipfile.ZipFile(saves / "PickerHub-backup.zip") as z:
        assert len([n for n in z.namelist() if n.startswith("pictures/")]) == 1, z.namelist()
    choice.write_text(str(saves / "Brand QR.png"))
    report("code", CODE, root / "fourth")
    Image.new("RGB", (300, 200), "#1F7A8C").save(saves / "sea.png")
    choice.write_text(str(saves / "sea.png"))
    report("code", NO_CODE, root / "fifth")
    choice.write_text(str(saves / "PickerHub-backup.zip"))
    report("restored", RESTORED, root / "third")
    del os.environ["PICKERHUB_CHOOSE"], os.environ["PICKERHUB_SAVES"]


if __name__ == "__main__":
    fixtures = pathlib.Path(__file__).resolve().parent.parent / "crates/store/tests/fixtures"
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        folder = root / "library/PickerHub"
        folder.mkdir(parents=True)
        old = json.loads((fixtures / "v12-escaped.json").read_text())
        old["palettes"][0] |= {"name": "Brand", "roles": SEVEN}
        old["palettes"][0]["colors"] = [{"id": f"c{i}", "name": n, "hex": h} for i, (n, h) in enumerate([("Sea", "#5B93E6"), ("Sun", "#E7B93F"), ("Night", "#101418")])]
        if len(old["palettes"]) < 2:
            old["palettes"].append({"id": "other", "name": "Other", "colors": [], "collection": "", "roles": {}})
        before = json.dumps(old, ensure_ascii=False)
        (folder / "workspace.json").write_text(before)
        report("roles", ROLES, root / "library")
        copy = json.loads((folder / "workspace.v2.0-backup.json").read_text())
        assert copy == json.loads(before), "the copy is the library as it was"
        saved = json.loads((folder / "workspace.json").read_text())
        assert saved["version"] == 2
        assert set(saved["palettes"][0]["roles"]) == set(SEVEN), "older versions still find their seven"
        print("PASS roles: the library is copied aside first, and stays one that 2.0 reads")
        projects(root)
