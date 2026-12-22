#!/usr/bin/env python3
"""The everyday tools of one or more QA builds, timed side by side: moving between pages, colors from an
image, and frames while the picker's hue is dragged; with --pick also the eyedropper.

    python3 tests/interaction_compare.py [--runs 6] [--pages 8] [--json OUT] name=path/to/pickerhub ...

Give builds of the same kind (both optimized, both with the `qa` feature). Each round opens every build
once, in turn, on its own throwaway library and X server. Only the first --pages tools are visited, so
that builds with a different number of tools do the same work. The eyedropper's time is the app's own
"native-first-sample": from the request to the lens showing its first pixel. Linux only.
"""
import argparse
import json
import os
import pathlib
import statistics
import subprocess
import tempfile
import time

import ui_tauri
from processes import stop

SCRIPT = """
(async () => {
  const h = __pickerhub, frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))), wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const c = document.createElement("canvas"); c.width = 1600; c.height = 1200; const g = c.getContext("2d");
  for (let i = 0; i < 900; i++) { g.fillStyle = `hsl(${(i * 47) % 360} ${40 + i % 50}% ${20 + i % 60}%)`; g.fillRect((i * 97) % 1600, (i * 61) % 1200, 240, 160); }
  const url = c.toDataURL("image/png"), pages = [], images = [], frames = [];
  await h.setting("reduceMotion", true); await wait(600);
  for (let i = 0; i < PAGES * 7; i++) { const t = performance.now(); h.page((i + 1) % PAGES); await frame(); if (i >= PAGES) pages.push(performance.now() - t); await wait(60); }
  for (let i = 0; i < 11; i++) { const t = performance.now(); await h.image(url); if (i) images.push(performance.now() - t); }
  h.page(0); await wait(700);
  const hue = document.querySelector("input.hue"); let last = performance.now(), v = 0;
  for (let i = 0; i < 180; i++) { hue.value = String(v = (v + 3) % 360); hue.dispatchEvent(new Event("input")); await new Promise((r) => requestAnimationFrame(r)); const now = performance.now(); if (i > 5) frames.push(now - last); last = now; }
  h.report(JSON.stringify({ pages, images, frames }));
})().catch((e) => __pickerhub.report("ERR " + e));
"""
PICK = '(function go(){ if (window.__pickerhub?.app?.ws) window.dispatchEvent(new KeyboardEvent("keydown", {key: "F8"})); else setTimeout(go, 100); })()'


def tools(binary, pages):
    ui_tauri.APP = pathlib.Path(binary)
    text = ui_tauri.run(f"const PAGES = {pages};" + SCRIPT, None, wait=0, timeout=120)
    return json.loads(next(x for x in text.splitlines() if x.startswith("{")))


def pick(binary):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        data = pathlib.Path(tmp)
        library = data / "PickerHub"
        library.mkdir()
        ws = json.loads(ui_tauri.FIXTURE.read_text())
        ws.update(diagnosticsEnabled=True, globalShortcut=False)
        (library / "workspace.json").write_text(json.dumps(ws))
        home = data / "xdg"
        env = dict(os.environ, PICKERHUB_DATA_DIR=str(data), PICKERHUB_EVAL=PICK, GDK_BACKEND="x11", XDG_SESSION_TYPE="x11",
                   XDG_CONFIG_HOME=str(home / "config"), XDG_CACHE_HOME=str(home / "cache"), XDG_DATA_HOME=str(home / "data"))
        env.pop("WAYLAND_DISPLAY", None)
        process = subprocess.Popen(["dbus-run-session", "--", str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            log, deadline = library / "diagnostics.jsonl", time.monotonic() + 25
            while time.monotonic() < deadline:
                time.sleep(0.1)
                for line in log.read_text().splitlines() if log.exists() else []:
                    entry = json.loads(line)
                    if entry["operation"] == "native-first-sample":
                        return entry["milliseconds"]
            raise SystemExit(f"{binary}: the lens reported no time")
        finally:
            stop(process, grace=4)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("builds", nargs="+")
    ap.add_argument("--runs", type=int, default=6)
    ap.add_argument("--pages", type=int, default=8)
    ap.add_argument("--pick", type=int, default=0, help="rounds that also open the eyedropper")
    ap.add_argument("--json")
    args = ap.parse_args()
    builds = {k: pathlib.Path(v).resolve() for k, v in (b.split("=", 1) for b in args.builds)}
    found = {name: {"pages": [], "images": [], "frames": [], "eyedropper": []} for name in builds}
    for i in range(args.runs):
        for name, path in list(builds.items())[:: 1 if i % 2 == 0 else -1]:
            for key, values in tools(path, args.pages).items():
                found[name][key] += values
    for i in range(args.pick):
        for name, path in list(builds.items())[:: 1 if i % 2 == 0 else -1]:
            found[name]["eyedropper"].append(pick(path))
    for name, parts in found.items():
        for key, values in parts.items():
            if values:
                v = sorted(values)
                print(f"{name:10} {key:10} n {len(v):4}  median {statistics.median(v):7.1f} ms  p95 {v[min(len(v) - 1, int(len(v) * 0.95))]:7.1f} ms")
    if args.json:
        pathlib.Path(args.json).write_text(json.dumps(found))


if __name__ == "__main__":
    main()
