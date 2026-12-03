"""Run the Tauri capture command against the private PickColor and PipeWire fixtures."""
import ctypes
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from processes import helpers, settle

ROOT = Path(__file__).resolve().parents[1]
LIVE = os.environ.get("PICKERHUB_TEST_LIVE") == "1"
RESULT = os.environ.get("PICKERHUB_PORTAL_RESULT", "0")

def click_overlay():
    x = ctypes.CDLL("libX11.so.6")
    xt = ctypes.CDLL("libXtst.so.6")
    x.XOpenDisplay.restype = ctypes.c_void_p
    display = ctypes.c_void_p(x.XOpenDisplay(None))
    assert display
    xt.XTestFakeMotionEvent(display, 0, 700, 450, 0)
    x.XSync(display, False)
    for down in (1, 0):
        xt.XTestFakeButtonEvent(display, 1, down, 0)
    x.XSync(display, False)
    x.XCloseDisplay(display)

with tempfile.TemporaryDirectory() as tmp:
    script = """(async()=>{
      try {
        await __pickerhub.setting('useWaylandScreenSharing',LIVE);
        const picked=await window.__TAURI_INTERNALS__.invoke('pick');
        __pickerhub.report(JSON.stringify({picked:picked?.hex??null}));
      } catch(e) { __pickerhub.report(JSON.stringify({error:e})); }
    })()""".replace("LIVE",json.dumps(LIVE))
    env=dict(os.environ,PICKERHUB_DATA_DIR=tmp, XDG_DATA_HOME=tmp+"/data",
             XDG_CACHE_HOME=tmp+"/cache",XDG_CONFIG_HOME=tmp+"/config",
             GDK_BACKEND="x11", XDG_SESSION_TYPE="wayland",PICKERHUB_EVAL=script)
    process=subprocess.Popen([ROOT/"target/debug/pickerhub"],env=env,stdout=subprocess.PIPE,text=True)
    started=set()
    try:
        deadline=time.monotonic()+35
        while process.poll() is None and time.monotonic()<deadline:
            started|=helpers(process.pid)
            if LIVE and '"PickerHub Magnifier"' in subprocess.check_output(["xwininfo","-root","-tree"],text=True):
                time.sleep(.3)
                click_overlay()
            time.sleep(.15)
        # WebKit's helpers inherit the app's stdout and quit a moment after it, so wait for them.
        if process.poll() is not None: settle(started)
        output=process.communicate(timeout=1)[0]
        assert process.returncode == 0 and output.strip(), (process.returncode, output)
        result=json.loads(output.strip().splitlines()[-1])
        if RESULT=="0":
            expected="#336699" if LIVE else "#3175B3"
            assert result.get("picked")==expected,result
            ws=json.loads((Path(tmp)/"PickerHub/workspace.json").read_text())
            assert ws["history"][0]==expected
        else:
            assert not result.get("picked"),result
        print("PASS", "ScreenCast" if LIVE else "PickColor",result)
    finally:
        if process.poll() is None: process.kill()
        process.wait()
        settle(started)
