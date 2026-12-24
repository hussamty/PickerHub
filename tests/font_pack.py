#!/usr/bin/env python3
"""The expanded font pack, as it is given to people, imported through the real app.

    python3 scripts/font_catalog.py fetch && python3 scripts/font_catalog.py pack
    cargo build -p pickerhub-app --features custom-protocol,qa
    xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/font_pack.py

Not part of CI: the pack is made from fonts that a maintainer downloads. A pack cut short and a pack
with one changed byte are refused and leave nothing; the app closed in the middle of an import leaves
nothing; the whole pack is then imported, one of its fonts is recognized in a new picture, it is still
there after a restart and a rebuilt index, and it is removed again with its files.
"""
import json
import os
import pathlib
import random
import sys
import tempfile
import threading
import time
import zipfile

from font_finder import COMMON, outcome
from font_finder import picture as draw
from ui_tauri import ROOT, run

PACK = ROOT / "dist/fonts/PickerHub-open-fonts.phfonts"

IMPORT = r"""
(async () => {
""" + COMMON + r"""
  try {
    await h.language("en"); h.page(8);
    await until(() => fonts.library && !fonts.indexing, "the bundled fonts");
    const start = JSON.stringify(fonts.library);
    for (const what of ["cut short", "with a changed byte"]) {
      await fonts.addFonts("pack");
      check("A pack " + what + " is refused", !!fonts.libraryError && JSON.stringify(fonts.library) === start, JSON.stringify([fonts.libraryError, fonts.library]));
    }
    const from = performance.now();
    await fonts.addFonts("pack");
    check("The whole pack is imported", !fonts.libraryError && fonts.library.sources.length === 1, JSON.stringify(fonts.libraryError));
    const took = Math.round(performance.now() - from);
    check("It brings the families it says it does", fonts.library.families >= 100 && fonts.library.arabic >= 25 && fonts.library.latin >= 75, JSON.stringify(fonts.library));
    results.push("SAVED " + JSON.stringify({ took, families: fonts.library.families, faces: fonts.library.faces, latin: fonts.library.latin, arabic: fonts.library.arabic }));
    paste(PICTURE); await until(() => fonts.source && fonts.searched, "the line"); await settled("the reading");
    check("A font of the pack is recognized", first()?.family === FAMILY && first().license.status === "verifiedOpen", JSON.stringify(first()));
    h.report(JSON.stringify({ results }));
  } catch (e) { h.report(JSON.stringify({ results, error: String(e?.message ?? JSON.stringify(e)), stack: e?.stack })); }
})();
"""
AGAIN = r"""
(async () => {
""" + COMMON + r"""
  try {
    await h.language("ar"); h.page(8);
    await until(() => fonts.library && !fonts.indexing, "the fonts");
    const [pack] = fonts.library.sources, families = fonts.library.families;
    check("The pack is still there after a restart", pack && !pack.missing && families >= 100, JSON.stringify(fonts.library));
    await fonts.refresh(true);
    check("Reading every font again finds the same", !fonts.libraryError && fonts.library.families === families, JSON.stringify(fonts.library));
    await fonts.remove(pack.id);
    check("It is removed", !fonts.libraryError && fonts.library.sources.length === 0 && fonts.library.families < families && fonts.library.families >= 25, JSON.stringify(fonts.library));
    h.report(JSON.stringify({ results }));
  } catch (e) { h.report(JSON.stringify({ results, error: String(e?.message ?? JSON.stringify(e)), stack: e?.stack })); }
})();
"""
INTERRUPT = r"""
(async () => {
""" + COMMON + r"""
  h.page(8); await until(() => fonts.library && !fonts.indexing, "the fonts");
  void fonts.addFonts("pack"); await pause(150); h.report("closed in the middle");
})();
"""
CLEAN = r"""
(async () => {
""" + COMMON + r"""
  try {
    h.page(8); await until(() => fonts.library && !fonts.indexing, "the fonts");
    check("An import cut off by closing the app is whole or absent", fonts.library.sources.length === 0 || fonts.library.families >= 100, JSON.stringify(fonts.library));
    for (const s of fonts.library.sources) await fonts.remove(s.id);
    h.report(JSON.stringify({ results }));
  } catch (e) { h.report(JSON.stringify({ results, error: String(e?.message ?? JSON.stringify(e)), stack: e?.stack })); }
})();
"""


def size(folder):
    return sum(f.stat().st_size for f in folder.rglob("*") if f.is_file())


def main():
    if not PACK.exists():
        sys.exit("build the pack first: python3 scripts/font_catalog.py pack")
    lock = json.loads((ROOT / "catalog/lock.json").read_text())
    bundled = (ROOT / "src-tauri/resources/fonts/manifest.json").read_text()
    only = next(f for f in lock["families"] if f"\"{f['family']}\"" not in bundled and f["family"] == (sys.argv[1] if len(sys.argv) > 1 else "Oswald"))
    font = (ROOT / "target/fonts" / lock["revision"] / only["files"][0]["path"]).read_bytes()
    shot = draw((900, 200), [("Summer terrace menu", font, None, 72, 50, 125, "#22303c")])
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        data, outside = pathlib.Path(tmp) / "data", pathlib.Path(tmp) / "outside"
        data.mkdir()
        outside.mkdir()
        whole = PACK.read_bytes()
        (outside / "short.phfonts").write_bytes(whole[: len(whole) // 2])
        with zipfile.ZipFile(PACK) as z:
            victim = next(i for i in z.infolist() if i.filename.endswith(".ttf"))
            at = victim.header_offset + 30 + len(victim.filename) + random.Random(1).randrange(victim.compress_size // 2, victim.compress_size)
        changed = bytearray(whole)
        changed[at] ^= 0x55
        (outside / "changed.phfonts").write_bytes(changed)
        choose = outside / "choose"
        os.environ["PICKERHUB_CHOOSE"] = str(choose)
        kept = data / "PickerHub/fonts"

        choose.write_text(str(PACK))
        run(INTERRUPT, None, wait=0, timeout=60, data=data)
        outcome("after closing", run(CLEAN, None, wait=0, timeout=90, data=data))
        empty = size(kept)

        # A pipe gives each reading the next file's name.
        choose.unlink()
        os.mkfifo(choose)

        def choices():
            for name in (outside / "short.phfonts", outside / "changed.phfonts", PACK):
                choose.write_text(str(name))
                time.sleep(0.5)

        threading.Thread(target=choices, daemon=True).start()
        first = "const PICTURE = " + json.dumps(shot) + ", FAMILY = " + json.dumps(only["family"]) + ";" + IMPORT
        done = outcome("import", run(first, None, wait=0, timeout=200, data=data))
        print("    ", next(r for r in done if r.startswith("SAVED"))[6:], f"· {size(kept) / 1e6:.1f} MB in the data folder")
        choose.unlink()
        outcome("reopened", run(AGAIN, None, wait=0, timeout=150, data=data))
        assert size(kept) <= empty + 200_000, f"{size(kept)} bytes are left, {empty} before"
        assert not list(kept.rglob("*.ttf")), "font files are left"
        print("ok   Nothing of the pack is left in the data folder")


if __name__ == "__main__":
    main()
