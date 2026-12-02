#!/usr/bin/env python3
"""The tray's Show/Hide item follows the window, read from the tray's own D-Bus menu.

    cargo build -p pickerhub-app --features custom-protocol,qa
    dbus-run-session -- xvfb-run -a python3 tests/tray_state.py

A stand-in StatusNotifierWatcher lets the app's AppIndicator export its menu on the private bus, as
it does under a desktop's tray host, and the test reads the item a person would see:

1. Open: "Hide PickerHub".
2. Closed by the window's own close request with "Close to tray" on: the app keeps running and the
   item says "Show PickerHub". On Linux a hide is queued to GTK, and the item used to be relabelled
   from the window's visibility before the hide had landed, so it kept offering "Hide".
3. The item clicked: the window comes back and the item says "Hide PickerHub" again.
"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

ROOT = Path(__file__).resolve().parents[1]
SHOW, HIDE = "إظهار PickerHub", "إخفاء PickerHub"
WATCHER = "org.kde.StatusNotifierWatcher"
DBusGMainLoop(set_as_default=True)


class Watcher(dbus.service.Object):
    """Just enough of a tray host for AppIndicator to export its item instead of an XEmbed icon."""

    def __init__(self, bus):
        super().__init__(dbus.service.BusName(WATCHER, bus, do_not_queue=True), "/StatusNotifierWatcher")
        self.items = []

    @dbus.service.method(WATCHER, in_signature="s", out_signature="", sender_keyword="sender")
    def RegisterStatusNotifierItem(self, service, sender=None):
        path = service if service.startswith("/") else "/StatusNotifierItem"
        name = sender if service.startswith("/") else service
        self.items.append((name, path))
        self.StatusNotifierItemRegistered(f"{name}{path}")

    @dbus.service.method(WATCHER, in_signature="s", out_signature="")
    def RegisterStatusNotifierHost(self, service):
        pass

    @dbus.service.signal(WATCHER, signature="s")
    def StatusNotifierItemRegistered(self, item):
        pass

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, interface, key):
        return self.GetAll(interface)[key]

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        return {
            "RegisteredStatusNotifierItems": dbus.Array([f"{n}{p}" for n, p in self.items], signature="s"),
            "IsStatusNotifierHostRegistered": dbus.Boolean(True),
            "ProtocolVersion": dbus.Int32(0),
        }


def check(folder: Path):
    bus = dbus.SessionBus()
    watcher = Watcher(bus)
    data = folder / "PickerHub"
    data.mkdir()
    (data / "workspace.json").write_text(json.dumps({
        "version": 1, "color": "#87CEEB", "limit": 32, "theme": "dark", "history": [], "language": "ar",
        "palettes": [{"id": "test", "name": "Test", "colors": []}], "gradients": [],
        "minimizeToTray": True, "reduceMotion": True,
    }))
    # Once the window is on screen, the page asks for its own close (what the title bar's X does).
    close = """
      const close = () => window.__TAURI_INTERNALS__.invoke('plugin:window|close', { label: 'main' });
      const shown = () => document.visibilityState === 'visible' ? setTimeout(close, 1500) : setTimeout(shown, 100);
      shown();
    """
    env = dict(os.environ, PICKERHUB_DATA_DIR=str(folder), GDK_BACKEND="x11", XDG_SESSION_TYPE="x11",
               XDG_CONFIG_HOME=str(folder / "config"), XDG_CACHE_HOME=str(folder / "cache"),
               XDG_DATA_HOME=str(folder / "share"), PICKERHUB_EVAL=close)
    env.pop("WAYLAND_DISPLAY", None)
    process = subprocess.Popen([ROOT / "target/debug/pickerhub"], env=env)
    loop = GLib.MainLoop()
    steps = ["open", "closed", "clicked", "done"]
    state = {"step": 0, "error": None, "toggle": None, "clicked_at": None}
    deadline = time.monotonic() + 30

    def menu():
        name, path = watcher.items[-1]
        item = bus.get_object(name, path)
        menu_path = item.Get("org.kde.StatusNotifierItem", "Menu", dbus_interface=dbus.PROPERTIES_IFACE)
        return bus.get_object(name, menu_path)

    def toggle_label():
        _, layout = menu().GetLayout(0, -1, ["label"], dbus_interface="com.canonical.dbusmenu")
        for child in layout[2]:
            ident, props = child[0], child[1]
            label = str(props.get("label", "")).replace("_", "")
            if label in (SHOW, HIDE):
                state["toggle"] = int(ident)
                return label
        return None

    def tick():
        try:
            if time.monotonic() > deadline:
                raise AssertionError(f"timed out at step '{steps[state['step']]}'")
            if process.poll() is not None:
                raise AssertionError(f"PickerHub quit (code {process.returncode}) at step '{steps[state['step']]}'")
            if not watcher.items:
                return True
            label = toggle_label()
            step = steps[state["step"]]
            if step == "open" and label == HIDE:
                print("PASS open: the tray offers Hide PickerHub")
                state["step"] += 1
            elif step == "open" and label == SHOW and state.get("seen_show_at_start") is None:
                state["seen_show_at_start"] = time.monotonic()  # before the first frame shows the window
            elif step == "closed" and label == SHOW:
                print("PASS closed to the tray: the app runs on and the tray offers Show PickerHub")
                state["step"] += 1
                menu().Event(state["toggle"], "clicked", dbus.String("", variant_level=1), dbus.UInt32(0),
                             dbus_interface="com.canonical.dbusmenu")
                state["clicked_at"] = time.monotonic()
            elif step == "clicked" and label == HIDE:
                print("PASS clicked Show: the window is back and the tray offers Hide PickerHub")
                state["step"] += 1
                loop.quit()
                return False
            return True
        except Exception as error:  # noqa: BLE001 - reported below with the step it happened in
            state["error"] = error
            loop.quit()
            return False

    GLib.timeout_add(100, tick)
    try:
        loop.run()
    finally:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
    if state["error"]:
        raise SystemExit(f"FAIL {state['error']}")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temporary:
        check(Path(temporary))
