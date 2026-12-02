// The hand cursor's state: what the element under the pointer asks for, and what the hand shows.
//
// Elements ask through the inherited custom property `--hand` (set in app.css by role, and by a few
// components): `pointer` for anything that acts on a click, `grab` for what is dragged, `precision`
// for surfaces that pick a pixel, `text` where the system I-beam stays, and nothing (idle) elsewhere.
// A custom property, not `cursor`, because the native cursor is hidden by setting `cursor: none`.

export type Want = "idle" | "pointer" | "grab" | "precision" | "text";
export type Mode = "idle" | "pointer" | "press" | "grab" | "grabbing" | "precision" | "hidden";

/** The fingertip, in the hand's 28-unit drawing at 1 unit per CSS pixel: the top of the index finger's rim. */
export const HOTSPOT = { x: 9.5, y: 1.5 } as const;
/** Where the fingertip sits in the hand's box, in whole CSS pixels. The box leaves room around the
 *  drawing (the precision ring and the poses reach past it) and shifts it by half a unit, so the box
 *  lands on whole pixels while the tip stays exactly on the pointer. */
export const ORIGIN = { x: 16, y: 8 } as const;
/** The hand's box, square, in CSS pixels; the drawing's view box starts at HOTSPOT - ORIGIN. */
export const BOX = 41;

/** The box's offset for a pointer at (x, y), on whole device pixels. A layer placed at a fraction of
 *  a pixel is resampled on every move, and some Windows GPUs then show its edges as a faint square
 *  around the hand. */
export function place(x: number, y: number, ratio: number): [number, number] {
  const r = ratio > 0 && Number.isFinite(ratio) ? ratio : 1;
  return [Math.round((x - ORIGIN.x) * r) / r, Math.round((y - ORIGIN.y) * r) / r];
}

/** Whether a point is over a scroll container's scrollbar (or border) rather than its content.
 *  `box` is the element's border box; `client` its client area, offset by clientLeft and clientTop
 *  (which include a scrollbar drawn on the left in right-to-left text) and sized by clientWidth and
 *  clientHeight. */
export function outsideClient(
  px: number,
  py: number,
  box: { left: number; top: number },
  client: { left: number; top: number; width: number; height: number },
): boolean {
  const x = px - box.left - client.left;
  const y = py - box.top - client.top;
  return x < 0 || y < 0 || x >= client.width || y >= client.height;
}

const WANTS: readonly string[] = ["idle", "pointer", "grab", "precision", "text"];

/** Reads `--hand` as computed for an element; anything unknown or unset is idle. */
export function want(value: string | null | undefined): Want {
  const v = (value ?? "").trim();
  return (WANTS.includes(v) ? v : "idle") as Want;
}

/** The pose for what the element wants and whether the main button is down. */
export function mode(wanted: Want, pressed: boolean): Mode {
  switch (wanted) {
    case "text":
      return "hidden"; // the system I-beam shows instead
    case "precision":
      return "precision";
    case "grab":
      return pressed ? "grabbing" : "grab";
    default:
      return pressed ? "press" : wanted;
  }
}
