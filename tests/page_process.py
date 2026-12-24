"""WebKit draws the page in a process of its own, which a graphics driver can bring down. The window must not stay
blank after that: the page comes back by itself, with the library as it was.

    npm --prefix ui run build
    cargo build -p pickerhub-app --features custom-protocol,qa
    python3 tests/page_process.py      Linux only
"""
import os
import pathlib
import signal
import subprocess
import tempfile
import time

from PIL import Image
from ui_tauri import APP, environment


def page_processes(mark: str) -> list[int]:
    """The web processes of the app that was started with this folder in its environment."""
    found = []
    for p in pathlib.Path("/proc").iterdir():
        try:
            if p.name.isdigit() and b"WebKitWebProcess" in (p / "cmdline").read_bytes() and mark.encode() in (p / "environ").read_bytes():
                found.append(int(p.name))
        except OSError:
            pass
    return found


def picture(kills: int, early: bool = False) -> Image.Image:
    """The window some seconds after its start, with its page's process killed so many times on the way. `early`
    does it the moment there is one, before the page is there."""
    with tempfile.TemporaryDirectory() as tmp:
        data, shot = pathlib.Path(tmp), pathlib.Path(tmp) / "shot.png"
        env = environment(data) | {"PICKERHUB_SHOT": str(shot), "PICKERHUB_WAIT": "7000"}
        app = subprocess.Popen(["dbus-run-session", "--", str(APP)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, start_new_session=True)
        for _ in range(kills):
            end = time.monotonic() + 20
            time.sleep(0 if early else 2.5)
            while not (pages := page_processes(tmp)):
                assert time.monotonic() < end, "no page to stop"
                time.sleep(0.01)
            for pid in pages:
                os.kill(pid, signal.SIGKILL)
        try:
            _, said = app.communicate(timeout=40)
        except subprocess.TimeoutExpired:
            os.killpg(app.pid, signal.SIGKILL)
            app.communicate()
            raise AssertionError("the window was still blank after 40 seconds") from None
        assert shot.exists(), f"no picture of the window: {said[-600:]}"
        return Image.open(shot).convert("L").copy()


if __name__ == "__main__":
    whole = picture(0)
    for what, kills, early in [("before the page was there", 1, True), ("once", 1, False), ("twice", 2, False)]:
        again = picture(kills, early)
        assert again.size == whole.size, (again.size, whole.size)
        moved = sum(1 for a, b in zip(again.tobytes(), whole.tobytes()) if abs(a - b) > 40) / (whole.width * whole.height)
        assert moved < 0.01, f"{moved:.1%} of the window differs after its page's process ended {what}"
        print(f"PASS page process: the window is whole again after its page's process ended {what}")
