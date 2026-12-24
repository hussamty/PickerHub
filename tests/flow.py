"""Everyday work between the tools, in the real Tauri WebView: tasks from Ctrl+K, comparing pictures, deletes
that can be taken back, and buttons that say what they do (docs/audit-2026-12-24.md, Q4 to Q11, I5, D4).

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/flow.py
"""
import json, os, pathlib, tempfile

from daily_palette import HEAD, TAIL, report

SCRIPT = HEAD + r"""
    await app.edit([{ op: "addPalette", name: "Harbour", colors: ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B"] }]);
    app.paletteId = app.ws.palettes.at(-1).id;
    app.page = 0;
    const palette = (name) => app.ws.palettes.find((p) => p.name === name);

    // Tasks from anywhere.
    const command = async (text, label) => {
      press("k", { ctrlKey: true });
      await until(() => $(".sheet input[role=combobox]"), "Ctrl+K");
      const input = $(".sheet input[role=combobox]");
      input.value = text;
      input.dispatchEvent(new Event("input", { bubbles: true }));
      await until(() => $("#command-0 .label")?.textContent.trim() === label, `"${label}" for "${text}"`);
      $("#command-0").click();
      await until(() => !$(".sheet input[role=combobox]"));
    };
    await command("theme from har", "Theme from Harbour");
    await until(() => app.page === 7 && app.ws.themes?.length === 1, "the theme");
    check("Ctrl+K makes a theme from the palette", app.ws.themes[0].name.includes("Harbour"));
    await command("contrast of", "Check contrast of Harbour");
    await until(() => $("[role=dialog] table, [role=dialog] .grid, [role=dialog] [role=grid]") ?? app.matrix, "the matrix");
    check("and checks its contrast", app.matrix.colors.length === 5);
    app.matrix = null; await wait(80);
    await command("real work", "Harbour on real work");
    await until(() => app.page === 6 && $(".studio h2")?.textContent === "Harbour", "real work");
    check("and shows it on real work", codes().includes("#1C63C7"));
    await command("palette gallery", "Palette gallery");
    await until(() => $(".wall"), "the gallery");
    await command("import", "Import palette");
    await until(() => $("[role=dialog] .swatches"), "the import preview from another page");
    check("A file can be imported from any page", $("[role=dialog]").textContent.includes("Colors found: 2"));
    button("Add 2 to Harbour", $("[role=dialog]")).click();
    await until(() => palette("Harbour").colors.length === 7, "the added colors");
    press("k", { ctrlKey: true });
    await until(() => $(".sheet input[role=combobox]"));
    const input = $(".sheet input[role=combobox]");
    input.value = "تباين"; input.dispatchEvent(new Event("input", { bubbles: true })); await wait(60);
    press("Escape", {}); $("[role=dialog]")?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await until(() => !$(".sheet input[role=combobox]"));

    // The card view names its two main actions, and the rest are in the menu.
    app.page = 1;
    await h.setting("libraryView", "deck");
    await until(() => button("Copy color"), "the card's actions");
    const row = button("Copy color").parentElement;
    const buttons = [...row.querySelectorAll("button")];
    check("The card's main actions have names", buttons.filter((b) => b.textContent.trim()).length >= 2 && !buttons.some((b) => b.getAttribute("aria-label") === "Delete color"), buttons.map((b) => b.textContent.trim() || b.getAttribute("aria-label")));
    button("Color actions", row).click();
    await until(() => $("[role=menu]"));
    const before = palette("Harbour").colors.length;
    button("Delete color", $("[role=menu]")).click();
    await until(() => palette("Harbour").colors.length === before - 1, "the delete");
    const gone = () => $$(".toast").find((x) => x.textContent.includes("Deleted"))?.querySelector(".act");
    await until(gone, "Undo in the message");
    gone().click();
    await until(() => palette("Harbour").colors.length === before, "the color again");
    check("A deleted color comes back from the message", true);

    // Comparing pictures: shared colors, saving, and files that don't fit.
    app.page = 3;
    const drawn = async (name, ...colors) => {
      const c = document.createElement("canvas"); c.width = 60 * colors.length; c.height = 60;
      const x = c.getContext("2d"); colors.forEach((hex, i) => { x.fillStyle = hex; x.fillRect(i * 60, 0, 60, 60); });
      return new File([await new Promise((r) => c.toBlob(r, "image/png"))], name, { type: "image/png" });
    };
    const files = [await drawn("sea.png", "#2856B4", "#F2C14E", "#11331F"), await drawn("wall.png", "#2D5CBA", "#C8553D"), new File(["not a picture"], "notes.txt", { type: "text/plain" }), new File(["broken"], "broken.png", { type: "image/png" })];
    for (let i = 0; i < 7; i++) files.push(await drawn(`extra-${i}.png`, "#808080", "#F0F0F0"));
    const moved = new DataTransfer(); files.forEach((f) => moved.items.add(f));
    await until(() => $(".compare-input"));
    $(".compare-input").files = moved.files;
    $(".compare-input").dispatchEvent(new Event("change", { bubbles: true }));
    await until(() => $(".left-out") && !$(".comparisons [aria-busy]") && $$(".left-out li").length === 4, "the comparison");
    const left = $$(".left-out li").map((li) => li.textContent);
    check("Every picture left out is named, with the reason", left.some((x) => x.includes("notes.txt") && x.includes("not a picture")) && left.some((x) => x.includes("broken.png") && x.includes("could not be read")) && left.filter((x) => x.includes("at most eight")).length === 2, left);
    const shared = $$(".together .chip").map((c) => c.title);
    check("Colors that pictures share are found", shared.some((x) => /^#(2856B4|2D5CBA)/.test(x)), shared);
    const save = $$(".compare-row").find((r) => r.textContent.includes("sea.png"));
    button("Save as palette", save).click();
    await until(() => $("[role=dialog] input"));
    check("The palette is named after its picture", $("[role=dialog] input").value === "sea");
    $("[role=dialog] input").form ? $("[role=dialog] input").form.requestSubmit() : [...$("[role=dialog]").querySelectorAll("button")].at(-1).click();
    await until(() => palette("sea")?.colors.length === 3, "the picture's palette");
    check("A compared picture becomes a palette", true);

    // The button says what will happen.
    app.confirm("Ask", undefined, true, "تجاهل التعديل");
    const asked = () => $("[role=dialog], [role=alertdialog]");
    await until(() => asked() && button("Discard edit", asked()), "a named button");
    check("A question's button names its action", !button("Delete", asked()));
    button("Cancel", asked()).click();

    // One search over the palettes, the moodboards and the gallery, by color and by word.
    await app.edit([{ op: "saveBoard", board: { id: "b1", name: "Blue room", items: [{ id: "c1", kind: "color", size: "small", colors: ["#1E66C9"] }] } }]);
    await command("search every", "Search every color");
    await until(() => $(".sheet .near input"), "the search");
    const heads = () => $$(".sheet h3").map((x) => x.textContent), rows = () => $$(".sheet li .label").map((x) => x.textContent);
    type($(".sheet .near input"), "#1C63C7");
    await until(() => heads().length === 3, "all three places, got " + heads());
    check("A color is found in palettes, moodboards and the gallery", heads().join() === "My palettes,Moodboards,Gallery" && rows().includes("Blue room") && rows().includes("Sidi Bou Said"), rows());
    const words = $(".sheet input.field");
    words.value = "vivid"; words.dispatchEvent(new Event("input", { bubbles: true }));
    await until(() => heads().join() === "Gallery", "the mood");
    check("A mood and a color narrow it together", rows().includes("Sidi Bou Said") && !rows().includes("Blue room"), rows());
    [...$$(".sheet li button")].find((b) => b.textContent.includes("Sidi Bou Said")).click();
    await until(() => app.page === 6 && $(".studio h2")?.textContent === "Sidi Bou Said" && !$(".sheet"), "the palette");
    check("A result opens where it lives", true);
""" + TAIL

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        root = pathlib.Path(tmp)
        (root / "two.css").write_text(":root { --mint: #7DBBA8; --rust: #C66F56; }")
        (root / "choice").write_text(str(root / "two.css"))
        os.environ["PICKERHUB_CHOOSE"] = str(root / "choice")
        report("flow", SCRIPT, root / "library")
        saved = json.loads((root / "library/PickerHub/workspace.json").read_text())
        assert any(p["name"] == "sea" for p in saved["palettes"])
