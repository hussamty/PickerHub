// A sheet that stands on the bottom edge of a phone's screen: a finger pulls it down by its top and lets go to close it.
import { app } from "./app.svelte";

/** How far it has to be pulled, or how fast, for letting go to close it. */
const FAR = 110;
const FAST = 0.55;

/** On the part that is pulled; the sheet is the nearest element around it marked `data-rises`. */
export function pull(grip: HTMLElement, close: () => void) {
  if (!app.phone) return;
  const sheet = grip.closest<HTMLElement>("[data-rises]")!;
  let id = -1, from = 0, began = 0, down = 0;
  const start = (e: PointerEvent) => {
    if (id !== -1 || e.button !== 0) return;
    id = e.pointerId;
    from = e.clientY;
    began = e.timeStamp;
    down = 0;
  };
  const move = (e: PointerEvent) => {
    if (e.pointerId !== id) return;
    // A press on the close button is not a pull until the finger has clearly moved.
    if (!down && e.clientY - from < 8) return;
    if (!down) grip.setPointerCapture(id);
    down = Math.max(0.1, e.clientY - from);
    sheet.style.transition = "none";
    sheet.style.translate = `0 ${down}px`;
  };
  const end = (e: PointerEvent) => {
    if (e.pointerId !== id) return;
    id = -1;
    if (!down) return;
    const fast = down > 24 && down / Math.max(1, e.timeStamp - began) > FAST;
    if (e.type === "pointerup" && (down > Math.min(FAR, sheet.offsetHeight / 3) || fast)) return close();
    sheet.style.transition = app.motion ? "translate 200ms cubic-bezier(0.22, 1, 0.36, 1)" : "";
    sheet.style.translate = "";
  };
  grip.style.touchAction = "none";
  grip.addEventListener("pointerdown", start);
  grip.addEventListener("pointermove", move);
  grip.addEventListener("pointerup", end);
  grip.addEventListener("pointercancel", end);
}
