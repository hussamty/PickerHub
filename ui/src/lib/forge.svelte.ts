// Theme Forge's interface state: the theme on show, its mode and inspector, and the image being
// turned into a theme. The themes themselves live in the library (app.ws.themes), owned by Rust.
import { tick } from "svelte";
import type { ImageResult } from "./types";
import { MODES, Ticket, type Mode } from "./forge";
import { usingKeyboard } from "./modality";

/** The inspector beside the preview: roles, contrast, changes. */
export const PANELS = ["الأدوار", "التباين", "التغييرات"] as const;

export interface Draft {
  result: ImageResult;
  /** One flag per extracted color: off leaves it out of the theme. */
  kept: boolean[];
  name: string;
}

class Forge {
  /** The theme on show; empty for the start screen. */
  themeId = $state("");
  mode = $state<Mode>("light");
  panel = $state(0);
  /** The role open in the roles inspector. */
  role = $state("primary");
  /** The pair open in the repair inspector. */
  pair = $state("");
  /** An image read and waiting for "Generate theme". */
  draft = $state<Draft | null>(null);
  /** An image is being read. */
  busy = $state(false);
  /** The latest extraction; an answer to an older one is dropped. */
  readonly extraction = new Ticket();
  /** An image dropped anywhere in the window while Theme Forge is open (components/DropImage). */
  pending = $state<File | null>(null);

  /** Drops the image being read, if any, and the one waiting to become a theme. */
  discard() {
    this.extraction.cancel();
    this.busy = false;
    // The preview is always the page's own (a copy, when the colors came from Image analysis).
    if (this.draft) URL.revokeObjectURL(this.draft.result.preview);
    this.draft = null;
  }
  session() {
    return { theme: this.themeId, mode: this.mode, panel: this.panel };
  }
  restore(saved: unknown) {
    if (!saved || typeof saved !== "object") return;
    const s = saved as Record<string, unknown>;
    if (typeof s.theme === "string" && /^[0-9a-z-]{0,64}$/i.test(s.theme)) this.themeId = s.theme;
    if (MODES.includes(s.mode as Mode)) this.mode = s.mode as Mode;
    if (typeof s.panel === "number" && Number.isInteger(s.panel) && s.panel >= 0 && s.panel < PANELS.length) this.panel = s.panel;
  }
}
export const forge = new Forge();

/** Moves focus to `selector` once the interface has updated, when the control that had it went away
 *  with the change (an applied repair, a reverted change, another panel or view), so focus is not
 *  left on the page itself. The view scrolls to it only for keyboard users. */
export async function refocus(selector: string) {
  await tick();
  const active = document.activeElement;
  if (active && active !== document.body) return;
  document.querySelector<HTMLElement>(selector)?.focus({ preventScroll: !usingKeyboard() });
}
