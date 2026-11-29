"""Fault-inject a save failure only inside a disposable library and recover through Tauri."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from ui_tauri import APP, FIXTURE

SCRIPT = """
(async()=>{
  const app=__pickerhub.app;
  const success=await app.edit([{op:"setColor",hex:"#112233"}]);
  window.__TAURI_INTERNALS__.invoke("plugin:window|close",{label:"main"});
  await new Promise(r=>setTimeout(r,450));
  const report={success,visible:!!document.querySelector(".recovery"),unchanged:app.ws.color!=="#112233"};
  for(let i=0;i<60 && app.saveFailure;i++){
    await new Promise(r=>setTimeout(r,200));
    await app.recoverSave();
  }
  report.recovered=app.ws.color==="#112233" && !app.saveFailure;
  __pickerhub.report(JSON.stringify(report));
})();
"""

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        folder = root / "PickerHub"
        folder.mkdir()
        shutil.copy(FIXTURE, folder / "workspace.json")
        env = dict(os.environ, PICKERHUB_DATA_DIR=tmp, PICKERHUB_EVAL=SCRIPT,
                   XDG_DATA_HOME=tmp+"/data", XDG_CONFIG_HOME=tmp+"/config",
                   XDG_CACHE_HOME=tmp+"/cache", XDG_SESSION_TYPE="x11", GDK_BACKEND="x11")
        env.pop("WAYLAND_DISPLAY", None)
        process = subprocess.Popen(["dbus-run-session","--",APP], env=env, stdout=subprocess.PIPE,text=True)
        try:
            until = time.monotonic()+15
            while not (folder/"workspace.v1-backup.json").exists():
                if time.monotonic()>until: raise RuntimeError("Workbench did not open")
                time.sleep(.05)
            # A directory at the destination prevents atomic replacement, including under root.
            file=folder/"workspace.json"
            file.rename(folder/"original.json")
            file.mkdir()
            time.sleep(5)
            file.rmdir()
            (folder/"original.json").rename(file)
            out=process.communicate(timeout=22)[0]
            report=json.loads(out.strip().splitlines()[-1])
            assert report==dict(success=False,visible=True,unchanged=True,recovered=True),report
            assert json.loads(file.read_text())["color"]=="#112233"
            print("PASS rejected write, persistent recovery controls, close prevention, retry and disk contents")
        finally:
            if process.poll() is None: process.kill()
            process.wait()
