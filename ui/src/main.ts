import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { trackModality } from "./lib/modality";
import { watchForQa } from "./surface";

// The workbench. The eyedropper's windows have a page of their own (lens.html, src/lens.ts), so a
// pick loads only the lens, not the seven tools.
trackModality();
mount(App, { target: document.getElementById("app")! });
watchForQa();
