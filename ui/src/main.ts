import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import LensWindow from "./lens/LensWindow.svelte";
import Overlay from "./lens/Overlay.svelte";
import { trackModality } from "./lib/modality";

// One bundle, three surfaces: the workbench, the X11 lens window and the Wayland lens overlay.
const target = document.getElementById("app")!;
const view = location.hash === "#lens" ? LensWindow : location.hash === "#overlay" ? Overlay : App;
if (view !== App) document.documentElement.classList.add("surface");
else trackModality();
mount(view, { target });

// QA builds (cargo feature `qa`) load the test hooks; every Content-Security-Policy refusal from
// the first moment on is kept for their sweep.
const qa = (window as unknown as { __PICKERHUB_QA__?: boolean }).__PICKERHUB_QA__ || import.meta.env.DEV;
if (qa) {
  const violations: string[] = [];
  document.addEventListener("securitypolicyviolation", (e) =>
    violations.push(`${e.effectiveDirective} ${e.blockedURI || "inline"} ${e.sourceFile ? e.sourceFile.split("/").pop() + ":" + e.lineNumber : ""}`.trim()),
  );
  void import("./qa").then((m) => m.install(violations));
}
