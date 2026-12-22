#!/usr/bin/env python3
"""Draws Font Finder's offline example: a small poster with an Arabic line and an English line, each
in its own bundled open font. The app reads it like any other picture; nothing about it is special
cased. Needs Pillow with raqm.

    python3 scripts/font_example.py
"""
import pathlib

from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = ROOT / "src-tauri/resources/fonts/files"
OUT = ROOT / "ui/src/assets/font-example.png"
W, H, SCALE = 960, 600, 3
INK, PAPER, SUN, SEA = "#1b2a41", "#f4ead7", "#e4572e", "#2a9d8f"


def font(name, size, weight=None):
    f = ImageFont.truetype(str(FILES / name), size * SCALE, layout_engine=ImageFont.Layout.RAQM)
    if weight:
        f.set_variation_by_axes([weight])
    return f


def main():
    page = Image.new("RGB", (W * SCALE, H * SCALE), PAPER)
    draw = ImageDraw.Draw(page)
    s = lambda *v: [x * SCALE for x in v]
    draw.ellipse(s(610, -150, 1070, 310), fill=SUN)
    draw.pieslice(s(-170, 430, 250, 850), 180, 360, fill=SEA)
    draw.rectangle(s(560, 520, 960, 600), fill=INK)
    draw.text(s(70, 210), "قهوة الصباح", font=font("Amiri-Bold.ttf", 108), fill=INK, direction="rtl", language="ar", anchor="ls")
    draw.text(s(72, 330), "Morning coffee", font=font("Montserrat[wght].ttf", 56, 700), fill=INK, direction="ltr", language="en", anchor="ls")
    page = page.resize((W, H), Image.Resampling.LANCZOS).quantize(128, dither=Image.Dither.NONE)
    page.save(OUT, optimize=True)
    print(f"{OUT.relative_to(ROOT)}: {OUT.stat().st_size / 1000:.0f} kB")


if __name__ == "__main__":
    main()
