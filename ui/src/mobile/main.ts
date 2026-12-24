import "../app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { bridge } from "./bridge";
import { trackModality } from "../lib/modality";
import { watchForQa } from "../surface";

trackModality();
bridge();
mount(App, { target: document.getElementById("app")! });
watchForQa();
// Tests have no camera and no file picker: they bring frames and files of their own.
if ((window as unknown as { __PICKERHUB_QA__?: boolean }).__PICKERHUB_QA__) void Promise.all([import("./viewfinder.svelte"), import("./bridge")]).then(([{ camera }, { pickWith }]) => Object.assign(window, { __phone: { camera, pickWith } }));
