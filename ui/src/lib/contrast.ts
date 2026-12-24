// What a contrast ratio means, in one place: how it is written, what it must reach for a given use,
// and the nearest colors that reach it. The Contrast page, the matrix, palette roles and Theme Forge
// all use this, so the same pair is never called a pass in one tool and a failure in another.
import { composite, contrastAPCA, contrastWCAG21, deltaEOK, hex, oklch, perceptual } from "./color-tools";

/** What the pair is used for: text, or an interface element (icons, borders, focus rings). */
export type Usage = "text" | "ui";
export type Level = "AA" | "AAA";

/** A ratio as WCAG reads it: cut, never rounded up, so 4.498 is written 4.49 and not as a pass. */
export function ratioNumber(ratio: number, digits = 2): string {
  const k = 10 ** digits;
  return (Math.floor(ratio * k + 1e-9) / k).toFixed(digits);
}
export const ratioText = (ratio: number, digits = 2) => ratioNumber(ratio, digits) + ":1";

/** WCAG's large text: 18 pt (24 px) and up, or 14 pt (18.66 px) and up when bold. */
export const isLargeText = (px: number, weight: number) => px >= 24 || (px >= 18.66 && weight >= 700);

/** The ratio WCAG asks for. Interface elements have one requirement, 3:1, whatever the level. */
export function requiredRatio(usage: Usage, level: Level, large: boolean): number {
  if (usage === "ui") return 3;
  if (level === "AAA") return large ? 4.5 : 7;
  return large ? 3 : 4.5;
}

/** Every WCAG line a pair can pass, for the details under the verdict. `label` is Arabic source text. */
export const CHECKS = [
  { id: "aa", level: "AA", label: "نص عادي", needs: 4.5 },
  { id: "aa-large", level: "AA", label: "نص كبير", needs: 3 },
  { id: "aaa", level: "AAA", label: "نص عادي", needs: 7 },
  { id: "aaa-large", level: "AAA", label: "نص كبير", needs: 4.5 },
  { id: "ui", level: "AA", label: "أيقونات وحدود", needs: 3 },
] as const;

/** The highest level a pair reaches for one use: "AAA", "AA", or "" when it reaches neither. */
export function levelFor(ratio: number, usage: Usage, large: boolean): Level | "" {
  if (usage === "text" && ratio >= requiredRatio(usage, "AAA", large)) return "AAA";
  return ratio >= requiredRatio(usage, "AA", large) ? "AA" : "";
}

/** APCA's advice for a size and weight, as the lightness contrast (Lc) to reach. From the use levels
 *  in the APCA documentation: 90 for small body text, 75 for body text, 60 for other content, 45 for
 *  headlines, 30 for solid interface elements. Advice only: WCAG 2 decides a pass. */
export function apcaTarget(usage: Usage, px: number, weight: number): number {
  if (usage === "ui") return 30;
  const fits = (rows: [number, number][]) => rows.some(([size, bold]) => px >= size && weight >= bold);
  if (fits([[36, 400], [24, 700]])) return 45;
  if (fits([[48, 200], [36, 300], [24, 400], [21, 500], [18, 600], [16, 700]])) return 60;
  if (fits([[24, 300], [18, 400], [16, 500], [14, 700]])) return 75;
  return 90;
}

export interface Fix {
  role: "fg" | "bg";
  hex: string;
  lighter: boolean;
  ratio: number;
  apca: number;
  /** How visible the change is (OKLab distance). */
  delta: number;
}

/** The nearest lightness, moving one way from `from`, at which `passes`; null when none does. The
 *  same walk as `reach` in src/forge/contrast.rs: steps of 0.01, then the last one halved. */
function reach(passes: (l: number) => boolean, from: number, lighter: boolean): number | null {
  let inside = from;
  for (let k = 1; k <= 101; k++) {
    const next = lighter ? Math.min(1, from + 0.01 * k) : Math.max(0, from - 0.01 * k);
    if (passes(next)) {
      let fail = inside,
        pass = next;
      for (let i = 0; i < 12; i++) {
        const mid = (fail + pass) / 2;
        if (passes(mid)) pass = mid;
        else fail = mid;
      }
      return pass;
    }
    if (next <= 0 || next >= 1) return null;
    inside = next;
  }
  return null;
}

/** Up to four ways to reach `target`: each color made lighter or darker, its hue kept, no further
 *  than it must go. The least visible change comes first. Empty when the pair already passes. */
export function fixes(fg: string, bg: string, opacity: number, target: number): Fix[] {
  const measure = (front: string, back: string) => {
    const seen = composite(front, back, opacity);
    return { ratio: contrastWCAG21(seen, back), apca: contrastAPCA(back, seen) };
  };
  if (measure(fg, bg).ratio >= target) return [];
  const found: Fix[] = [];
  for (const role of ["fg", "bg"] as const) {
    const start = role === "fg" ? fg : bg;
    const [l, c, h] = oklch(start);
    const at = (lightness: number) => hex(perceptual(lightness, c, h));
    const pair = (value: string) => (role === "fg" ? measure(value, bg) : measure(fg, value));
    for (const lighter of [false, true]) {
      const reached = reach((x) => pair(at(x)).ratio >= target, l, lighter);
      if (reached === null) continue;
      const value = at(reached);
      found.push({ role, hex: value, lighter, ...pair(value), delta: deltaEOK(start, value) });
    }
  }
  return found.sort((a, b) => a.delta - b.delta);
}

/** The nearest fix for one of the two colors, or null when no lightness reaches the target. */
export function nearestFix(fg: string, bg: string, opacity: number, target: number, role: "fg" | "bg"): string | null {
  if (contrastWCAG21(composite(fg, bg, opacity), bg) >= target) return role === "fg" ? fg : bg;
  return fixes(fg, bg, opacity, target).find((f) => f.role === role)?.hex ?? null;
}
