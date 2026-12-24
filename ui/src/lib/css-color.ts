// Reads a color as people paste it: any CSS color format, plus the HSV and CMYK text this app copies.
// src/css_color.rs reads the same formats for imported files. Both are held to one table,
// tests/fixtures/css-colors.json, so a value means the same color wherever it is entered.
import NAMES from "./css-names.json";
import { hslToRgb01, hsvToRgb01, linearToOklab, mapOklab, rgb01ToHex } from "./color-tools";

export interface CssColor {
  hex: string;
  alpha: number;
  /** The color lies outside sRGB: `hex` keeps its lightness and hue and gives up chroma. */
  clipped?: boolean;
  /** CSS reads the text as something surprising (`oklch(70 …)` is white): what was probably meant. */
  meant?: { text: string; hex: string };
}

type Triple = [number, number, number];
interface Part {
  value: number;
  percent: boolean;
  unit: string;
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const names = NAMES as Record<string, string>;
/** A number for a suggested rewrite: at most four decimals, without trailing zeros. */
const short = (v: number) => String(+v.toFixed(4));

function part(raw: string): Part | null {
  const text = raw.trim().toLowerCase();
  if (text === "none") return { value: 0, percent: false, unit: "" };
  const m = /^([+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)(%|°|[a-z]*)$/.exec(text);
  if (!m) return null;
  return { value: Number(m[1]), percent: m[2] === "%", unit: m[2] === "%" ? "" : m[2] };
}
/** A plain number, or a percentage of `whole`. */
function number(p: Part, whole: number): number {
  if (p.unit) return NaN;
  return p.percent ? (p.value / 100) * whole : p.value;
}
/** A percentage written with or without its sign, as 0..1: CSS reads `50` as 50% here. */
const share = (p: Part) => (p.unit ? NaN : p.value / 100);
function angle(p: Part): number {
  if (p.percent) return NaN;
  const turns: Record<string, number> = { "": 1, deg: 1, "°": 1, grad: 0.9, rad: 180 / Math.PI, turn: 360 };
  return p.value * (turns[p.unit] ?? NaN);
}

function times(m: readonly (readonly number[])[], [x, y, z]: Triple): Triple {
  return m.map((r) => r[0] * x + r[1] * y + r[2] * z) as Triple;
}
// Matrices from CSS Color 4. XYZ is relative to D65 unless it says D50.
const P3 = [[0.4865709486482162, 0.26566769316909306, 0.1982172852343625], [0.2289745640697488, 0.6917385218365064, 0.079286914093745], [0, 0.04511338185890264, 1.043944368900976]];
const A98 = [[0.5766690429101305, 0.1855582379065463, 0.1882286462349947], [0.29734497525053605, 0.6273635662554661, 0.07529145849399788], [0.02703136138641234, 0.07068885253582723, 0.9913375368376388]];
const PROPHOTO_D50 = [[0.7977666449006423, 0.13518129740053308, 0.0313477341283922], [0.2880748288194013, 0.711835234241873, 0.00008993693872564], [0, 0, 0.8251046025104602]];
const D50_TO_D65 = [[0.9554734527042182, -0.023098536874261423, 0.0632593086610217], [-0.028369706963208136, 1.0099954580058226, 0.021041398966943008], [0.012314001688319899, -0.020507696433477912, 1.3303659366080753]];
const XYZ_TO_SRGB = [[3.2409699419045226, -1.537383177570094, -0.4986107602930034], [-0.9692436362808796, 1.8759675015077202, 0.04155505740717559], [0.05563007969699366, -0.20397695888897652, 1.0569715142428786]];

const signed = (v: number, f: (a: number) => number) => (v < 0 ? -f(-v) : f(v));
const fromSrgb = (v: number) => signed(v, (a) => (a <= 0.04045 ? a / 12.92 : ((a + 0.055) / 1.055) ** 2.4));
const each = (c: Triple, f: (v: number) => number) => c.map(f) as Triple;

function labToLinear(l: number, a: number, b: number): Triple {
  const k = 24389 / 27,
    e = 216 / 24389;
  const fy = (l + 16) / 116,
    fx = fy + a / 500,
    fz = fy - b / 200;
  const cube = (f: number) => (f ** 3 > e ? f ** 3 : (116 * f - 16) / k);
  const y = l > k * e ? fy ** 3 : l / k;
  const xyz: Triple = [cube(fx) * (0.3457 / 0.3585), y, cube(fz) * ((1 - 0.3457 - 0.3585) / 0.3585)];
  return times(XYZ_TO_SRGB, times(D50_TO_D65, xyz));
}
const SPACES: Record<string, (c: Triple) => Triple> = {
  srgb: (c) => each(c, fromSrgb),
  "srgb-linear": (c) => c,
  "display-p3": (c) => times(XYZ_TO_SRGB, times(P3, each(c, fromSrgb))),
  "a98-rgb": (c) => times(XYZ_TO_SRGB, times(A98, each(c, (v) => signed(v, (a) => a ** (563 / 256))))),
  "prophoto-rgb": (c) =>
    times(XYZ_TO_SRGB, times(D50_TO_D65, times(PROPHOTO_D50, each(c, (v) => signed(v, (a) => (a <= 16 / 512 ? a / 16 : a ** 1.8)))))),
  xyz: (c) => times(XYZ_TO_SRGB, c),
  "xyz-d65": (c) => times(XYZ_TO_SRGB, c),
  "xyz-d50": (c) => times(XYZ_TO_SRGB, times(D50_TO_D65, c)),
};

type Read = { hex: string; clipped?: boolean; meant?: { text: string; hex: string } };
const plain = (rgb: Triple): Read => ({ hex: rgb01ToHex(...rgb) });
/** An OKLab color as sRGB, saying whether it had to give up chroma. */
function mapped(lab: Triple): Read {
  const { rgb, clipped } = mapOklab(...lab);
  return clipped ? { hex: rgb01ToHex(...rgb), clipped } : plain(rgb);
}
const fromLinear = (linear: Triple) => mapped(linearToOklab(...linear));
const fromPolar = (l: number, c: number, h: number): Triple => [l, c * Math.cos((h * Math.PI) / 180), c * Math.sin((h * Math.PI) / 180)];
const cmyk = (p: Part[]): Read => {
  const [c, m, y, k] = p.map((x) => clamp01(share(x)));
  return plain([(1 - c) * (1 - k), (1 - m) * (1 - k), (1 - y) * (1 - k)]);
};
/** Values from 0 to 1 where CSS expects 0 to 100 or 255: a habit from code, not from CSS. */
const fractions = (p: Part[]) => p.every((x) => !x.percent && x.value >= 0 && x.value <= 1) && p.some((x) => x.value > 0 && x.value < 1);

function read(fn: string, p: Part[], raw: string[]): Read | null {
  switch (fn) {
    case "rgb":
    case "rgba": {
      const out = plain(p.map((x) => number(x, 255) / 255) as Triple);
      if (!fractions(p)) return out;
      const text = `rgb(${p.map((x) => Math.round(x.value * 255)).join(" ")})`;
      return { ...out, meant: { text, hex: rgb01ToHex(p[0].value, p[1].value, p[2].value) } };
    }
    case "hsl":
    case "hsla": {
      const h = angle(p[0]);
      const out = plain(hslToRgb01(h, share(p[1]), share(p[2])));
      if (!fractions(p.slice(1))) return out;
      const text = `hsl(${raw[0]} ${short(p[1].value * 100)}% ${short(p[2].value * 100)}%)`;
      return { ...out, meant: { text, hex: rgb01ToHex(...hslToRgb01(h, p[1].value, p[2].value)) } };
    }
    case "hsv":
    case "hsva":
    case "hsb":
      return plain(hsvToRgb01(angle(p[0]), share(p[1]), share(p[2])));
    case "hwb": {
      const [h, w, b] = [angle(p[0]), clamp01(share(p[1])), clamp01(share(p[2]))];
      if (w + b >= 1) return plain([w / (w + b), w / (w + b), w / (w + b)]);
      return plain(hslToRgb01(h, 1, 0.5).map((v) => v * (1 - w - b) + w) as Triple);
    }
    case "lab":
      return fromLinear(labToLinear(number(p[0], 100), number(p[1], 125), number(p[2], 125)));
    case "lch": {
      const [l, a, b] = fromPolar(number(p[0], 100), Math.max(0, number(p[1], 150)), angle(p[2]));
      return fromLinear(labToLinear(l, a, b));
    }
    case "oklab":
    case "oklch": {
      const at = (l: number) =>
        mapped(fn === "oklab" ? [l, number(p[1], 0.4), number(p[2], 0.4)] : fromPolar(l, Math.max(0, number(p[1], 0.4)), angle(p[2])));
      const out = at(number(p[0], 1));
      // Lightness runs from 0 to 1 here, so 70 is white; almost everyone means 70%.
      if (p[0].percent || p[0].value <= 1 || p[0].value > 100) return out;
      return { hex: out.hex, meant: { text: `${fn}(${raw[0]}% ${raw[1]} ${raw[2]})`, hex: at(p[0].value / 100).hex } };
    }
    case "cmyk":
    case "device-cmyk":
      return cmyk(p);
  }
  return null;
}

/** Reads a color, or returns null when the text is not one. */
export function readColor(input: string): CssColor | null {
  const text = input.trim().replace(/\s*;$/, "").trim();
  const lower = text.toLowerCase();
  if (!text) return null;
  if (lower === "transparent") return { hex: "#000000", alpha: 0 };
  if (Object.hasOwn(names, lower)) return { hex: names[lower], alpha: 1 };

  const digits = lower.replace(/^#/, "");
  if (/^[0-9a-f]+$/.test(digits) && [3, 4, 6, 8].includes(digits.length)) {
    const full = digits.length < 6 ? [...digits].map((c) => c + c).join("") : digits;
    return { hex: "#" + full.slice(0, 6).toUpperCase(), alpha: full.length === 8 ? parseInt(full.slice(6), 16) / 255 : 1 };
  }

  const call = /^([a-z][a-z-]*)\(([^()]*)\)$/.exec(lower);
  let fn = call?.[1] ?? "";
  let inner = call?.[2] ?? "";
  if (!call) {
    // Text this app copies has no function name: "210°, 67%, 60%" is HSV and four percentages are CMYK.
    const loose = lower.split(",").map((s) => s.trim());
    if (loose.length === 3 && loose[0].endsWith("°") && loose.slice(1).every((s) => s.endsWith("%"))) fn = "hsv";
    else if (loose.length === 4 && loose.every((s) => s.endsWith("%"))) fn = "cmyk";
    else return null;
    inner = lower;
  }
  const [main, slash, extra] = inner.split("/");
  if (extra !== undefined) return null;
  const raw = main.includes(",") ? main.split(",").map((s) => s.trim()) : main.trim().split(/\s+/);
  const space = fn === "color" ? SPACES[raw.shift() ?? ""] : undefined;
  if (fn === "color" && !space) return null;
  const channels = fn === "cmyk" || fn === "device-cmyk" ? 4 : 3;
  let opacity = slash;
  if (opacity === undefined && raw.length === channels + 1) opacity = raw.pop() ?? "";
  const parts = raw.map(part);
  if (parts.length !== channels || parts.some((p) => !p)) return null;
  const known = parts as Part[];
  let alpha = 1;
  if (opacity !== undefined) {
    const a = part(opacity);
    if (!a || a.unit) return null;
    alpha = clamp01(number(a, 1));
  }
  const color = space ? fromLinear(space(known.map((p) => number(p, 1)) as Triple)) : read(fn, known, raw);
  // A unit that does not belong (`rgb(1px 2 3)`) has no value, and neither has the color.
  return color && /^#[0-9A-F]{6}$/.test(color.hex) ? { ...color, alpha } : null;
}
