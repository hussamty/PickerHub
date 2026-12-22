import "./app.css";
import { mount } from "svelte";
import LensWindow from "./lens/LensWindow.svelte";
import Overlay from "./lens/Overlay.svelte";
import Region from "./lens/Region.svelte";
import { watchForQa } from "./surface";

// The eyedropper's windows: the lens window (X11 and Windows), the lens overlay (Wayland), and
// the surface a text region is drawn on.
document.documentElement.classList.add("surface");
const page = location.hash.startsWith("#region") ? Region : location.hash === "#overlay" ? Overlay : LensWindow;
mount(page, { target: document.getElementById("app")! });
watchForQa();
