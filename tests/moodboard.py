"""Moodboards in the real Tauri WebView (docs/audit-2026-12-24.md, N2): pictures in, arranged, undone, sent
on, exported and deleted.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/moodboard.py
"""
import base64, io, json, os, pathlib, tempfile

from PIL import Image

from daily_palette import HEAD, TAIL, report


def picture(w: int, h: int, *colors: str, kind: str = "JPEG", exif: bool = False) -> bytes:
    image = Image.new("RGB", (w, h))
    for i, color in enumerate(colors):
        image.paste(color, (i * w // len(colors), 0, (i + 1) * w // len(colors), h))
    out = io.BytesIO()
    more = {}
    if exif:
        data = Image.Exif()
        data[0x010F] = "Test camera"
        data[0x8825] = {1: "N", 2: (30.0, 2.0, 40.0)}
        more["exif"] = data
    image.save(out, kind, quality=95, **more)
    return out.getvalue()


b64 = lambda b: base64.b64encode(b).decode()
FILES = [
    ["sea.jpg", "image/jpeg", b64(picture(2400, 1200, "#1B3A5C", "#E8A33D", exif=True))],
    ["tower.jpg", "image/jpeg", b64(picture(500, 1000, "#C8452E", "#F2EDE4"))],
    ["wall.png", "image/png", b64(picture(600, 600, "#2F8F5B", "#F2EDE4", kind="PNG"))],
    ["notes.txt", "text/plain", b64(b"hello")],
]

FIRST = HEAD + r"""
    const FILES = %s;
    const data = () => { const d = new DataTransfer(); for (const [name, type, b] of FILES) d.items.add(new File([Uint8Array.from(atob(b), (c) => c.charCodeAt(0))], name, { type })); return d; };
    const board = () => app.ws.boards?.[0];
    const kinds = () => board()?.items.map((i) => i.kind + ":" + i.size).join(" ");
    const tiles = () => $$(".tile");
    app.page = 9;
    await until(() => $(".empty .starts"), "the empty board");
    for (const type of ["dragenter", "dragover", "drop"]) window.dispatchEvent(new DragEvent(type, { dataTransfer: data(), bubbles: true, cancelable: true }));
    await until(() => board()?.items.length === 3 && $$(".tile img").length === 3, "three pictures");
    check("Pictures dropped here go on the board, in a shape near their own", kinds() === "picture:wide picture:tall picture:small", kinds());
    await until(() => $$(".toast").some((x) => x.textContent.includes("Not added: notes.txt")), "the file left out");
    check("A file that is no picture is named", true);
    const sums = $$(".sum .colors button").map((b) => b.title.replace("Copy ", ""));
    const near = (hex, want) => [1, 3, 5].every((i) => Math.abs(parseInt(hex.slice(i, i + 2), 16) - parseInt(want.slice(i, i + 2), 16)) <= 6);
    check("The board comes down to its colors", ["#1B3A5C", "#E8A33D", "#C8452E", "#2F8F5B"].every((w) => sums.some((s) => near(s, w))), sums);

    // Colors, a palette and a note beside the pictures.
    const add = async (name) => { button("Add").click(); await until(() => $("[role=menu]")); [...$$("[role=menu] button")].find((b) => b.textContent.trim().startsWith(name)).click(); };
    await app.edit([{ op: "setColor", hex: "#D8497B" }]);
    await add("Selected color"); await until(() => board().items.length === 4);
    await add("Note"); await until(() => $(".tile textarea"), "the note");
    const note = $(".tile textarea"); note.value = "Calm, then one loud color"; note.dispatchEvent(new Event("input", { bubbles: true })); note.blur();
    await until(() => board().items.at(-1).text === "Calm, then one loud color", "the note's text");
    check("A color and a note stand beside the pictures", kinds().endsWith("color:small note:small"), kinds());

    // Order, by keyboard and by hand, and undo.
    const names = () => board().items.map((i) => i.picture?.name ?? i.kind).join(" ");
    tiles()[0].focus();
    tiles()[0].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", ctrlKey: true, bubbles: true, cancelable: true }));
    await until(() => names().startsWith("tower sea wall"), "the move, got " + names());
    await wait(300);
    check("Ctrl and an arrow move a tile", document.activeElement?.dataset.id === board().items[1].id);
    const wall = tiles().find((x) => x.getAttribute("aria-label") === "Picture: wall"), first = tiles()[0];
    const from = wall.getBoundingClientRect(), to = first.getBoundingClientRect();
    const point = (el, type, x, y) => el.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, pointerType: "mouse", button: 0, clientX: x, clientY: y }));
    point(wall, "pointerdown", from.x + 40, from.y + 80);
    point(window, "pointermove", from.x + 20, from.y + 80);
    await wait(40);
    point(window, "pointermove", to.x + 10, to.y + 10);
    await wait(60);
    point(window, "pointerup", to.x + 10, to.y + 10);
    await until(() => names().startsWith("wall tower sea"), "the drag, got " + names());
    check("Dragging puts a tile where it is let go", true);
    const size = board().items[0].size;
    tiles()[0].querySelector("[aria-label^='Change size']").click();
    await until(() => board().items[0].size !== size);
    check("A tile's size changes", board().items[0].size === "wide", board().items[0].size);
    tiles()[0].focus();
    tiles()[0].dispatchEvent(new KeyboardEvent("keydown", { key: "Delete", bubbles: true, cancelable: true }));
    await until(() => board().items.length === 4, "the delete");
    press("z", { ctrlKey: true });
    await until(() => board().items.length === 5 && $$(".tile img").length === 3, "undo");
    check("Ctrl+Z brings back a picture that was removed", names().startsWith("wall"));

    // On to the other tools.
    button("Save as palette", $(".sum")).click();
    await until(() => $("[role=dialog] input"));
    $("[role=dialog] input").form.requestSubmit();
    await until(() => app.ws.palettes.some((p) => p.name === "Moodboard" && p.colors.length >= 5), "the palette");
    check("The board becomes a palette", true);
    const sea = tiles().find((x) => x.getAttribute("aria-label") === "Picture: sea");
    sea.querySelector("[aria-haspopup]").click();
    await until(() => $("[role=menu]"));
    [...$$("[role=menu] button")].find((b) => b.textContent.trim() === "Test text on it").click();
    await until(() => app.page === 2 && $(".preview .words"), "text on the picture");
    check("A picture's contrast can be tested from the board", true);
    app.page = 9; await until(() => $$(".tile img").length === 3);
    button("Moodboard actions").click(); await until(() => $("[role=menu]"));
    [...$$("[role=menu] button")].find((b) => b.textContent.trim() === "Export as a picture").click();
    await until(() => $$(".toast").some((x) => x.textContent.includes("File saved")), "the export");
    check("The board is saved as one picture", true);

""" + TAIL

SECOND = HEAD + r"""
    app.page = 9;
    await until(() => $$(".tile img").length >= 3, "the board after a restart");
    check("The board and its pictures are there after a restart", app.ws.boards[0].items.length >= 5);
    button("Moodboard actions").click(); await until(() => $("[role=menu]"));
    [...$$("[role=menu] button")].find((b) => b.textContent.trim() === "Delete moodboard").click();
    await until(() => !app.ws.boards?.length && $(".empty .starts"), "the delete");
    const before = await invoke("board_usage");
    check("Its pictures wait for undo", before.used > 0 && before.unused === 0, before);
    press("z", { ctrlKey: true });
    await until(() => app.ws.boards?.length === 1 && $$(".tile img").length >= 3, "undo");
    check("Ctrl+Z brings the board back, with its pictures", true);
""" + TAIL

THIRD = HEAD + r"""
    await app.edit([{ op: "deleteBoard", id: app.ws.boards[0].id }]);
    // Forty other edits, and undo can't reach the board any more.
    for (let i = 0; i < 41; i++) await app.edit([{ op: "setColor", hex: "#" + (i * 1000 + 4096).toString(16).padStart(6, "0").toUpperCase() }]);
    const usage = await invoke("board_usage");
    check("Pictures no board shows are counted", usage.unused === usage.used && usage.used > 0, usage);
    app.settingsOpen = true;
    await until(() => $("#settings-tab-boards")); $("#settings-tab-boards").click();
    await until(() => button("Delete them now") && !button("Delete them now").disabled, "the button");
    button("Delete them now").click();
    await until(() => $$("[role=dialog], [role=alertdialog]").length > 1 || $("[role=alertdialog]"), "the question");
    [...$$("button")].filter((b) => b.textContent.trim() === "Delete them now").at(-1).click();
    for (let i = 0; i < 60 && (await invoke("board_usage")).used; i++) await wait(50);
    check("They are deleted when asked", (await invoke("board_usage")).used === 0);
""" + TAIL

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        root = pathlib.Path(tmp)
        saves = root / "saves"
        saves.mkdir()
        os.environ["PICKERHUB_SAVES"] = str(saves)
        library = root / "library"
        report("board", FIRST.replace("%s", json.dumps(FILES), 1), library)
        exported = Image.open(saves / "Moodboard.png").convert("RGB")
        assert exported.width > 1500 and len(exported.getcolors(1 << 24)) > 200, exported.size
        print("PASS board: the exported picture has the board on it")
        folder = library / "PickerHub/pictures"
        kept = [Image.open(p) for p in folder.glob("*.jpg")]
        assert len(kept) >= 3 and all(max(i.size) <= 1600 and not i.getexif() for i in kept), [(i.size, dict(i.getexif())) for i in kept]
        print("PASS board: kept pictures are at most 1600 px and carry no camera or place")
        assert "pictures/" not in (library / "PickerHub/workspace.json").read_text()
        report("restart", SECOND, library)
        report("cleanup", THIRD, library)
        assert not list(folder.glob("*.jpg"))
