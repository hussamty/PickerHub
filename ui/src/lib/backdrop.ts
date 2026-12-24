// Text over a picture or a gradient. One ratio can't answer for it, so the ground under the text is read in
// small cells and the worst one decides, as WCAG asks: text has to be readable where it is hardest to read.
// Pure functions over pixels; the page draws the picture and says where the lines of text are.
import { hexToRgb01, rgb01ToHex } from "./color-tools";

export interface Backdrop {
  w: number;
  h: number;
  /** RGBA, as `getImageData` gives it. */
  data: Uint8ClampedArray;
}
/** A line of text, in the backdrop's pixels. */
export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}
/** A flat color laid over the picture, under the text. */
export interface Overlay {
  hex: string;
  alpha: number;
}
export interface Reading {
  /** The hardest place to read the text, and the color of the ground there. */
  worst: { x: number; y: number; hex: string; ratio: number };
  /** The share of the ground under the text that passes, from 0 to 1. */
  passing: number;
}
type Rgb = [number, number, number];
interface Cell {
  x: number;
  y: number;
  color: Rgb;
}
/** Three pixels a side: a stroke of small text is about this wide, and one stray pixel decides nothing. */
const CELL = 3;

const linear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const LINEAR = Float64Array.from({ length: 256 }, (_, v) => linear(v / 255));
const luminance = (r: number, g: number, b: number) => 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
const coded = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
const mix = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const ratio = (a: number, b: number) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);

/** The ground under the text: each cell's average light, which is what the eye sees between two strokes. */
export function cells(b: Backdrop, boxes: readonly Box[], step = CELL): Cell[] {
  const out: Cell[] = [];
  for (const box of boxes) {
    const x0 = Math.max(0, Math.floor(box.x)),
      y0 = Math.max(0, Math.floor(box.y));
    const x1 = Math.min(b.w, Math.ceil(box.x + box.w)),
      y1 = Math.min(b.h, Math.ceil(box.y + box.h));
    for (let y = y0; y < y1; y += step)
      for (let x = x0; x < x1; x += step) {
        const sum: Rgb = [0, 0, 0];
        let n = 0;
        for (let v = y; v < Math.min(y1, y + step); v++)
          for (let u = x; u < Math.min(x1, x + step); u++) {
            const i = (v * b.w + u) * 4;
            // What shows through a transparent picture is the page: white.
            const a = b.data[i + 3] / 255;
            for (let k = 0; k < 3; k++) sum[k] += LINEAR[Math.round(b.data[i + k] * a + 255 * (1 - a))];
            n++;
          }
        out.push({ x: x + step / 2, y: y + step / 2, color: [coded(sum[0] / n), coded(sum[1] / n), coded(sum[2] / n)] });
      }
  }
  return out;
}
/** The ratio on one cell. See-through text takes some of the ground's own color. */
function on(cell: Cell, text: Rgb, opacity: number, overlay: Overlay | null, over: Rgb): number {
  const ground = overlay ? mix(cell.color, over, overlay.alpha) : cell.color;
  const seen = opacity < 1 ? mix(ground, text, opacity) : text;
  return ratio(luminance(...ground), luminance(...seen));
}
export function read(ground: readonly Cell[], text: string, opacity: number, target: number, overlay: Overlay | null = null): Reading | null {
  if (!ground.length) return null;
  const rgb = hexToRgb01(text) as Rgb,
    over = overlay ? (hexToRgb01(overlay.hex) as Rgb) : rgb;
  let worst = ground[0],
    least = Infinity,
    pass = 0;
  for (const cell of ground) {
    const r = on(cell, rgb, opacity, overlay, over);
    if (r >= target) pass++;
    if (r < least) [worst, least] = [cell, r];
  }
  const seen = overlay ? mix(worst.color, over, overlay.alpha) : worst.color;
  return { worst: { x: worst.x, y: worst.y, hex: rgb01ToHex(...seen), ratio: least }, passing: pass / ground.length };
}
/** The thinnest overlay of a color with which every cell passes, in whole percents; null when none does. */
export function overlayFor(ground: readonly Cell[], text: string, opacity: number, target: number, hex: string): Overlay | null {
  // Many cells share a color: one of each is enough, which keeps a hundred steps instant.
  const seen = new Map<string, Cell>();
  for (const c of ground) seen.set(c.color.map((v) => Math.round(v * 63)).join(), c);
  const few = [...seen.values()];
  for (let percent = 1; percent <= 100; percent++) {
    const overlay = { hex, alpha: percent / 100 };
    const quick = read(few, text, opacity, target, overlay);
    if (!quick || quick.worst.ratio < target) continue;
    const all = read(ground, text, opacity, target, overlay);
    if (all && all.worst.ratio >= target) return overlay;
  }
  return null;
}
/** Whether each cell of the whole backdrop would hold the text: for showing where it can go. */
export function map(b: Backdrop, text: string, opacity: number, target: number, overlay: Overlay | null, step: number): { cols: number; rows: number; ok: Uint8Array } {
  const all = cells(b, [{ x: 0, y: 0, w: b.w, h: b.h }], step);
  const rgb = hexToRgb01(text) as Rgb,
    over = overlay ? (hexToRgb01(overlay.hex) as Rgb) : rgb;
  return { cols: Math.ceil(b.w / step), rows: Math.ceil(b.h / step), ok: Uint8Array.from(all, (c) => (on(c, rgb, opacity, overlay, over) >= target ? 1 : 0)) };
}
/** The overlay as CSS, over whatever the background is. */
export function overlayCss(overlay: Overlay, background: string): string {
  const [r, g, b] = hexToRgb01(overlay.hex).map((v) => Math.round(v * 255));
  const color = `rgb(${r} ${g} ${b} / ${Math.round(overlay.alpha * 100)}%)`;
  return `background: linear-gradient(${color} 0 100%), ${background};`;
}
