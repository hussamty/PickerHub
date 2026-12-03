"""Ending the app under test together with the helper processes it started.

WebKit runs the page in helper processes that outlive the app by a moment, and as they quit Mesa
writes their shader cache into the test's XDG_CACHE_HOME. A test that removes its folder as soon as
the app has exited races them: OSError: [Errno 39] Directory not empty: 'mesa_shader_cache'.
"""
import contextlib
import os
from pathlib import Path
import signal
import subprocess
import time


def _stat(pid):
    """(state, parent, start time) of a process, or None once it is gone."""
    try:
        fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    except (OSError, IndexError):
        return None
    return fields[0], int(fields[1]), fields[19]


def helpers(pid):
    """Every process below pid, with its start time, so a reused pid is not taken for a helper.

    Call it while the app runs: once the app has exited its helpers belong to init.
    """
    children = {}
    for entry in Path("/proc").iterdir():
        if entry.name.isdigit() and (stat := _stat(entry.name)):
            children.setdefault(stat[1], []).append((int(entry.name), stat[2]))
    found, parents = set(), [pid]
    while parents:
        for child in children.get(parents.pop(), []):
            found.add(child)
            parents.append(child[0])
    return found


def _running(helper):
    stat = _stat(helper[0])
    return stat is not None and stat[2] == helper[1] and stat[0] != "Z"


def _wait(found, seconds):
    deadline = time.monotonic() + seconds
    while any(map(_running, found)) and time.monotonic() < deadline:
        time.sleep(0.05)


def settle(found, grace=10):
    """Wait for the helpers to quit; one still running after grace seconds is killed."""
    _wait(found, grace)
    for pid, _ in filter(_running, found):
        with contextlib.suppress(ProcessLookupError):
            os.kill(pid, signal.SIGKILL)
    _wait(found, 2)


def stop(process, grace=10):
    """Terminate the app, then settle its helpers."""
    found = helpers(process.pid)
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
    settle(found, grace)
