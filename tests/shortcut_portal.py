"""Two Wayland shortcut activations, including the focus handoff after each portal pick."""
import ctypes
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
COLORS = ("#3175B3", "#C24A68")
DBusGMainLoop(set_as_default=True)


class Request(dbus.service.Object):
    @dbus.service.signal("org.freedesktop.portal.Request", signature="ua{sv}")
    def Response(self, code, values):
        pass

    @dbus.service.method("org.freedesktop.portal.Request", in_signature="", out_signature="")
    def Close(self):
        pass


class Portal(dbus.service.Object):
    def __init__(self, bus, take_focus):
        super().__init__(bus, "/org/freedesktop/portal/desktop")
        self.take_focus = take_focus
        self.binds = self.activations = self.picks = self.responses = 0
        self.session = None

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
    def Get(self, interface, key):
        if key == "version":
            return dbus.UInt32(5 if interface.endswith("ScreenCast") else 2, variant_level=1)
        raise dbus.exceptions.DBusException("unknown property")

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        return {"version": self.Get(interface, "version")}

    @dbus.service.method("org.freedesktop.host.portal.Registry", in_signature="sa{sv}", out_signature="")
    def Register(self, appid, options):
        assert appid == "pickerhub"

    def respond(self, sender, options, values, after=None):
        path = "/org/freedesktop/portal/desktop/request/" + sender[1:].replace(".", "_") + "/" + options["handle_token"]
        request = Request(self.connection, path)

        def send():
            request.Response(dbus.UInt32(0), values)
            request.remove_from_connection()
            if after is not None:
                after()
            return GLib.SOURCE_REMOVE

        # ashpd subscribes to this request path before calling the portal method.
        GLib.idle_add(send)
        return dbus.ObjectPath(path)

    @dbus.service.method("org.freedesktop.portal.GlobalShortcuts", in_signature="a{sv}", out_signature="o", sender_keyword="sender")
    def CreateSession(self, options, sender):
        self.session = "/org/freedesktop/portal/desktop/session/" + sender[1:].replace(".", "_") + "/" + options["session_handle_token"]
        return self.respond(sender, options, {"session_handle": dbus.String(self.session)})

    @dbus.service.method("org.freedesktop.portal.GlobalShortcuts", in_signature="oa(sa{sv})sa{sv}", out_signature="o", sender_keyword="sender")
    def BindShortcuts(self, session, shortcuts, parent, options, sender):
        assert session == self.session and shortcuts[0][0] == "pick"
        self.binds += 1
        properties = dbus.Dictionary({"description": "Pick color", "trigger_description": "Ctrl+Shift+P"}, signature="sv")
        shortcuts = dbus.Array([dbus.Struct(("pick", properties), signature="sa{sv}")], signature="(sa{sv})")
        # Exercise activation immediately upon binding, even on a busy client.
        return self.respond(sender, options, {"shortcuts": shortcuts}, self.activate)

    @dbus.service.signal("org.freedesktop.portal.GlobalShortcuts", signature="osta{sv}")
    def Activated(self, session, shortcut, timestamp, options):
        pass

    def activate(self):
        self.activations += 1
        self.Activated(self.session, "pick", self.activations, {})

    @dbus.service.method("org.freedesktop.portal.Screenshot", in_signature="sa{sv}", out_signature="o", sender_keyword="sender")
    def PickColor(self, parent, options, sender):
        self.picks += 1
        rgb = bytes.fromhex(COLORS[self.picks - 1][1:])
        self.take_focus()
        color = dbus.Struct(tuple(channel / 255 for channel in rgb), signature="ddd", variant_level=1)

        def sent():
            self.responses += 1

        return self.respond(sender, options, {"color": color}, sent)


def check_shortcut(folder, display, x11):
    # The simulated picker takes focus on the isolated Xvfb display, so each
    # shortcut has to restore the workbench while the main thread handles FocusIn.
    x11.XDefaultRootWindow.restype = ctypes.c_ulong
    root = x11.XDefaultRootWindow(display)

    def take_focus():
        x11.XSetInputFocus(display, ctypes.c_ulong(root), 0, 0)
        x11.XSync(display, False)

    def focused():
        window, revert = ctypes.c_ulong(), ctypes.c_int()
        x11.XGetInputFocus(display, ctypes.byref(window), ctypes.byref(revert))
        return window.value

    bus = dbus.SessionBus()
    name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus, do_not_queue=True)
    portal = Portal(name, take_focus)
    data = folder / "PickerHub"
    data.mkdir()
    workspace = data / "workspace.json"
    workspace.write_text(json.dumps({
        "version": 1, "color": "#87CEEB", "limit": 32, "theme": "dark", "history": [],
        "palettes": [{"id": "test", "name": "Test", "colors": []}], "gradients": [],
        "globalShortcut": True, "diagnosticsEnabled": True,
    }))
    env = dict(os.environ, PICKERHUB_DATA_DIR=str(folder), GDK_BACKEND="x11",
               XDG_DATA_HOME=str(folder), XDG_CONFIG_HOME=str(folder / "config"),
               XDG_CACHE_HOME=str(folder / "cache"), XDG_SESSION_TYPE="wayland", WAYLAND_DISPLAY="")
    process = subprocess.Popen([ROOT / "target/debug/pickerhub"], env=env)
    loop = GLib.MainLoop()
    committed = 0
    failure = None
    progress = None
    deadline = time.monotonic()

    def tick():
        nonlocal committed, failure, deadline, progress
        try:
            assert process.poll() is None, f"PickerHub exited with {process.returncode}"
            assert portal.binds <= 1 and portal.picks <= portal.activations <= len(COLORS)
            stage = (portal.binds, portal.activations, portal.picks, portal.responses, committed)
            if stage != progress:
                progress = stage
                deadline = time.monotonic() + 20
            if time.monotonic() >= deadline:
                raise TimeoutError("waiting for shortcut completion")
            if portal.responses == committed + 1:
                state = json.loads(workspace.read_text())
                expected = list(reversed(COLORS[:portal.responses]))
                window = focused()
                if state["history"] == expected and state["color"] == expected[0] and window not in (0, 1, root):
                    owner = subprocess.check_output(["xprop", "-id", hex(window), "_NET_WM_PID"], text=True)
                    if owner.strip().split()[-1] != str(process.pid):
                        return GLib.SOURCE_CONTINUE
                    committed += 1
                    if committed == len(COLORS):
                        loop.quit()
                        return GLib.SOURCE_REMOVE
                    portal.activate()
        except Exception as error:
            # PyGObject otherwise prints callback exceptions and drops the source.
            failure = error
            loop.quit()
            return GLib.SOURCE_REMOVE
        return GLib.SOURCE_CONTINUE

    GLib.timeout_add(50, tick)
    try:
        loop.run()
        if failure:
            state = json.loads(workspace.read_text())
            diagnostics = data / "diagnostics.jsonl"
            raise AssertionError(
                f"binds={portal.binds}, activations={portal.activations}, picks={portal.picks}, "
                f"responses={portal.responses}, commits={committed}, focus={focused():#x}, "
                f"color={state['color']}, history={state['history']}\n"
                + (diagnostics.read_text() if diagnostics.exists() else "")
            ) from failure
    finally:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


if __name__ == "__main__":
    x11 = ctypes.CDLL("libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    display = ctypes.c_void_p(x11.XOpenDisplay(None))
    assert display, "Run under Xvfb"
    try:
        with tempfile.TemporaryDirectory() as temporary:
            check_shortcut(Path(temporary), display, x11)
    finally:
        x11.XCloseDisplay(display)
    print("PASS: one binding, two portal responses, focus restored and both distinct colors saved in order")
