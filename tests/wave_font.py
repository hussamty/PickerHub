"""A typeface no catalog can hold, for the Font Finder tests: a bundled TrueType font with its
outlines bent into waves and its names changed. Made while the tests run and never shipped; standard
library only.

    python3 tests/wave_font.py out.ttf
"""
import math
import pathlib
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "src-tauri/resources/fonts/files/Poppins-Bold.ttf"
FAMILY = "PickerHub Wave"


def bend(x, y):
    """Every point moves sideways along one wave and up or down along another."""
    return round(x + 70 * math.sin(y / 120)), round(y + 55 * math.sin(x / 70))


def bent(glyph: bytes) -> bytes:
    """A simple glyph with every point moved; composites are built from glyphs that are."""
    count = struct.unpack(">h", glyph[:2])[0] if glyph else -1
    if count <= 0:
        return glyph
    ends = struct.unpack(f">{count}H", glyph[10 : 10 + 2 * count])
    at = 10 + 2 * count
    at += 2 + struct.unpack(">H", glyph[at : at + 2])[0]  # hinting would undo the change
    flags = []
    while len(flags) <= ends[-1]:
        flag, at = glyph[at], at + 1
        flags.append(flag)
        if flag & 8:
            flags += [flag] * glyph[at]
            at += 1
    axes = []
    for short, same in ((2, 16), (4, 32)):
        value, values = 0, []
        for flag in flags:
            if flag & short:
                value += glyph[at] if flag & same else -glyph[at]
                at += 1
            elif not flag & same:
                value += struct.unpack(">h", glyph[at : at + 2])[0]
                at += 2
            values.append(value)
        axes.append(values)
    points = [bend(x, y) for x, y in zip(*axes)]
    xs, ys = zip(*points)
    steps = lambda v: struct.pack(f">{len(v)}h", *(b - a for a, b in zip((0, *v), v)))
    out = struct.pack(">5h", count, min(xs), min(ys), max(xs), max(ys)) + glyph[10 : 10 + 2 * count]
    out += b"\0\0" + bytes(f & 1 for f in flags) + steps(xs) + steps(ys)
    return out + b"\0" * (-len(out) % 4)


def names() -> bytes:
    text = {1: FAMILY, 2: "Bold", 3: FAMILY + " test", 4: FAMILY + " Bold", 6: "PickerHubWave-Bold"}
    records, data = b"", b""
    for key, value in text.items():
        raw = value.encode("utf-16-be")
        records += struct.pack(">6H", 3, 1, 0x409, key, len(raw), len(data))
        data += raw
    return struct.pack(">3H", 0, len(text), 6 + len(records)) + records + data


def make() -> bytes:
    font = SOURCE.read_bytes()
    tables = {}
    for i in range(struct.unpack(">H", font[4:6])[0]):
        tag, _, offset, length = struct.unpack(">4s3I", font[12 + 16 * i : 28 + 16 * i])
        tables[tag] = font[offset : offset + length]
    count = struct.unpack(">H", tables[b"maxp"][4:6])[0]
    long = struct.unpack(">h", tables[b"head"][50:52])[0]
    loca = [v * (1 if long else 2) for v in struct.unpack(f">{count + 1}{'I' if long else 'H'}", tables[b"loca"])]
    glyphs, places = b"", [0]
    for a, b in zip(loca, loca[1:]):
        glyphs += bent(tables[b"glyf"][a:b])
        places.append(len(glyphs))
    head = bytearray(tables[b"head"])
    head[8:12], head[50:52] = b"\0" * 4, struct.pack(">h", 1)
    tables |= {b"glyf": glyphs, b"loca": struct.pack(f">{count + 1}I", *places), b"head": bytes(head), b"name": names()}
    for gone in (b"DSIG", b"fpgm", b"prep", b"cvt ", b"hdmx", b"LTSH", b"VDMX"):
        tables.pop(gone, None)
    n = len(tables)
    power = 1 << (n.bit_length() - 1)
    out = struct.pack(">I4H", 0x00010000, n, power * 16, power.bit_length() - 1, n * 16 - power * 16)
    body, at = b"", 12 + 16 * n
    for tag, data in sorted(tables.items()):
        padded = data + b"\0" * (-len(data) % 4)
        total = sum(struct.unpack(f">{len(padded) // 4}I", padded)) & 0xFFFFFFFF
        out += struct.pack(">4s3I", tag, total, at + len(body), len(data))
        body += padded
    return out + body


if __name__ == "__main__":
    pathlib.Path(sys.argv[1]).write_bytes(make())
