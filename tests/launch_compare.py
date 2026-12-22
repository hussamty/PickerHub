#!/usr/bin/env python3
"""Launch time and idle cost of one or more PickerHub builds, side by side.

    python3 tests/launch_compare.py [--runs 12] [--idle 6] [--json OUT] name=path/to/pickerhub ...

Every round starts each build once, in turn, so a change in the machine's load meets them alike. A
build runs on its own throwaway library, X server and session bus, with the app's local timing log on:
the launch time is the app's own "launch-to-workbench" (process start to the workbench drawn). After
--idle seconds of rest it reads the memory (PSS, so shared pages count once) of the app and its
helper processes, and the processor time they use over the next two seconds. Linux only.
"""
import argparse, json, os, pathlib, shutil, statistics, subprocess, tempfile, time

from processes import helpers, stop

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIXTURE = ROOT / "crates/store/tests/fixtures/v12-escaped.json"
TICK = os.sysconf("SC_CLK_TCK")


def tree(pid):
    return [pid, *(p for p, _ in helpers(pid))]


def pss(pids):
    total = 0
    for pid in pids:
        try:
            for line in open(f"/proc/{pid}/smaps_rollup"):
                if line.startswith("Pss:"):
                    total += int(line.split()[1])
        except OSError:
            pass
    return total / 1024


def ticks(pids):
    total = 0
    for pid in pids:
        try:
            fields = pathlib.Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
            total += int(fields[11]) + int(fields[12])
        except (OSError, IndexError):
            pass
    return total


def once(binary, display, idle):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        data = pathlib.Path(tmp)
        library = data / "PickerHub"
        library.mkdir()
        ws = json.loads(FIXTURE.read_text())
        ws.update(diagnosticsEnabled=True, globalShortcut=False)
        (library / "workspace.json").write_text(json.dumps(ws))
        home = data / "xdg"
        env = dict(os.environ, DISPLAY=display, PICKERHUB_DATA_DIR=str(data), GDK_BACKEND="x11", XDG_SESSION_TYPE="x11",
                   XDG_CONFIG_HOME=str(home / "config"), XDG_CACHE_HOME=str(home / "cache"), XDG_DATA_HOME=str(home / "data"))
        env.pop("WAYLAND_DISPLAY", None)
        # The private bus's process is the root; the app and WebKit's helpers are below it.
        process = subprocess.Popen(["dbus-run-session", "--", str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            log, launch, deadline = library / "diagnostics.jsonl", None, time.monotonic() + 30
            while launch is None and time.monotonic() < deadline:
                time.sleep(0.1)
                if log.exists():
                    for line in log.read_text().splitlines():
                        entry = json.loads(line)
                        if entry["operation"] == "launch-to-workbench":
                            launch = entry["milliseconds"]
            if launch is None:
                raise SystemExit(f"{binary}: no launch time reported")
            if not idle:
                return {"launch": launch}
            time.sleep(idle)
            pids = tree(process.pid)
            before = ticks(pids)
            time.sleep(2)
            return {"launch": launch, "pss": pss(pids), "cpu": (ticks(pids) - before) / TICK / 2 * 100, "processes": len(pids)}
        finally:
            stop(process, grace=4)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("builds", nargs="+")
    ap.add_argument("--runs", type=int, default=12)
    ap.add_argument("--idle", type=float, default=6)
    ap.add_argument("--memory-runs", type=int, default=4, help="rounds that also wait for the idle numbers")
    ap.add_argument("--json")
    args = ap.parse_args()
    builds = dict(b.split("=", 1) for b in args.builds)
    number = next(n for n in range(140, 200) if not pathlib.Path(f"/tmp/.X{n}-lock").exists())
    server = subprocess.Popen([shutil.which("Xvfb"), f":{number}", "-screen", "0", "1400x1000x24", "-nolisten", "tcp"], stderr=subprocess.DEVNULL)
    time.sleep(1)
    results = {name: [] for name in builds}
    try:
        for path in builds.values():
            once(path, f":{number}", 0)  # warms the disk cache
        for i in range(args.runs):
            order = list(builds.items())
            for name, path in order if i % 2 == 0 else order[::-1]:
                results[name].append(once(path, f":{number}", args.idle if i < args.memory_runs else 0))
    finally:
        server.terminate()
        server.wait()
    for name, rows in results.items():
        launch = sorted(r["launch"] for r in rows)
        idle = [r for r in rows if "pss" in r]
        print(f"{name}: launch median {statistics.median(launch):.0f} ms, p95 {launch[min(len(launch) - 1, int(len(launch) * 0.95))]:.0f} ms"
              f" ({len(rows)} runs); idle {statistics.median(r['pss'] for r in idle):.0f} MiB PSS, {statistics.median(r['cpu'] for r in idle):.1f}% CPU")
    if args.json:
        pathlib.Path(args.json).write_text(json.dumps(results, indent=1))


if __name__ == "__main__":
    main()
