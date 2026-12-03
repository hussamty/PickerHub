import "./app.css";
import { mount } from "svelte";
import LensWindow from "./lens/LensWindow.svelte";
import Overlay from "./lens/Overlay.svelte";
import { watchForQa } from "./surface";

// The eyedropper's windows: the lens window (X11 and Windows) and the lens overlay (Wayland).
document.documentElement.classList.add("surface");
mount(location.hash === "#overlay" ? Overlay : LensWindow, { target: document.getElementById("app")! });
watchForQa();
