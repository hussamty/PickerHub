// The document follows the library's language and appearance, in the desktop app and on the phone.
import { app } from "./app.svelte";

export function followLook() {
  $effect(() => {
    const root = document.documentElement;
    root.classList.toggle("comfortable", !!app.ws?.comfortableText);
    root.lang = app.language;
    root.dir = app.language === "ar" ? "rtl" : "ltr";
    root.dataset.theme = app.theme;
    root.classList.toggle("reduce-motion", !!app.ws?.reduceMotion);
    root.classList.toggle("follow-motion", true);
    root.classList.toggle("reduce-transparency", !!app.ws?.reduceTransparency);
    root.classList.toggle("full-glass", !!app.ws?.fullGlass);
  });
}
