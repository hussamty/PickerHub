// Gradients as CSS writes them and as they are drawn: the CSS for the page and the clipboard, and the
// same blend computed here, for picture files and for measuring text over it.
import { clipOklab, hexToRgb01, rgb01ToHex, rgb01ToOklab } from "./color-tools";
import type { Gradient, Stop } from "./types";

export const KINDS = ["linear", "radial", "conic"] as const;
export type Kind = (typeof KINDS)[number];
export const kindOf = (g: Gradient): Kind => (g.type === "radial" ? "radial" : g.conic ? "conic" : "linear");
export function setKind(g: Gradient, kind: Kind) {
  g.type = kind === "radial" ? "radial" : "linear";
  if (kind === "conic") g.conic = true;
  else delete g.conic;
}
export const alphaOf = (s: Stop) => Math.min(100, Math.max(0, s.alpha ?? 100));
/** #RRGGBB, or #RRGGBBAA when the stop is see-through. */
export const stopColor = (s: Stop) =>
  alphaOf(s) === 100 ? s.hex : s.hex + Math.round((alphaOf(s) / 100) * 255).toString(16).padStart(2, "0").toUpperCase();
export const sortedStops = (g: Gradient) => [...g.stops].sort((a, b) => a.pos - b.pos);
const list = (g: Gradient) => sortedStops(g).map((s) => `${stopColor(s)} ${s.pos}%`).join(", ");
const blend = (g: Gradient) => (g.interpolation ? ` in ${g.interpolation}` : "");

export function gradientCss(g: Gradient): string {
  const kind = kindOf(g);
  if (kind === "linear") return `linear-gradient(${g.angle}deg${blend(g)}, ${list(g)})`;
  if (kind === "conic") return `conic-gradient(from ${g.angle}deg at ${g.origin ?? "center"}${blend(g)}, ${list(g)})`;
  return `radial-gradient(${g.shape ?? "circle"} at ${g.origin ?? "center"}${blend(g)}, ${list(g)})`;
}
/** The stops along a straight bar, blended the way the gradient itself is. */
export const barCss = (g: Gradient) => `linear-gradient(90deg${blend(g)}, ${list(g)})`;

/** A gradient through a palette's colors, evenly spaced. */
export function gradientFrom(name: string, colors: string[]): Gradient {
  const used = (colors.length < 2 ? [...colors, "#FFFFFF", "#111111"].slice(0, 2) : colors).slice(0, 32);
  return {
    id: "",
    name: name.slice(0, 100),
    type: "linear",
    angle: 90,
    interpolation: "oklab",
    stops: used.map((hex, i) => ({ hex: hex.toUpperCase(), pos: Math.round((i * 100) / (used.length - 1)) })),
  };
}

type Space = "" | "oklab" | "oklch";
interface Point {
  at: number;
  c: [number, number, number];
  alpha: number;
  grey: boolean;
}
export type Pixel = [r: number, g: number, b: number, alpha: number];

/** The gradient's color at any place from 0 to 1, as CSS Images 4 blends it: alpha is multiplied in
 *  first, hue takes the shorter way round, and a grey has no hue of its own. Checked against WebKit's
 *  own drawing of the same gradients (gradient.test.ts). */
export function sampler(g: Gradient): (t: number) => Pixel {
  const space = (g.interpolation ?? "") as Space;
  const points: Point[] = sortedStops(g).map((s) => {
    const rgb = hexToRgb01(s.hex);
    let c = rgb;
    let grey = false;
    if (space) {
      const [L, a, b] = rgb01ToOklab(...rgb);
      const chroma = Math.hypot(a, b);
      grey = chroma < 4e-3;
      c = space === "oklab" ? [L, a, b] : [L, chroma, ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360];
    }
    return { at: s.pos / 100, c, alpha: alphaOf(s) / 100, grey };
  });
  const out = (c: [number, number, number], alpha: number): Pixel => {
    if (!space) return [...c, alpha];
    const rad = (c[2] * Math.PI) / 180;
    const [a, b] = space === "oklab" ? [c[1], c[2]] : [c[1] * Math.cos(rad), c[1] * Math.sin(rad)];
    return [...clipOklab(c[0], a, b), alpha];
  };
  return (t) => {
    const next = points.findIndex((p) => p.at > t);
    if (next === 0) return out(points[0].c, points[0].alpha);
    if (next === -1) return out(points[points.length - 1].c, points[points.length - 1].alpha);
    const from = points[next - 1],
      to = points[next];
    const k = (t - from.at) / (to.at - from.at);
    const alpha = from.alpha + (to.alpha - from.alpha) * k;
    let a = from.c,
      b = to.c;
    if (space === "oklch") {
      let start = from.grey ? to.c[2] : a[2],
        end = to.grey ? from.c[2] : b[2];
      if (end - start > 180) start += 360;
      else if (end - start < -180) end += 360;
      a = [a[0], a[1], start];
      b = [b[0], b[1], end];
    }
    const mix = (i: number) => {
      // The hue is an angle, not an amount of light, so alpha does not weigh it.
      if (space === "oklch" && i === 2) return a[2] + (b[2] - a[2]) * k;
      return alpha === 0 ? a[i] + (b[i] - a[i]) * k : (a[i] * from.alpha * (1 - k) + b[i] * to.alpha * k) / alpha;
    };
    return out([mix(0), mix(1), mix(2)], alpha);
  };
}

const ORIGIN: Record<string, [number, number]> = { center: [0.5, 0.5], top: [0.5, 0], bottom: [0.5, 1], left: [0, 0.5], right: [1, 0.5] };

/** How far along the gradient a point of a `w` × `h` box is, from 0 to 1 and past them. */
export function position(g: Gradient, w: number, h: number): (x: number, y: number) => number {
  const kind = kindOf(g);
  const angle = (g.angle * Math.PI) / 180;
  if (kind === "linear") {
    const dx = Math.sin(angle),
      dy = -Math.cos(angle);
    const length = Math.abs(w * dx) + Math.abs(h * dy);
    return (x, y) => ((x - w / 2) * dx + (y - h / 2) * dy) / length + 0.5;
  }
  const [ox, oy] = ORIGIN[g.origin ?? "center"] ?? ORIGIN.center;
  const cx = ox * w,
    cy = oy * h;
  if (kind === "conic")
    return (x, y) => {
      const turn = (Math.atan2(x - cx, cy - y) - angle) / (2 * Math.PI);
      return turn - Math.floor(turn);
    };
  // CSS sizes both to the farthest corner; an ellipse keeps the proportions of the farthest sides.
  const fx = Math.max(cx, w - cx),
    fy = Math.max(cy, h - cy);
  if ((g.shape ?? "circle") === "circle") {
    const r = Math.hypot(fx, fy);
    return (x, y) => Math.hypot(x - cx, y - cy) / r;
  }
  return (x, y) => Math.hypot((x - cx) / fx, (y - cy) / fy) / Math.SQRT2;
}

/** The gradient as RGBA pixels. */
export function pixels(g: Gradient, w: number, h: number): Uint8ClampedArray<ArrayBuffer> {
  const at = position(g, w, h),
    color = sampler(g);
  // One table for the whole picture: 4096 steps are finer than 8 bits can show.
  const STEPS = 4096;
  const table = new Float32Array((STEPS + 1) * 4);
  for (let i = 0; i <= STEPS; i++) table.set(color(i / STEPS), i * 4);
  const data = new Uint8ClampedArray(w * h * 4);
  for (let y = 0, o = 0; y < h; y++)
    for (let x = 0; x < w; x++, o += 4) {
      const i = Math.round(Math.min(1, Math.max(0, at(x + 0.5, y + 0.5))) * STEPS) * 4;
      // A little noise under one step of 8 bits, so a slow blend does not band.
      const noise = ((((x * 13) ^ (y * 7)) * 2654435761) >>> 24) / 255 - 0.5;
      for (let c = 0; c < 4; c++) {
        const v = table[i + c] * 255;
        data[o + c] = c === 3 && (v === 0 || v === 255) ? v : v + noise * 0.9;
      }
    }
  return data;
}

/** The gradient as an SVG picture. SVG blends only in sRGB, so other blends are written as enough
 *  stops to look the same; a conic gradient has no SVG form. */
export function gradientSvg(g: Gradient, w = 1600, h = 900): string | null {
  const kind = kindOf(g);
  if (kind === "conic") return null;
  const color = sampler(g);
  const places = new Set(sortedStops(g).map((s) => s.pos / 100));
  if (g.interpolation) for (let i = 0; i <= 32; i++) places.add(i / 32);
  const stops = [...places]
    .sort((a, b) => a - b)
    .map((at) => {
      const [r, gr, b, alpha] = color(at);
      return `<stop offset="${+(at * 100).toFixed(3)}%" stop-color="${rgb01ToHex(r, gr, b)}"${alpha < 1 ? ` stop-opacity="${+alpha.toFixed(3)}"` : ""}/>`;
    })
    .join("");
  let paint: string;
  if (kind === "linear") {
    const a = (g.angle * Math.PI) / 180;
    const half = (Math.abs(w * Math.sin(a)) + Math.abs(h * Math.cos(a))) / 2;
    const [dx, dy] = [Math.sin(a) * half, -Math.cos(a) * half];
    const n = (v: number) => +v.toFixed(2);
    paint = `<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${n(w / 2 - dx)}" y1="${n(h / 2 - dy)}" x2="${n(w / 2 + dx)}" y2="${n(h / 2 + dy)}">${stops}</linearGradient>`;
  } else {
    const [ox, oy] = ORIGIN[g.origin ?? "center"] ?? ORIGIN.center;
    const [cx, cy] = [ox * w, oy * h];
    const [fx, fy] = [Math.max(cx, w - cx), Math.max(cy, h - cy)];
    const circle = (g.shape ?? "circle") === "circle";
    const [rx, ry] = circle ? [Math.hypot(fx, fy), Math.hypot(fx, fy)] : [fx * Math.SQRT2, fy * Math.SQRT2];
    paint = `<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate(${cx} ${cy}) scale(${+rx.toFixed(2)} ${+ry.toFixed(2)})">${stops}</radialGradient>`;
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><defs>${paint}</defs><rect width="${w}" height="${h}" fill="url(#g)"/></svg>\n`;
}
