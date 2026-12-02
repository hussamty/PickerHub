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

/** Typing text into a field is not navigation: the field already shows where the caret is. */
function typing(e: KeyboardEvent): boolean {
  const target = e.target as HTMLElement | null;
  const editable = !!target && (target instanceof HTMLTextAreaElement || target.isContentEditable || (target instanceof HTMLInputElement && !["checkbox", "radio", "range", "button", "submit", "color", "file"].includes(target.type)));
  return editable && e.key.length === 1 && !e.ctrlKey && !e.metaKey;
}

export function trackModality() {
  const options = { capture: true, passive: true };
  addEventListener("keydown", (e) => { if (!MODIFIERS.has(e.key) && !typing(e)) set(true); }, options);
  addEventListener("pointerdown", () => set(false), options);
}
