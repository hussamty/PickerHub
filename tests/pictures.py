"""Pictures in the real Tauri WebView: the formats the web view reads for the core, the original's own pixel,
and files that can't be read (docs/audit-2026-12-24.md, F2 and the smaller limits).

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/pictures.py
"""
import base64, io, os, pathlib, tempfile

from PIL import Image, ImageDraw

from daily_palette import HEAD, TAIL, report

THREE = [(0x28, 0x56, 0xB4), (0xF2, 0xC1, 0x4E), (0xC8, 0x55, 0x3D)]
AVIF = pathlib.Path(__file__).resolve().parent.parent / "crates/images/tests/fixtures/full-444.avif"


def drawn(kind: str) -> bytes:
    image = Image.new("RGB", (192, 64))
    for i, color in enumerate(THREE):
        image.paste(color, (i * 64, 0, i * 64 + 64, 64))
    out = io.BytesIO()
    image.save(out, kind)
    return out.getvalue()


def detailed() -> bytes:
    """3000 by 2000, grey, with lines one pixel wide: the preview is a quarter of it and blends them away."""
    image = Image.new("RGB", (3000, 2000), (128, 128, 128))
    draw = ImageDraw.Draw(image)
    draw.line([(1500, 0), (1500, 2000)], fill=(255, 0, 0))
    out = io.BytesIO()
    image.save(out, "PNG")
    return out.getvalue()


SVG = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 30 10"><rect width="10" height="10" fill="#2856B4"/><rect x="10" width="10" height="10" fill="#F2C14E"/><rect x="20" width="10" height="10" fill="#C8553D"/></svg>'

SCRIPT = HEAD + r"""
    const FILES = %s;
    const bytes = (b64) => Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
    const drop = (name, type, b64) => { const data = new DataTransfer(); data.items.add(new File([bytes(b64)], name, { type })); window.dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true })); };
    const result = () => h.colors().result;
    const near = (hex, want) => [1, 3, 5].every((i) => Math.abs(parseInt(hex.slice(i, i + 2), 16) - parseInt(want.slice(i, i + 2), 16)) <= 3);
    const bare = (name) => name.replace(/\.\w+$/, "");
    const WANT = ["#2856B4", "#F2C14E", "#C8553D"];
    app.page = 3;
    for (const [name, type, b64] of FILES.good) {
      drop(name, type, b64);
      await until(() => result()?.name === bare(name), name);
      const colors = result().colors.map((c) => c.hex);
      check(`${name} is read, with its colors`, colors.length <= 6 && WANT.every((w) => colors.some((c) => near(c, w))), colors);
    }
    // A file with the system's dialog, in a format the core doesn't decode.
    button("Change image").click();
    await until(() => result()?.name === "chosen", "the file from the dialog");
    check("A chosen file goes the same way", WANT.every((w) => result().colors.some((c) => near(c.hex, w))), result().colors.map((c) => c.hex));

    for (const [name, type, b64, says] of FILES.bad) {
      app.toasts = [];
      drop(name, type, b64);
      const said = () => $$(".toast").map((x) => x.textContent);
      await until(() => said().some((x) => x.includes(says)), `${name}: ${says}`);
      check(`${name} is refused in words`, true);
    }

    // One red line of one pixel in 3000: the preview shows a grey, the original has the red.
    drop("lines.png", "image/png", FILES.detailed);
    await until(() => result()?.name === "lines", "the large picture");
    const r = result();
    check("The preview is smaller than the picture", r.previewWidth === 768 && r.width === 3000, [r.previewWidth, r.width]);
    const at = async (x) => (await invoke("image_pixel", { source: r.source, x: (x + 0.5) / 3000, y: 0.5 })).hex;
    check("The original's own pixels are read", (await at(1500)) === "#FF0000" && (await at(1499)) === "#808080" && (await at(1501)) === "#808080", [await at(1499), await at(1500), await at(1501)]);
    const guide = $(".guide [role=slider]");
    for (const key of ["ArrowRight", "ArrowLeft"]) guide.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    const shown = () => $(".picked .code, .pixel .code, main .chip.big + .code")?.textContent ?? "";
    await until(() => shown().includes("#808080"), "the exact pixel, got " + shown());
    const copy = document.createElement("canvas"); copy.width = r.previewWidth; copy.height = r.previewHeight;
    const image = new Image(); image.src = r.preview; await image.decode();
    copy.getContext("2d").drawImage(image, 0, 0);
    const blend = [...copy.getContext("2d").getImageData(384, 256, 1, 1).data].slice(0, 3);
    check("A picked point is the original's color, not the preview's blend", blend[0] > 140 && blend[1] < 120, [blend, shown()]);
    check("and its place is counted in the original", shown().startsWith("1501, "), shown());
""" + TAIL

if __name__ == "__main__":
    import json

    b64 = lambda b: base64.b64encode(b).decode()
    files = {
        "good": [
            ["vector.svg", "image/svg+xml", b64(SVG.encode())],
            ["moving.gif", "image/gif", b64(drawn("GIF"))],
            ["bitmap.bmp", "image/bmp", b64(drawn("BMP"))],
            ["small.avif", "image/avif", b64(AVIF.read_bytes())],
            ["web.webp", "image/webp", b64(drawn("WEBP"))],
        ],
        "bad": [
            ["photo.heic", "image/heic", b64(b"\0\0\0\x18ftypheic" + b"\0" * 64), "HEIC"],
            ["broken.svg", "image/svg+xml", b64(b"not a picture"), "open this picture"],
            ["notes.txt", "text/plain", b64(b"hello"), "PNG"],
        ],
        "detailed": b64(detailed()),
    }
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        root = pathlib.Path(tmp)
        (root / "chosen.svg").write_text(SVG)
        (root / "choice").write_text(str(root / "chosen.svg"))
        os.environ["PICKERHUB_CHOOSE"] = str(root / "choice")
        report("pictures", SCRIPT.replace("%s", json.dumps(files), 1), root / "library")
