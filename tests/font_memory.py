#!/usr/bin/env python3
"""Font Finder's memory over many pictures: 50 rounds of analyze, cancel and replace in the real app,
then one picture at the size limit, then the engine left alone until it goes. Linux only.

    cargo build --release -p pickerhub-app --features custom-protocol,qa
    PICKERHUB_APP=target/release/pickerhub xvfb-run -a -s '-screen 0 1400x900x24' python3 tests/font_memory.py

Prints the app's memory (PSS, with WebKit's processes) and the font engine's, by round. Fails when either
is still growing over the second half by more than a tenth, or when the engine does not leave.
"""
import json
import os
import pathlib
import statistics
import sys
import tempfile
import threading
import time

from font_finder import COMMON, picture
from launch_compare import pss
from processes import helpers
from ui_tauri import APP, run

ROUNDS = int(os.environ.get("ROUNDS", 50))
SCRIPT = r"""
(async () => {
""" + COMMON + r"""
  try {
    await h.language("en"); h.page(8);
    await until(() => fonts.library && !fonts.indexing, "the fonts");
    const at = [Date.now()];
    for (let i = 0; i < ROUNDS; i++) {
      paste(i % 2 ? A : B, `round-${i}.png`);
      await until(() => fonts.source?.name.startsWith(`round-${i}`), "picture " + i);
      await until(() => fonts.searched, "its lines"); await settled("its text");
      if (!fonts.active.answer?.runs[0]?.candidates.length) throw new Error("no answer in round " + i);
      fonts.reread(fonts.active); await pause(15); fonts.stop(fonts.active);
      at.push(Date.now());
      await pause(60);
    }
    const huge = document.createElement("canvas"); huge.width = 8000; huge.height = 5000;
    const g = huge.getContext("2d"); g.fillStyle = "#f4efe6"; g.fillRect(0, 0, 8000, 5000); g.fillStyle = "#222"; g.font = "bold 320px sans-serif"; g.fillText("A very large poster", 700, 2400);
    const url = huge.toDataURL("image/png"); huge.width = huge.height = 0;
    paste(url, "huge.png"); await until(() => fonts.source?.name.startsWith("huge"), "the large picture", 2500); await settled("its text");
    check("A picture at the size limit is read", /poster/i.test(fonts.active.answer?.transcription.text ?? ""), JSON.stringify(fonts.active.error ?? fonts.active.answer?.transcription));
    fonts.close();
    await pause(100000);
    h.report(JSON.stringify({ results, at }));
  } catch (e) { h.report(JSON.stringify({ results, error: String(e?.message ?? JSON.stringify(e)), stack: e?.stack })); }
})();
"""


def main():
    pair = picture((1200, 330), [("Harbor lights tonight", "Montserrat[wght].ttf", 700, 62, 50, 120, "#1b2a41"), ("مكتبة الألوان الجديدة", "Tajawal-Bold.ttf", None, 60, 260, 250, "#1b2a41")])
    other = picture((1200, 200), [("Quiet rooms upstairs", "PlayfairDisplay[wght].ttf", 400, 58, 40, 120, "#f4ead7")], ground="#20303a")
    seen, ends = [], threading.Event()

    def watch():
        while not ends.wait(1.0):
            own = [p for p, _ in helpers(me) if pathlib.Path(f"/proc/{p}/exe").exists() and pathlib.Path(f"/proc/{p}/exe").resolve() == APP.resolve()]
            mine = next((p for p in own if b"--font-engine" not in pathlib.Path(f"/proc/{p}/cmdline").read_bytes()), None)
            if not mine:
                continue
            below = [p for p, _ in helpers(mine)]
            engine = [p for p in below if b"--font-engine" in pathlib.Path(f"/proc/{p}/cmdline").read_bytes()] if below else []
            seen.append((time.time(), pss([mine]), pss([p for p in below if p not in engine]), pss(engine)))

    me = os.getpid()
    thread = threading.Thread(target=watch, daemon=True)
    thread.start()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        text = run(f"const ROUNDS = {ROUNDS}, A = {json.dumps(pair)}, B = {json.dumps(other)};" + SCRIPT, None, wait=0, timeout=420, data=pathlib.Path(tmp))
    ends.set()
    thread.join()
    line = next((x for x in reversed(text.splitlines()) if x.startswith("{")), "{}")
    data = json.loads(line)
    if "error" in data or not data.get("results"):
        sys.exit(f"FAIL {data.get('error') or text[-800:]}")
    print("ok  ", *data["results"])
    start = seen[0][0]
    for at, app, web, engine in seen[:: max(1, len(seen) // 24)]:
        print(f"     {at - start:5.0f} s  app {app:5.0f} MiB  WebKit {web:5.0f} MiB  engine {engine:5.0f} MiB")
    peak = max(seen, key=lambda s: sum(s[1:]))
    print(f"     peak {peak[1]:.0f} + {peak[2]:.0f} + {peak[3]:.0f} MiB at {peak[0] - start:.0f} s; at the end {seen[-1][1]:.0f} + {seen[-1][2]:.0f} + {seen[-1][3]:.0f} MiB")
    # The first rounds fill caches; after a quarter of them nothing should go on growing.
    marks = [data["at"][round(ROUNDS * k)] / 1000 for k in (0.25, 0.5, 0.75, 1)]
    for i, part in enumerate(("app", "WebKit", "engine"), 1):
        early, late = (statistics.median(s[i] for s in seen if a <= s[0] <= b) for a, b in (marks[:2], marks[2:]))
        print(f"     {part}: {early:.0f} MiB in the second quarter of the rounds, {late:.0f} MiB in the last")
        if late > early * 1.1 + 5:
            sys.exit(f"FAIL {part} is still growing")
    if len(sys.argv) > 1:
        pathlib.Path(sys.argv[1]).write_text(json.dumps([[round(v, 1) for v in s] for s in seen]))
    if seen[-1][3] > 0:
        sys.exit("FAIL the engine is still there")
    print("ok   The engine left and took its memory with it")


if __name__ == "__main__":
    main()
