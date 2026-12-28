// Moodboards: what is on one, how it is arranged, and which colors it comes down to. The boards are part of
// the library (crates/store/src/boards.rs); their pictures are files Rust keeps beside it.
import { hexToRgb01, rgb01ToOklab } from "./color-tools";
import type { Gradient } from "./types";

export const SIZES = ["small", "wide", "tall", "large"] as const;
export type BoardSize = (typeof SIZES)[number];
export const SIZE_NAMES: Record<BoardSize, string> = { small: "صغير", wide: "عريض", tall: "طويل", large: "كبير" };
export interface BoardPicture { file: string; width: number; height: number; colors?: { hex: string; percent: number }[]; name?: string }
export interface BoardItem {
  id: string;
  /** `picture`, `color`, `palette`, `gradient` or `note`; another word comes from a newer version. */
  kind: string;
  size: BoardSize;
  picture?: BoardPicture;
  colors?: string[];
  gradient?: Gradient;
  /** A note's text, or the name of a color or a palette. */
  text?: string;
}
export interface Board { id: string; name: string; collection?: string; items: BoardItem[] }
export const MAX_ITEMS = 200;
export const MAX_NOTE = 600;

/** How many columns and rows a tile takes. */
export const SPAN: Record<BoardSize, [number, number]> = { small: [1, 1], wide: [2, 1], tall: [1, 2], large: [2, 2] };
/** The shape a picture is first given: near its own, so little of it is cut off. */
export function sizeFor(width: number, height: number): BoardSize {
  const shape = width / Math.max(1, height);
  return shape >= 1.35 ? "wide" : shape <= 0.74 ? "tall" : "small";
}
export const nextSize = (size: BoardSize): BoardSize => SIZES[(SIZES.indexOf(size) + 1) % SIZES.length];
/** The list with one item somewhere else. */
export function moved<T>(list: readonly T[], from: number, to: number): T[] {
  const out = [...list];
  const [item] = out.splice(from, 1);
  out.splice(Math.max(0, Math.min(out.length, to)), 0, item);
  return out;
}

const area = (size: BoardSize) => SPAN[size][0] * SPAN[size][1];
/** The board's own palette: the colors that carry it and differ from each other. What is large weighs more,
 *  a color put there by hand weighs most, and a color close to one already chosen gives way. */
export function boardColors(items: readonly BoardItem[], count = 6): { hex: string; share: number }[] {
  const all: { hex: string; weight: number; lab: number[] }[] = [];
  const add = (hex: string, weight: number) => {
    const lab = rgb01ToOklab(...hexToRgb01(hex));
    const same = all.find((c) => Math.hypot(...c.lab.map((v, i) => v - lab[i])) < 0.045);
    if (same) same.weight += weight;
    else all.push({ hex, weight, lab });
  };
  // Heaviest first, so a group of near shades is named after the one people see most of.
  const parts: [string, number][] = [];
  for (const item of items) {
    if (item.kind === "picture") for (const c of item.picture?.colors ?? []) parts.push([c.hex, (c.percent / 100) * area(item.size)]);
    else if (item.kind === "color") for (const hex of item.colors ?? []) parts.push([hex, 1.2]);
    else if (item.kind === "palette") for (const hex of item.colors ?? []) parts.push([hex, 0.5]);
    else if (item.kind === "gradient") for (const s of item.gradient?.stops ?? []) parts.push([s.hex, 0.35]);
  }
  parts.sort((a, b) => b[1] - a[1]).forEach(([hex, weight]) => add(hex, weight));
  const total = all.reduce((s, c) => s + c.weight, 0);
  const chosen: typeof all = [];
  const left = [...all];
  while (chosen.length < count && left.length) {
    const score = (c: (typeof all)[number]) => {
      const room = Math.min(1, ...chosen.map((x) => Math.hypot(...x.lab.map((v, i) => v - c.lab[i])) / 0.2));
      // A little of a strong color is noticed like a lot of a grey one.
      return Math.sqrt(c.weight) * (0.5 + 3.2 * Math.hypot(c.lab[1], c.lab[2])) * room;
    };
    const best = left.reduce((a, b) => (score(b) > score(a) ? b : a));
    chosen.push(best);
    left.splice(left.indexOf(best), 1);
  }
  return chosen.sort((a, b) => b.weight - a.weight).map((c) => ({ hex: c.hex, share: total ? (100 * c.weight) / total : 0 }));
}
