"""The weekly palettes in the real app, against a server on this computer: the offer, yes, no, a file that
was touched, and being offline. It needs a build with the test key:

    npm --prefix ui run build
    PICKERHUB_PALETTES_PUBKEY=<tests/fixtures/weekly/test.pub> \\
        cargo build -p pickerhub-app --features custom-protocol,qa,weekly
    python3 tests/weekly_palettes.py
"""
import http.server, json, os, pathlib, shutil, tempfile, threading

from daily_palette import HEAD, TAIL, report

FIXTURES = pathlib.Path(__file__).resolve().parent / "fixtures/weekly"
seen: list[tuple[str, dict]] = []
touched = False


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        seen.append((self.path, dict(self.headers)))
        body = (FIXTURES / self.path.strip("/")).read_bytes()
        if touched and self.path.endswith(".json"):
            body = body.replace(b"Test harbor light", b"Test harbor night")
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


OFFER = HEAD + r"""
    const later = async () => (await invoke("collection", { today: "2030-01-01" })).palettes.length;
    app.page = 6;
    await until(() => $(".offer"), "the offer");
    check("Nothing is there before the answer", (await later()) === 120);
    button("Yes, get them").click();
    await until(() => app.ws.weeklyPalettes === "on" && !$(".offer"), "the answer");
    for (let i = 0; i < 100 && (await later()) !== 127; i++) await wait(50);
    const there = await invoke("collection", { today: "2030-01-01" });
    check("Yes brings the new palettes", there.palettes.length === 127 && there.palettes[0].edition === "weekly" && there.editions[0].id === "weekly", there.palettes.length);
    const early = await invoke("collection", { today: "2027-05-04" });
    check("A palette waits for its own day", early.palettes.length === 122, early.palettes.length);
    const days = await invoke("palette_days", { from: "2027-05-03", count: 7 });
    check("Each is the palette of its day", days.every((id) => id.startsWith("test-")), days);
""" + TAIL

AGAIN = HEAD + r"""
    const later = async () => (await invoke("collection", { today: "2030-01-01" })).palettes.length;
    check("The last good file is there after a restart", (await later()) === 127, await later());
    const answer = await invoke("weekly_check", { now: true });
    check("A touched file changes nothing", answer.fresh === false && answer.why.includes("signature") && (await later()) === 127, answer);
    app.page = 6; await until(() => $(".studio"));
    check("The offer is made once", !$(".offer"));
    app.settingsOpen = true;
    await until(() => $("#settings-tab-daily")); $("#settings-tab-daily").click();
    await until(() => $$("#settings-panel [role=switch]").length === 2);
    $$("#settings-panel [role=switch]")[1].click();
    await until(() => app.ws.weeklyPalettes === "off");
    check("Turning it off in Settings puts them away", (await later()) === 120, await later());
    const count = await invoke("weekly_check", { now: true });
    check("and asks for nothing more", count.fresh === false && count.why === undefined, count);
""" + TAIL

OFFLINE = HEAD + r"""
    app.page = 6; await until(() => $(".studio"));
    const answer = await invoke("weekly_check", { now: true });
    const there = await invoke("collection", { today: "2030-01-01" });
    check("Offline, everything works from what is there", answer.fresh === false && !!answer.why && $$(".toast").length === 0 && there.palettes.length === 127, answer);
""" + TAIL

if __name__ == "__main__":
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    os.environ["PICKERHUB_WEEKLY_URL"] = f"http://127.0.0.1:{server.server_port}/weekly.json"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        root = pathlib.Path(tmp)
        report("offer", OFFER, root)
        assert [path for path, _ in seen] == ["/weekly.json", "/weekly.json.sig"], seen
        for _, headers in seen:
            sent = {k.lower(): v for k, v in headers.items()}
            assert set(sent) <= {"host", "accept", "user-agent"} and sent["user-agent"] == "PickerHub", sent
        print("PASS offer: two plain requests that say nothing about the user")
        touched = True
        report("again", AGAIN, root)
        assert len(seen) == 4, seen
        # The same library, with the palettes on, and nobody to answer.
        offline = root / "offline"
        shutil.copytree(root / "PickerHub", offline / "PickerHub")
        server.shutdown()
        server.server_close()
        library = offline / "PickerHub/workspace.json"
        saved = json.loads(library.read_text())
        saved["weeklyPalettes"] = "on"
        library.write_text(json.dumps(saved, ensure_ascii=False))
        report("offline", OFFLINE, offline)
