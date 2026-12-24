// Undo steps for what a page edits before it reaches the library. Called while the page is set up,
// it follows `read()`, and answers Ctrl+Z and the title bar for as long as the page is on show.
import { app, type PageSteps } from "./app.svelte";
import { Steps } from "./steps.svelte";

/** `start` is where the first step goes back to, when the page opens on work already under way. */
export function pageSteps<T>(read: () => T, apply: (state: T) => void, start: T = read()): Steps {
  const steps = new Steps(JSON.stringify(start));
  const show = (state: string | null) => state !== null && apply(JSON.parse(state) as T);
  const own: PageSteps = {
    get canUndo() {
      return steps.canUndo;
    },
    get canRedo() {
      return steps.canRedo;
    },
    undo: () => show(steps.undo()),
    redo: () => show(steps.redo()),
  };
  $effect(() => steps.change(JSON.stringify(read())));
  // A drag anywhere, in the page or in a popover over it, is one step.
  $effect(() => {
    app.pageSteps = own;
    const hold = () => steps.hold(),
      release = () => steps.release();
    addEventListener("pointerdown", hold, true);
    addEventListener("pointerup", release, true);
    addEventListener("pointercancel", release, true);
    return () => {
      if (app.pageSteps === own) app.pageSteps = null;
      steps.close();
      removeEventListener("pointerdown", hold, true);
      removeEventListener("pointerup", release, true);
      removeEventListener("pointercancel", release, true);
    };
  });
  return steps;
}
