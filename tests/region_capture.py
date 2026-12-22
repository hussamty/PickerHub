"""Font Finder's "Capture text region", from the button to the family found, with a real pointer and
keyboard (XTEST) on Xvfb.

    cargo build -p pickerhub-app --features custom-protocol,qa
    dbus-run-session -- xvfb-run -a -s '-screen 0 1400x900x24' /usr/bin/python3 tests/region_capture.py

X11: a window shows text on the desktop; its rectangle is drawn on the still and read; another capture
is drawn with the keyboard; Escape gives up and keeps the picture on show; and the eyedropper works
right after.
Desktop portal (Wayland's way, with a private stand-in for the system's service): the whole picture
divided and cut, the file the portal wrote removed; the system's own region picker when the plain
request is refused; a refusal said in words; and a cancellation that says nothing.
"""
import ctypes
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import threading
import time

from PIL import Image, ImageDraw, ImageFont

from processes import helpers, settle

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = pathlib.Path(os.environ.get("PICKERHUB_APP", ROOT / "target/debug/pickerhub"))
TEXT, SIZE, PLACE = "Harbor lights tonight", (1400, 900), (300, 380, 780, 110)
SOLID = "#3175B3"


def desktop(path):
    page = Image.new("RGB", SIZE, "#f4ead7")
    draw = ImageDraw.Draw(page)
    face = ImageFont.truetype(str(ROOT / "src-tauri/resources/fonts/files/Montserrat[wght].ttf"), 62)
    face.set_variation_by_axes([700])
    draw.text((330, 460), TEXT, font=face, fill="#1b2a41", anchor="ls")
    draw.rectangle((1000, 700, 1300, 860), fill=SOLID)
    page.save(path)


def show(path):
    """Shows the desktop picture in a window that nobody manages, under everything else."""
    import gi

    gi.require_version("Gtk", "3.0")
    from gi.repository import Gtk

    window = Gtk.Window(type=Gtk.WindowType.POPUP)
    window.set_title("Fixture")
    window.add(Gtk.Image.new_from_file(path))
    window.move(0, 0)
    window.show_all()
    window.get_window().lower()
    Gtk.main()


def portal(folder):
    """The Screenshot portal alone: each request answers with the next line of `folder`/answers."""
    import dbus
    import dbus.service
    from dbus.mainloop.glib import DBusGMainLoop
    from gi.repository import GLib

    DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus)  # noqa: F841 held while it runs
    folder = pathlib.Path(folder)

    class Request(dbus.service.Object):
        @dbus.service.signal("org.freedesktop.portal.Request", signature="ua{sv}")
        def Response(self, code, result):
            pass

    class Portal(dbus.service.Object):
        count = 0

        @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
        def Get(self, interface, key):
            return dbus.UInt32(2, variant_level=1)

        @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="s", out_signature="a{sv}")
        def GetAll(self, interface):
            return {"version": dbus.UInt32(2, variant_level=1)}

        @dbus.service.method("org.freedesktop.host.portal.Registry", in_signature="sa{sv}", out_signature="")
        def Register(self, app, options):
            pass

        @dbus.service.method("org.freedesktop.portal.Screenshot", in_signature="sa{sv}", out_signature="o", sender_keyword="sender")
        def Screenshot(self, parent, options, sender):
            answers = (folder / "answers").read_text().split()
            answer = answers[min(self.count, len(answers) - 1)]
            self.count += 1
            with open(folder / "asked", "a") as log:
                log.write(f"{answer} interactive={bool(options.get('interactive'))}\n")
            path = "/org/freedesktop/portal/desktop/request/" + sender[1:].replace(".", "_") + "/" + options["handle_token"]
            request = Request(bus, path)
            code, result = {"cancel": (1, {}), "deny": (2, {})}.get(answer, (0, None))
            if result is None:
                shot = folder / f"Screenshot {self.count}.png"
                picture = Image.open(folder / "desktop.png")
                if answer == "region":
                    x, y, w, h = PLACE
                    picture = picture.crop((x, y, x + w, y + h))
                picture.save(shot)
                result = {"uri": dbus.String(shot.as_uri(), variant_level=1)}
            GLib.timeout_add(200, lambda: request.Response(dbus.UInt32(code), result) or request.remove_from_connection())
            return dbus.ObjectPath(path)

    Portal(bus, "/org/freedesktop/portal/desktop")
    GLib.MainLoop().run()


class Hands:
    """The pointer and the keyboard, through XTEST."""

    def __init__(self):
        self.x, self.t = ctypes.CDLL("libX11.so.6"), ctypes.CDLL("libXtst.so.6")
        self.x.XOpenDisplay.restype = ctypes.c_void_p
        self.x.XStringToKeysym.restype = ctypes.c_ulong
        self.x.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
        self.d = ctypes.c_void_p(self.x.XOpenDisplay(None))
        assert self.d

    def move(self, x, y):
        self.t.XTestFakeMotionEvent(self.d, 0, int(x), int(y), 0)
        self.x.XSync(self.d, False)
        time.sleep(0.03)

    def button(self, down):
        self.t.XTestFakeButtonEvent(self.d, 1, int(down), 0)
        self.x.XSync(self.d, False)
        time.sleep(0.03)

    def key(self, name, down=None):
        code = self.x.XKeysymToKeycode(self.d, self.x.XStringToKeysym(name.encode()))
        for state in (1, 0) if down is None else (int(down),):
            self.t.XTestFakeKeyEvent(self.d, code, state, 0)
        self.x.XSync(self.d, False)
        time.sleep(0.01)

    def drag(self, x, y, w, h):
        self.move(x, y)
        self.button(True)
        for i in range(1, 6):
            self.move(x + w * i / 5, y + h * i / 5)
        self.button(False)


def covering():
    """Whether a window of the app covers the display: the still a region is drawn on."""
    tree = subprocess.check_output(["xwininfo", "-root", "-tree"], text=True)
    return any('"PickerHub"' in line and "1400x900+0+0" in line for line in tree.splitlines())


def wait(test, what, seconds=25):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if test():
            return
        time.sleep(0.1)
    raise AssertionError("timed out waiting for " + what)


COMMON = """
const h = __pickerhub, { fonts } = h, invoke = window.__TAURI_INTERNALS__.invoke;
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const until = async (f, what) => { for (let i = 0; i < 800; i++) { try { if (f()) return; } catch {} await pause(40); } throw new Error("timed out waiting for " + what); };
const capture = async () => { [...document.querySelectorAll("button")].find((b) => b.textContent.includes("Capture text region")).click(); await until(() => fonts.opening, "the capture"); await until(() => !fonts.opening, "its end"); };
const settled = () => until(() => fonts.active && !fonts.active.busy && fonts.active.answer, "the reading");
const seen = () => ({ size: [fonts.source?.width, fonts.source?.height], text: fonts.active?.answer?.transcription.text, family: fonts.active?.answer?.runs[0]?.candidates[0]?.family });
const out = [];
"""


def drive(script, hands, session, folder):
    """Runs the app with `script`, and `hands` beside it; answers with what the script reported."""
    env = dict(os.environ, PICKERHUB_DATA_DIR=folder, XDG_DATA_HOME=folder + "/share", XDG_CACHE_HOME=folder + "/cache", XDG_CONFIG_HOME=folder + "/config",
               GDK_BACKEND="x11", XDG_SESSION_TYPE=session, PICKERHUB_EVAL="(async () => {" + COMMON + "try { await h.language('en'); h.page(8); await until(() => fonts.library && !fonts.indexing, 'the fonts');" + script + "h.report(JSON.stringify(out)); } catch (e) { h.report(JSON.stringify({ error: String(e.message ?? JSON.stringify(e)), out })); } })()")
    env.pop("WAYLAND_DISPLAY", None)
    app = subprocess.Popen([APP], env=env, stdout=subprocess.PIPE, text=True)
    trouble = []

    def work():
        try:
            hands()
        except Exception as e:  # reported below, after the app is gone
            trouble.append(e)

    worker = threading.Thread(target=work, daemon=True)
    worker.start()
    started = set()
    try:
        end = time.monotonic() + 100
        while app.poll() is None and time.monotonic() < end and not trouble:
            started |= helpers(app.pid)
            time.sleep(0.2)
        if app.poll() is None:
            raise AssertionError(trouble or "the app did not finish")
        settle(started)
        text = app.communicate(timeout=5)[0].strip().splitlines()
        result = json.loads(text[-1])
        assert isinstance(result, list), result
        return result
    finally:
        if app.poll() is None:
            app.kill()
        app.wait()
        settle(started)


def on_x11(folder):
    hands = Hands()

    def work():
        wait(covering, "the still for the pointer")
        time.sleep(0.8)
        hands.drag(*PLACE)
        wait(lambda: not covering(), "it to close")
        # Again with the keyboard: the first arrow shows a box in the middle, 40% by 10%.
        wait(covering, "the still for the keyboard")
        time.sleep(0.8)
        hands.move(700, 200)
        hands.key("Right")
        hands.key("Control_L", True)
        for _ in range(8):
            hands.key("Left")
        hands.key("Shift_L", True)
        for _ in range(9):
            hands.key("Right")
        hands.key("Shift_L", False)
        hands.key("Control_L", False)
        hands.key("Return")
        wait(lambda: not covering(), "it to close")
        wait(covering, "the still to give up")
        time.sleep(0.8)
        hands.key("Escape")
        wait(lambda: not covering(), "it to close")
        time.sleep(1.5)
        for _ in range(60):  # the eyedropper, once it is up
            hands.move(1150, 780)
            hands.button(True)
            hands.button(False)
            time.sleep(0.4)

    result = drive("""
      await capture(); await settled(); out.push(seen());
      await capture(); await settled(); out.push(seen());
      const before = fonts.source.id; await capture(); out.push({ kept: fonts.source.id === before, refused: fonts.refused });
      const left = (await invoke("plugin:window|get_all_windows").catch(() => [])).filter?.((w) => String(w).startsWith("region")).length ?? 0; out.push(left);
      out.push((await invoke("pick"))?.hex ?? null);
    """, work, "x11", folder)
    pointer, keyboard, escaped, left, picked = result
    assert pointer == {"size": [PLACE[2], PLACE[3]], "text": TEXT, "family": "Montserrat"}, pointer
    print("ok   X11: the rectangle drawn is the picture read, and its family is found")
    assert keyboard["text"] == TEXT and keyboard["family"] == "Montserrat", keyboard
    print("ok   X11: the same with the keyboard alone")
    assert escaped == {"kept": True, "refused": None} and left == 0, (escaped, left)
    print("ok   X11: Escape keeps the picture on show and leaves no window")
    assert picked == SOLID, picked
    print("ok   X11: the eyedropper works right after")


def through_portal(folder):
    hands = Hands()

    def work():
        wait(covering, "the still")
        time.sleep(0.8)
        hands.drag(*PLACE)

    base = pathlib.Path(folder)
    # Whole desktop; then refused, so the system's picker gives a region; refused twice; cancelled.
    (base / "answers").write_text("whole deny region deny deny cancel")
    result = drive("""
      await capture(); await settled(); out.push(seen());
      await capture(); await settled(); out.push(seen());
      const before = fonts.source.id;
      await capture(); out.push({ kept: fonts.source.id === before, code: fonts.refused?.code, said: !!document.querySelector("[role=alert]") });
      await capture(); out.push({ kept: fonts.source.id === before, refused: fonts.refused });
    """, work, "wayland", folder)
    whole, region, denied, cancelled = result
    want = {"size": [PLACE[2], PLACE[3]], "text": TEXT, "family": "Montserrat"}
    assert whole == want, whole
    print("ok   Portal: one picture of the desktop, cut where it was drawn")
    assert region == want, region
    print("ok   Portal: the system's own region picker when the plain request is refused")
    assert denied == {"kept": True, "code": "region_denied", "said": True}, denied
    print("ok   Portal: a refusal is said in words")
    assert cancelled == {"kept": True, "refused": None}, cancelled
    print("ok   Portal: a cancellation changes nothing")
    asked = (base / "asked").read_text().splitlines()
    assert [a.endswith("True") for a in asked] == [False, False, True, False, True, False], asked
    assert not list(base.glob("Screenshot*.png")), "the portal's file was left behind"
    print("ok   Portal: the files it wrote are gone")


def main():
    if sys.argv[1:2] == ["--show"]:
        return show(sys.argv[2])
    if sys.argv[1:2] == ["--portal"]:
        return portal(sys.argv[2])
    if not APP.exists():
        sys.exit(f"build it first: {APP}")
    beside = {k: v for k, v in dict(os.environ, GDK_BACKEND="x11").items() if k != "WAYLAND_DISPLAY"}
    with tempfile.TemporaryDirectory() as tmp:
        folders = {name: pathlib.Path(tmp) / name for name in ("portal", "x11")}
        for folder in folders.values():
            folder.mkdir()
            desktop(folder / "desktop.png")
        # The stand-in keeps the portal's name throughout, so the system's own is never started.
        side = [subprocess.Popen([sys.executable, __file__, "--portal", str(folders["portal"])], env=beside)]
        try:
            subprocess.run(["gdbus", "wait", "--session", "--timeout", "8", "org.freedesktop.portal.Desktop"], check=True)
            through_portal(str(folders["portal"]))
            side.append(subprocess.Popen([sys.executable, __file__, "--show", str(folders["x11"] / "desktop.png")], env=beside))
            time.sleep(1.5)
            on_x11(str(folders["x11"]))
        finally:
            for helper in side:
                helper.kill()
                helper.wait()


if __name__ == "__main__":
    main()
