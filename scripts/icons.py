"""Render the mark (scripts/mark.py) into the PNG, ICO and ICNS files the app and its packages use, the
tray's images, and the title bar's mark at 1x, 2x and 3x (ui/src/assets/mark@*.png).

Every size is drawn from the source made for it, never shrunk from a bigger one: 16 px pixel by pixel
(mark.PIXELS_16), 24 px from icon-small.svg and 32 px from icon-32.svg, whose strokes land on whole
pixels, and 48 px up from icon.svg. Needs ffmpeg built with librsvg, and Pillow. Run after
scripts/mark.py; the outputs are committed.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mark  # noqa: E402

ICONS = Path(__file__).resolve().parents[1] / "src-tauri" / "icons"
ASSETS = Path(__file__).resolve().parents[1] / "ui" / "src" / "assets"
YELLOW, WHITE, PLATE = (255, 240, 0, 255), (255, 255, 255, 255), (17, 17, 17, 255)


def render(svg: Path, size: int) -> Image.Image:
    """librsvg at the target size, so edges on whole pixels stay sharp."""
    with tempfile.TemporaryDirectory() as work:
        target = Path(work) / "icon.png"
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-width", str(size), "-height", str(size), "-i", svg,
                        "-frames:v", "1", target], check=True)
        return Image.open(target).convert("RGBA")


def sixteen() -> Image.Image:
    """The tile with smooth corners (drawn 16 times larger, then reduced), the P painted pixel by pixel."""
    big = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    ImageDraw.Draw(big).rounded_rectangle([0, 0, 255, 255], radius=53, fill=PLATE)
    img = big.resize((16, 16), Image.LANCZOS)
    for y, row in enumerate(mark.PIXELS_16):
        for x, c in enumerate(row):
            if c == "#":
                img.putpixel((x, y), YELLOW)
            elif c == "W":
                img.putpixel((x, y), WHITE)
    return img


def main():
    master = ICONS / "icon.svg"
    images = {16: sixteen(), 24: render(ICONS / "icon-small.svg", 24), 32: render(ICONS / "icon-32.svg", 32)}
    for size in (48, 64, 128, 256, 512, 1024):
        images[size] = render(master, size)
    for size, name in [(32, "32x32.png"), (128, "128x128.png"), (512, "icon.png")]:
        images[size].save(ICONS / name, optimize=True)
    images[256].save(ICONS / "icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)],
                     append_images=[images[s] for s in (16, 24, 32, 48, 64, 128)])
    images[1024].save(ICONS / "icon.icns", append_images=[images[s] for s in (16, 32, 64, 128, 256, 512)])
    # The tray: the 32 px icon on Windows and Linux; on macOS a template image, the P in black, that the
    # menu bar recolors (18 points, drawn at 2x).
    images[32].save(ICONS / "tray.png", optimize=True)
    render(ICONS / "glyph.svg", 36).save(ICONS / "tray-template.png", optimize=True)
    # The title bar's mark, 26 points, as pixels for each screen density: the window draws an <img>
    # of an SVG through a whole page of its own, which is far slower to first show than a PNG.
    for scale in (1, 2, 3):
        render(ICONS / "titlebar.svg", 26 * scale).save(ASSETS / f"mark@{scale}x.png", optimize=True)
    for path in sorted(ICONS.iterdir()):
        print(f"{path.name:18} {path.stat().st_size:>8}")


if __name__ == "__main__":
    main()
