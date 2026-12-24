"""Text on pictures and gradients, in the real Tauri WebView (docs/audit-2026-12-24.md, C3): the worst point
under the text decides, and the ways out really pass. The verdict is checked against the pixels the window
drew.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/text_on_pictures.py
"""
import base64, io, json, pathlib, tempfile

from PIL import Image

from daily_palette import HEAD, TAIL, report


def picture() -> str:
    """Dark blue above, nearly white below."""
    image = Image.new("RGB", (800, 400), (16, 32, 72))
    image.paste((240, 240, 236), (0, 200, 800, 400))
    out = io.BytesIO()
    image.save(out, "PNG")
    return base64.b64encode(out.getvalue()).decode()


SCRIPT = HEAD + r"""
    const file = (b64, name) => new File([Uint8Array.from(atob(b64), (c) => c.charCodeAt(0))], name, { type: "image/png" });
    const drop = (f) => { const data = new DataTransfer(); data.items.add(f); for (const type of ["dragenter", "dragover", "drop"]) window.dispatchEvent(new DragEvent(type, { dataTransfer: data, bubbles: true, cancelable: true })); };
    const ratio = () => Number($(".verdict .ratio")?.textContent.replace(":1", ""));
    const failing = () => $(".verdict")?.classList.contains("fail");
    app.contrastFg = "#FFFFFF";
    Object.assign(app.tools, { usage: "text", contrastTarget: 4.5, textSize: 20, weight: 400, opacity: 100 });
    app.page = 2;
    await until(() => $(".ground [role=radio]"));
    $$(".ground [role=radio]")[2].click();
    await until(() => $(".preview .empty"), "the invitation");
    drop(file(%s, "two halves.png"));
    await until(() => $(".preview .words") && $(".verdict"), "the picture");
    check("A picture dropped on this page is tested here", app.page === 2);

    // At the top the text is on the dark half, at the bottom on the light one.
    const words = $(".preview .words");
    const press = (key, times = 1) => { for (let i = 0; i < times; i++) words.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })); };
    press("ArrowUp", 40);
    await until(() => ratio() > 10, "white on dark blue, got " + ratio());
    check("White text on the dark half passes", !failing());
    press("ArrowDown", 12);
    await until(() => failing(), "the edge between the halves");
    check("The worst point decides, not the average", ratio() < 1.3, ratio());
    const under = () => {
      const m = $(".worst").getBoundingClientRect(), box = words.getBoundingClientRect(), x = m.x + m.width / 2, y = m.y + m.height / 2;
      return x >= box.left - 2 && x <= box.right + 2 && y >= box.top - 2 && y <= box.bottom + 2;
    };
    await until(under, "the mark under the text");
    check("and it is marked under the text", true);
    check("The share that passes is said", /Only \d+% of what is under the text/.test($(".verdict").textContent), $(".verdict").textContent);

    const way = (name) => $$(".way").find((w) => w.textContent.includes(name));
    const labels = $$(".way strong").map((x) => x.textContent);
    check("Only ways that work are offered: an overlay and another place, and no dark text across a dark edge", ["Black overlay under the text", "Move the text: "].every((x) => labels.some((l) => l.startsWith(x))) && !labels.includes("Dark text"), labels);
    way("Black overlay").click();
    await until(() => !failing(), "the overlay");
    check("The suggested overlay is just enough", ratio() >= 4.5 && ratio() < 4.7, ratio());
    check("It can be copied as CSS", /linear-gradient\(rgb\(0 0 0 \/ \d+%\) 0 100%\)/.test($("pre").textContent), $("pre").textContent);
    button("Remove overlay").click();
    await until(() => failing());
    way("Move the text").click();
    await until(() => !failing(), "the other place");
    check("Moving the text to the place suggested passes", ratio() > 10, ratio());
    press("ArrowDown", 40); await until(() => failing());
    way("Dark text").click();
    await until(() => !failing(), "dark text");
    check("Dark text passes on the light half", app.contrastFg === "#111111" && ratio() > 10, [app.contrastFg, ratio()]);

    const box0 = $(".check input"); box0.click();
    await until(() => $(".marks.on"), "the marks");
    const m = $(".marks"), px = m.getContext("2d").getImageData(0, 0, m.width, m.height).data;
    const marked = (y) => px[(y * m.width + Math.floor(m.width / 2)) * 4 + 3] > 0;
    check("Places where dark text fails are marked, and only those", marked(3) && !marked(m.height - 3));
    box0.click();

    // A gradient: from dark to light, so white text fails toward the light end.
    app.gradientDraft = { id: "", name: "Fade", type: "linear", angle: 90, interpolation: "", stops: [{ hex: "#101010", pos: 0 }, { hex: "#F0F0F0", pos: 100 }] };
    app.contrastFg = "#FFFFFF";
    $$(".ground [role=radio]")[1].click();
    await until(() => $(".verdict") && $(".preview").style.background.includes("gradient"), "the gradient");
    for (let i = 0; i < 6; i++) $(".preview .words").dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", shiftKey: true, bubbles: true, cancelable: true }));
    await until(() => failing() && ratio() < 1.4, "the light end, got " + ratio());
    const wide = ratio();
    $(".preview .words").dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", shiftKey: true, bubbles: true, cancelable: true }));
    for (let i = 0; i < 6; i++) $(".preview .words").dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", shiftKey: true, bubbles: true, cancelable: true }));
    await until(() => ratio() > wide, "the dark end");
    check("On a gradient the ratio changes with the place", ratio() > wide, [wide, ratio()]);
    $$(".ground [role=radio]")[0].click();
    await until(() => $("#contrast-bg"));
    check("Plain colors are one press back", true);
""" + TAIL

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        report("text", SCRIPT.replace("%s", json.dumps(picture()), 1), pathlib.Path(tmp))
