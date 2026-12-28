"""The walk of small_window.py on an emulator or a phone, in the web view the app really runs in there. Android's is
Chromium and the one of the desktop tests is WebKit, and they don't agree on everything: a card that is a button was
once as wide as its longest name, on Android alone.

    cd mobile && ANDROID_HOME=... NDK_HOME=... ../ui/node_modules/.bin/tauri android build --debug --apk --target x86_64 --features qa --ci
    adb install -r mobile/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
    python3 tests/phone_walk.py [ar] [en]      one device attached, or its name in ANDROID_SERIAL; a phone takes --target aarch64

The walk adds palettes, themes and a project of its own to the library it finds: use a device that has none of yours.
Needs adb (from ANDROID_HOME, or on the path) and Node 22.
"""
import json
import os
import shutil
import subprocess
import sys
import time

from small_window import walk

APP = "org.pickerhub.companion"
ADB = shutil.which("adb", path=os.path.expandvars("$ANDROID_HOME/platform-tools") + os.pathsep + os.environ["PATH"])
# Evaluates what comes in on the page behind the given port, and prints its answer.
ASK = """
const page = (await (await fetch(`http://127.0.0.1:${process.argv[1]}/json`)).json()).find((p) => p.type === "page");
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((open, fail) => { socket.onopen = open; socket.onerror = fail; });
let expression = ""; for await (const part of process.stdin) expression += part;
socket.onmessage = ({ data }) => {
  const { result } = JSON.parse(data);
  console.log(result.exceptionDetails?.exception?.description ?? result.result.value);
  socket.close();
};
socket.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } }));
"""


def adb(*args: str) -> str:
    return subprocess.run([ADB, *args], capture_output=True, text=True, check=True, timeout=60).stdout.strip()


def ask(port: str, expression: str) -> str:
    done = subprocess.run(["node", "--input-type=module", "-e", ASK, port], input=expression, capture_output=True, text=True, timeout=170)
    assert done.returncode == 0, done.stderr[-600:]
    return done.stdout.strip()


if __name__ == "__main__":
    adb("shell", "pm", "grant", APP, "android.permission.CAMERA")
    adb("shell", "am", "start", "-W", "-n", f"{APP}/.MainActivity")
    port = adb("forward", "tcp:0", f"localabstract:webview_devtools_remote_{adb('shell', 'pidof', APP)}")
    try:
        # The page is up a moment after its activity, and the library a moment after the page.
        for _ in range(20):
            time.sleep(1)
            try:
                if ask(port, "String(!!window.__pickerhub?.app?.ws)") == "true":
                    break
            except AssertionError:
                pass
        else:
            sys.exit("No page with test hooks to ask: is this a debug build with --features qa?")
        width = int(ask(port, "String(innerWidth)"))
        engine = ask(port, "navigator.userAgent.match(/Chrome.(\\d+)/)[1]")
        bad = 0
        for language in sys.argv[1:] or ["ar", "en"]:
            answer = ask(port, walk(language, width))
            found = json.loads(answer) if answer.startswith("{") else {"ERROR": answer}
            for where, what in found.items():
                print(f"FAIL {where}: {json.dumps(what, ensure_ascii=False)}")
            bad += len(found)
            if not found:
                print(f"PASS {language}: in Android's web view {engine}, {width} px wide, everything is inside the window, whole, and large enough for a finger")
        sys.exit(bool(bad))
    finally:
        adb("forward", "--remove", f"tcp:{port}")
