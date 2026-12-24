// Which input the person is using: focus rings follow the keyboard and only the keyboard.
//
// A key that moves focus or acts on it turns the rings on (html.keyboard); pressing a mouse, pen or
// finger turns them off. The browser's own :focus-visible is not enough on its own: WebKit also marks
// focus moved by a script as :focus-visible after a click, so a sheet handing focus back to the
// button that opened it left a ring on that button (Settings in the side menu) while another tool
// was current. Every ring in app.css and the components is drawn under html.keyboard.

let keyboard = false;

/** Whether the last input that moved focus was the keyboard. */
export function usingKeyboard(): boolean {
  return keyboard;
}

function set(on: boolean) {
  if (keyboard === on) return;
  keyboard = on;
  document.documentElement.classList.toggle("keyboard", on);
}

const MODIFIERS = new Set(["Shift", "Control", "Alt", "AltGraph", "Meta", "CapsLock", "Fn", "OS"]);

/** Whether a control holds text being edited, as a slider or a checkbox does not. */
export function editsText(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target instanceof HTMLInputElement) return !["checkbox", "radio", "range", "button", "submit", "color", "file"].includes(target.type);
  return target instanceof HTMLTextAreaElement || target.isContentEditable;
}
/** Typing text into a field is not navigation: the field already shows where the caret is. */
function typing(e: KeyboardEvent): boolean {
  return editsText(e.target) && e.key.length === 1 && !e.ctrlKey && !e.metaKey;
}

/** Larger controls (html.touch, app.css) where a finger does the pointing: from the start when that is the main
 *  pointer, and from the first touch on a laptop whose screen takes one. */
function trackTouch(options: AddEventListenerOptions) {
  const grow = () => document.documentElement.classList.add("touch");
  if (matchMedia("(pointer: coarse)").matches) grow();
  addEventListener("pointerdown", (e) => { if (e.pointerType === "touch") grow(); }, options);
}

export function trackModality() {
  const options = { capture: true, passive: true };
  trackTouch(options);
  addEventListener("keydown", (e) => { if (!MODIFIERS.has(e.key) && !typing(e)) set(true); }, options);
  addEventListener("pointerdown", () => set(false), options);
}
