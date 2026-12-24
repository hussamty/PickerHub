// Pure zero-dependency sRGB, HSV, HSL, OKLab, OKLCH, WCAG 2.1, APCA and CSS color math.

export interface OklchColor {
  space: "oklch";
  coords: [number, number, number];
  alpha: number;
}

const clamp01 = (v: number) => (v < 0 ? 0 : v > 1 ? 1 : v);
const clampByte = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
const srgbToLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const linearToSrgb = (c: number) => {
  const s = c < 0 ? -1 : 1;
  const a = Math.abs(c);
  return s * (a <= 0.0031308 ? 12.92 * a : 1.055 * a ** (1 / 2.4) - 0.055);
};

export function hexToRgb01(color: string): [number, number, number] {
  const h = color.trim().replace(/^#/, "");
  if (h.length === 3 || h.length === 4) {
    return [
      parseInt(h[0] + h[0], 16) / 255,
      parseInt(h[1] + h[1], 16) / 255,
      parseInt(h[2] + h[2], 16) / 255,
    ];
  }
  const n = parseInt(h.slice(0, 6), 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

export function rgb01ToHex(r: number, g: number, b: number): string {
  return (
    "#" +
    [clamp01(r), clamp01(g), clamp01(b)]
      .map((c) => clampByte(c * 255).toString(16).padStart(2, "0"))
      .join("")
      .toUpperCase()
  );
}

export function hsvToRgb01(h: number, s: number, v: number): [number, number, number] {
  const sat = clamp01(s),
    val = clamp01(v);
  const hue = (((h % 360) + 360) % 360) / 60;
  const c = val * sat;
  const x = c * (1 - Math.abs((hue % 2) - 1));
  const m = val - c;
  let r = 0,
    g = 0,
    b = 0;
  if (hue < 1) [r, g, b] = [c, x, 0];
  else if (hue < 2) [r, g, b] = [x, c, 0];
  else if (hue < 3) [r, g, b] = [0, c, x];
  else if (hue < 4) [r, g, b] = [0, x, c];
  else if (hue < 5) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [r + m, g + m, b + m];
}

export function hsvToHex(h: number, s: number, v: number): string {
  return rgb01ToHex(...hsvToRgb01(h, s, v));
}

export function hexToHs(color: string): { h: number; s: number; l: number; sv: number; v: number } {
  const [r, g, b] = hexToRgb01(color);
  const hi = Math.max(r, g, b),
    lo = Math.min(r, g, b),
    d = hi - lo,
    l = (hi + lo) / 2;
  if (d === 0) return { h: 0, s: 0, l, sv: 0, v: hi };
  const rawH = hi === r ? (g - b) / d : hi === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return {
    h: (((rawH * 60) % 360) + 360) % 360,
    s: d / (1 - Math.abs(2 * l - 1)),
    l,
    sv: d / hi,
    v: hi,
  };
}

export function hexToHsv(color: string): [number, number, number] {
  const { h, sv, v } = hexToHs(color);
  return [h, sv, v];
}

export function hslToRgb01(h: number, s: number, l: number): [number, number, number] {
  const sat = clamp01(s),
    lit = clamp01(l);
  const hue = (((h % 360) + 360) % 360) / 60;
  const c = (1 - Math.abs(2 * lit - 1)) * sat;
  const x = c * (1 - Math.abs((hue % 2) - 1));
  const m = lit - c / 2;
  let r = 0,
    g = 0,
    b = 0;
  if (hue < 1) [r, g, b] = [c, x, 0];
  else if (hue < 2) [r, g, b] = [x, c, 0];
  else if (hue < 3) [r, g, b] = [0, c, x];
  else if (hue < 4) [r, g, b] = [0, x, c];
  else if (hue < 5) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [r + m, g + m, b + m];
}

/** OKLab from linear-light sRGB; channels outside 0..1 are colors outside sRGB. */
export function linearToOklab(r: number, g: number, b: number): [number, number, number] {
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}
export function rgb01ToOklab(r: number, g: number, b: number): [number, number, number] {
  return linearToOklab(srgbToLinear(r), srgbToLinear(g), srgbToLinear(b));
}

function oklabToSrgbRaw(L: number, a: number, b: number): [number, number, number] {
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const l3 = l_ * l_ * l_,
    m3 = m_ * m_ * m_,
    s3 = s_ * s_ * s_;
  return [
    linearToSrgb(4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3),
    linearToSrgb(-1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3),
    linearToSrgb(-0.0041960863 * l3 - 0.7034186147 * m3 + 1.707614701 * s3),
  ];
}

export function oklch(color: string): [number, number, number] {
  const [L, a, b] = rgb01ToOklab(...hexToRgb01(color));
  const C = Math.hypot(a, b);
  const H = C < 1e-6 ? 0 : (((Math.atan2(b, a) * 180) / Math.PI) % 360 + 360) % 360;
  return [L, C, H];
}

export function perceptual(lightness: number, chroma: number, hue: number): OklchColor {
  return { space: "oklch", coords: [lightness, chroma, hue], alpha: 1 };
}

export function inSrgbGamut(color: OklchColor): boolean {
  const [L, C, H] = color.coords;
  if (L <= 0 || L >= 1) return true;
  const rad = (H * Math.PI) / 180;
  const [r, g, b] = oklabToSrgbRaw(L, C * Math.cos(rad), C * Math.sin(rad));
  const eps = 1e-5;
  return r >= -eps && r <= 1 + eps && g >= -eps && g <= 1 + eps && b >= -eps && b <= 1 + eps;
}

/** Half a step of an 8-bit channel: closer to the edge of sRGB than this is rounding, not a color
 *  outside it. */
const EDGE = 0.5 / 255;
const inside = (rgb: readonly number[]) => rgb.every((v) => v >= -EDGE && v <= 1 + EDGE);

/** An OKLab color as sRGB, and whether it lies outside: then it keeps its lightness and hue and gives
 *  up only as much chroma as it must (the CSS Color 4 reduction). */
export function mapOklab(L: number, a: number, b: number): { rgb: [number, number, number]; clipped: boolean } {
  if (L >= 1 || L <= 0) {
    const end = L >= 1 ? 1 : 0;
    return { rgb: [end, end, end], clipped: false };
  }
  let rgb = oklabToSrgbRaw(L, a, b);
  const clipped = !inside(rgb);
  if (clipped) {
    let low = 0,
      high = 1;
    for (let i = 0; i < 24; i++) {
      const mid = (low + high) / 2;
      const candidate = oklabToSrgbRaw(L, a * mid, b * mid);
      if (candidate.every((v) => v >= -1e-6 && v <= 1 + 1e-6)) {
        low = mid;
        rgb = candidate;
      } else high = mid;
    }
    if (low === 0) rgb = oklabToSrgbRaw(L, 0, 0);
  }
  return { rgb: rgb.map(clamp01) as [number, number, number], clipped };
}
/** An OKLab color with each channel simply cut to sRGB, as web views draw the blends of a gradient. */
export function clipOklab(L: number, a: number, b: number): [number, number, number] {
  return oklabToSrgbRaw(L, a, b).map(clamp01) as [number, number, number];
}
export function oklchToRgb01(L: number, C: number, H: number): [number, number, number] {
  const rad = (H * Math.PI) / 180;
  return mapOklab(L, Math.max(0, C) * Math.cos(rad), Math.max(0, C) * Math.sin(rad)).rgb;
}

export function hex(color: OklchColor): string {
  return rgb01ToHex(...oklchToRgb01(color.coords[0], color.coords[1], color.coords[2]));
}

export function deltaEOK(hexA: string, hexB: string): number {
  const [L1, a1, b1] = rgb01ToOklab(...hexToRgb01(hexA));
  const [L2, a2, b2] = rgb01ToOklab(...hexToRgb01(hexB));
  return Math.hypot(L1 - L2, a1 - a2, b1 - b2);
}

export function contrastWCAG21(hexA: string, hexB: string): number {
  const lum = (h: string) => {
    const [r, g, b] = hexToRgb01(h).map(srgbToLinear);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const l1 = lum(hexA),
    l2 = lum(hexB);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

/** APCA W3 0.0.98G-4g luminance contrast (background first, foreground text second). */
export function contrastAPCA(bgHex: string, fgHex: string): number {
  const apcaY = (h: string) => {
    const [r, g, b] = hexToRgb01(h).map((v) => v ** 2.4);
    const y = r * 0.2126729 + g * 0.7151522 + b * 0.072175;
    return y >= 0.022 ? y : y + (0.022 - y) ** 1.414;
  };
  const Ybg = apcaY(bgHex),
    Ytxt = apcaY(fgHex);
  if (Math.abs(Ybg - Ytxt) < 0.0005) return 0;
  const C = Ybg > Ytxt ? (Ybg ** 0.56 - Ytxt ** 0.57) * 1.14 : (Ybg ** 0.65 - Ytxt ** 0.62) * 1.14;
  if (Math.abs(C) < 0.1) return 0;
  return (C > 0 ? C - 0.027 : C + 0.027) * 100;
}

export function composite(foreground: string, background: string, opacity: number): string {
  const fg = hexToRgb01(foreground),
    bg = hexToRgb01(background);
  return rgb01ToHex(
    fg[0] * opacity + bg[0] * (1 - opacity),
    fg[1] * opacity + bg[1] * (1 - opacity),
    fg[2] * opacity + bg[2] * (1 - opacity),
  );
}

/** Instant client-side color description for zero-latency slider drags. */
export function formatsForHex(value: string): Record<string, string> {
  const [r0, g0, b0] = hexToRgb01(value);
  const r = clampByte(r0 * 255),
    g = clampByte(g0 * 255),
    b = clampByte(b0 * 255);
  const { h, s, l, sv, v } = hexToHs(value);
  const [okL, okC, okH] = oklch(value);
  const hi = Math.round(h) % 360;
  const pct = (x: number) => Math.round(x * 100);
  // One decimal gives the same color back, whole numbers don't (src/color.rs, `hsl_text`).
  const tenth = (x: number) => Math.round(x * 10) / 10;
  const cmy = (c: number) => (v === 0 ? 0 : pct(1 - c / v));
  const hsv = `${hi}°, ${pct(sv)}%, ${pct(v)}%`;
  return {
    HEX: value.toUpperCase(),
    RGB: `rgb(${r}, ${g}, ${b})`,
    RGBA: `rgba(${r}, ${g}, ${b}, 1)`,
    HSL: `hsl(${tenth(h) % 360}, ${tenth(s * 100)}%, ${tenth(l * 100)}%)`,
    HSV: hsv,
    HSB: hsv,
    OKLCH: `oklch(${(okL * 100).toFixed(2)}% ${okC.toFixed(5)} ${okH.toFixed(2)})`,
    CMYK: `${cmy(r0)}%, ${cmy(g0)}%, ${cmy(b0)}%, ${pct(1 - v)}%`,
  };
}

export function inkForHex(value: string): string {
  return contrastWCAG21(value, "#000000") >= contrastWCAG21(value, "#FFFFFF") ? "#000000" : "#FFFFFF";
}
