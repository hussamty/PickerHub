// Finding palettes: by words in either language, mood, use, hue, weight, edition, and by a color they
// should have. Pure functions, so the gallery, the phone companion and the tests share them.
import { hexToRgb01, rgb01ToOklab } from "./color-tools";
import type { CollectionPalette, Edition } from "./types";

export interface Filters { query: string; mood: string; use: string; family: string; weight: string; edition: string; /** A HEX color the palette should have, or "". */ near: string }
export const NO_FILTERS: Filters = { query: "", mood: "", use: "", family: "", weight: "", edition: "", near: "" };
export const filtered = (f: Filters) => Object.values(f).some(Boolean);

/** Text as people type it: no case, no Arabic vowel marks or tatweel, and letters often swapped made one. */
export function fold(text: string): string {
  return text
    .toLowerCase()
    .normalize("NFKD")
    .replace(/[\u0300-\u036f\u064b-\u065f\u0670\u0640]/g, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ى/g, "ي")
    .replace(/ة/g, "ه")
    .replace(/ؤ/g, "و")
    .replace(/ئ/g, "ي");
}
const labs = new Map<string, [number, number, number]>();
function lab(hex: string) {
  let v = labs.get(hex);
  if (!v) labs.set(hex, (v = rgb01ToOklab(...hexToRgb01(hex))));
  return v;
}
const apart = (a: string, b: string) => Math.hypot(...lab(a).map((v, i) => v - lab(b)[i]));
/** How far a palette is from having a color. The lead counts in full; a color used less has to match
 *  better, and the ground and ink count only when they are the color. */
export function distanceTo(hex: string, colors: readonly string[]): number {
  const extra = [0.05, 0.05, 0, 0.012, 0.03];
  return Math.min(...colors.map((c, i) => apart(hex, c) + (extra[i] ?? 0.02)));
}
/** The distance to the nearest of some colors, all of them equal. */
export const closest = (hex: string, colors: readonly string[]) => Math.min(...colors.map((c) => apart(hex, c)));
/** The farthest a color may be and still count as "this color": about five times the smallest visible step. */
const NEAR = 0.11;

/** `labels` turns a tag (a mood, a use, a hue family) into its words in both languages. */
export function find(list: readonly CollectionPalette[], f: Filters, editions: readonly Edition[], labels: (tag: string) => string): CollectionPalette[] {
  const asked = fold(f.query).split(/\s+/).filter(Boolean);
  const found = list.filter((p) => {
    if (f.mood && !p.moods.includes(f.mood)) return false;
    if (f.use && !p.uses.includes(f.use)) return false;
    if (f.family && p.family !== f.family) return false;
    if (f.weight && p.weight !== f.weight) return false;
    if (f.edition && p.edition !== f.edition) return false;
    if (!asked.length) return true;
    const edition = editions.find((e) => e.id === p.edition);
    const text = fold([p.name.ar, p.name.en, p.note.ar, p.note.en, edition?.name.ar, edition?.name.en, ...[...p.moods, ...p.uses, p.family].map(labels), ...p.colors].join(" "));
    return asked.every((word) => text.includes(word));
  });
  if (!f.near) return found;
  return found
    .map((p) => [distanceTo(f.near, p.colors), p] as const)
    .filter(([d]) => d <= NEAR)
    .sort((a, b) => a[0] - b[0])
    .map(([, p]) => p);
}
