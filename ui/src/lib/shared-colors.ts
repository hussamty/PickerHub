// What several pictures have in common. Each picture's colors come from Rust with their shares; colors
// that look alike across pictures are one group, and a group from two pictures or more is shared.
import { hexToRgb01, rgb01ToOklab } from "./color-tools";

export interface Compared {
  name: string;
  colors: { hex: string; percent: number }[];
}
export interface SharedColor {
  hex: string;
  /** The pictures it is in, by their place in the list. */
  pictures: number[];
}
/** Two colors this close read as the same color in two photographs: the light differs, the thing doesn't. */
const SAME = 0.075;

export function sharedColors(list: readonly Compared[]): SharedColor[] {
  type Item = { hex: string; lab: number[]; weight: number; picture: number };
  const items: Item[] = list.flatMap((p, picture) => p.colors.map((c) => ({ hex: c.hex, lab: rgb01ToOklab(...hexToRgb01(c.hex)), weight: Math.sqrt(c.percent), picture })));
  // The heaviest colors start the groups, so a group stands on something people would point at.
  items.sort((a, b) => b.weight - a.weight);
  const groups: { items: Item[]; lab: number[] }[] = [];
  for (const item of items) {
    const near = groups
      .map((g) => ({ g, d: Math.hypot(...g.lab.map((v, i) => v - item.lab[i])) }))
      .filter((x) => x.d < SAME)
      .sort((a, b) => a.d - b.d)[0];
    if (!near) {
      groups.push({ items: [item], lab: item.lab });
      continue;
    }
    near.g.items.push(item);
    const total = near.g.items.reduce((s, x) => s + x.weight, 0);
    near.g.lab = near.g.lab.map((_, i) => near.g.items.reduce((s, x) => s + x.lab[i] * x.weight, 0) / total);
  }
  return groups
    .map((g) => {
      const pictures = [...new Set(g.items.map((x) => x.picture))].sort((a, b) => a - b);
      // The answer is a color that is really in one of the pictures: the one nearest the group's middle.
      const off = (x: Item) => Math.hypot(...x.lab.map((v, i) => v - g.lab[i]));
      const hex = [...g.items].sort((a, b) => off(a) - off(b))[0].hex;
      return { hex, pictures, weight: g.items.reduce((s, x) => s + x.weight, 0) };
    })
    .filter((g) => g.pictures.length > 1)
    .sort((a, b) => b.pictures.length - a.pictures.length || b.weight - a.weight)
    .map(({ hex, pictures }) => ({ hex, pictures }));
}
