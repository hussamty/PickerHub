// Theme Forge's interface state: the theme on show, its mode and inspector, and the image being
// turned into a theme. The themes themselves live in the library (app.ws.themes), owned by Rust.
import { tick } from "svelte";
import type { ImageResult } from "./types";
import { MODES, Ticket, type Mode } from "./forge";
import { usingKeyboard } from "./modality";

/** The editor panels: roles, contrast, changes, fonts. */
export const PANELS = ["الألوان", "التباين", "التغييرات", "الخطوط"] as const;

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
  /** That role's editor is open over the list, as it is in a narrow window. */
  editing = $state(false);
  /** The role under the pointer or keyboard focus in the roles list: the preview rings the places
   *  that use it. Empty when none is. */
  spot = $state("");
  /** The pair open in the repair inspector. */
  pair = $state("");
  /** Whether the open pair's details show beneath its row in the matrix. */
  details = $state(true);
  /** The matrix shows every pair, or only those below target in either mode. */
  failingOnly = $state(false);
  /** An image read and waiting for "Generate theme". */
  draft = $state<Draft | null>(null);
  /** An image is being read. */
  busy = $state(false);
  /** The latest extraction; an answer to an older one is dropped. */
  readonly extraction = new Ticket();
  /** An image dropped anywhere in the window while Theme Forge is open (components/DropImage). */
  pending = $state<File | null>(null);
  /** How the interactive preview is shown: its screen, one mode or both, its width, a color-vision
   *  simulation (an index into VISIONS) and the samples' language (empty: the interface's). Kept
   *  while the app runs, so the preview comes back as it was left. */
  view = $state({ scene: 0, compare: false, width: 0, vision: 0, language: "" });

  /** Shows a theme from its beginning: its roles, in the mode its colors are nearest to. */
  open(id: string, natural: string | undefined) {
    this.themeId = id;
    this.panel = 0;
    this.role = "primary";
    this.pair = "";
    this.failingOnly = false;
    this.details = true;
    this.mode = natural === "dark" ? "dark" : "light";
  }
  /** Opens a pair's details in the matrix, in one mode: the editor follows that mode. */
  inspect(pair: string, mode: string) {
    this.pair = pair;
    this.mode = mode === "dark" ? "dark" : "light";
    this.details = true;
  }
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

/** Brings the open pair's row in the contrast matrix, with its details beneath it, into view. When
 *  they are not already in view, the inspector's panel scrolls (and only it, never the page) until
 *  the row sits at its top, with as much of its details as fit beneath it. */
export async function reveal() {
  await tick();
  const row = document.querySelector<HTMLElement>(".matrix tr.open");
  const panel = row?.closest<HTMLElement>(".inspector-body");
  if (!row || !panel) return;
  // A narrow window lays the inspector out in the page, which scrolls instead.
  if (panel.scrollHeight <= panel.clientHeight) return row.scrollIntoView({ block: "nearest" });
  const view = panel.getBoundingClientRect();
  const top = row.getBoundingClientRect().top;
  const end = (row.nextElementSibling ?? row).getBoundingClientRect().bottom;
  if (top >= view.top && end <= view.bottom) return;
  panel.scrollTop += top - view.top - 8;
}
