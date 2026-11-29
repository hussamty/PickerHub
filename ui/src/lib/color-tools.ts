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

export function rgb01ToOklab(r0: number, g0: number, b0: number): [number, number, number] {
  const r = srgbToLinear(r0),
    g = srgbToLinear(g0),
    b = srgbToLinear(b0);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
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

export function oklchToRgb01(L: number, C: number, H: number): [number, number, number] {
  if (L <= 0) return [0, 0, 0];
  if (L >= 1) return [1, 1, 1];
  const rad = (H * Math.PI) / 180;
  const cos = Math.cos(rad),
    sin = Math.sin(rad);
  let rgb = oklabToSrgbRaw(L, C * cos, C * sin);
  if (rgb[0] >= 0 && rgb[0] <= 1 && rgb[1] >= 0 && rgb[1] <= 1 && rgb[2] >= 0 && rgb[2] <= 1) {
    return rgb;
  }
  // CSS Color 4 gamut reduction along constant lightness & hue in OKLCH
  let low = 0,
    high = Math.max(0, C);
  for (let i = 0; i < 16; i++) {
    const mid = (low + high) / 2;
    const candidate = oklabToSrgbRaw(L, mid * cos, mid * sin);
    if (candidate[0] >= 0 && candidate[0] <= 1 && candidate[1] >= 0 && candidate[1] <= 1 && candidate[2] >= 0 && candidate[2] <= 1) {
      low = mid;
      rgb = candidate;
    } else {
      high = mid;
    }
  }
  return [clamp01(rgb[0]), clamp01(rgb[1]), clamp01(rgb[2])];
}

export function hex(color: OklchColor | string): string {
  if (typeof color === "string") return parseColor(color).hex;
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

function parseAngle(raw: string): number {
  const t = raw.trim().toLowerCase();
  const n = parseFloat(t);
  if (!Number.isFinite(n)) throw new Error("invalid angle");
  if (t.endsWith("turn")) return n * 360;
  if (t.endsWith("rad")) return (n * 180) / Math.PI;
  if (t.endsWith("grad")) return n * 0.9;
  return n;
}

function parseNum(raw: string, hundred = 100): number {
  const t = raw.trim();
  const n = parseFloat(t);
  if (!Number.isFinite(n)) throw new Error("invalid component");
  return t.endsWith("%") ? (n / 100) * hundred : n;
}

function parseAlpha(raw: string | undefined): number {
  if (!raw) return 1;
  return clamp01(parseNum(raw, 1));
}

function splitFnArgs(inner: string): { parts: string[]; alpha?: string } {
  const [main, alpha] = inner.split("/");
  const tokens = main.trim().includes(",")
    ? main.split(",").map((s) => s.trim()).filter(Boolean)
    : main.trim().split(/\s+/).filter(Boolean);
  if (alpha !== undefined) return { parts: tokens, alpha: alpha.trim() };
  if (tokens.length === 4) return { parts: tokens.slice(0, 3), alpha: tokens[3] };
  return { parts: tokens };
}

let probeCtx: CanvasRenderingContext2D | null = null;
export function parseColor(text: string): { hex: string; alpha: number } {
  const value = text.trim();
  if (!value) throw new Error("empty color");

  const bareHex = value.startsWith("#") ? value.slice(1) : value;
  if (/^[0-9a-f]{3}$/i.test(bareHex)) {
    return { hex: "#" + [...bareHex].map((c) => c + c).join("").toUpperCase(), alpha: 1 };
  }
  if (/^[0-9a-f]{4}$/i.test(bareHex)) {
    return {
      hex: "#" + [...bareHex.slice(0, 3)].map((c) => c + c).join("").toUpperCase(),
      alpha: parseInt(bareHex[3] + bareHex[3], 16) / 255,
    };
  }
  if (/^[0-9a-f]{6}$/i.test(bareHex)) {
    return { hex: "#" + bareHex.toUpperCase(), alpha: 1 };
  }
  if (/^[0-9a-f]{8}$/i.test(bareHex)) {
    return { hex: "#" + bareHex.slice(0, 6).toUpperCase(), alpha: parseInt(bareHex.slice(6, 8), 16) / 255 };
  }

  const m = value.match(/^([a-z]+)\((.+)\)$/i);
  if (m) {
    const fn = m[1].toLowerCase();
    const { parts, alpha } = splitFnArgs(m[2]);
    const a = parseAlpha(alpha);
    if ((fn === "rgb" || fn === "rgba") && parts.length === 3) {
      const rgb = parts.map((p) => (p.includes("%") ? parseNum(p, 255) : parseFloat(p)) / 255);
      if (rgb.some((v) => !Number.isFinite(v))) throw new Error("invalid rgb");
      return { hex: rgb01ToHex(rgb[0], rgb[1], rgb[2]), alpha: a };
    }
    if ((fn === "hsl" || fn === "hsla") && parts.length === 3) {
      const [h, s, l] = [parseAngle(parts[0]), parseNum(parts[1], 1), parseNum(parts[2], 1)];
      return { hex: rgb01ToHex(...hslToRgb01(h, s, l)), alpha: a };
    }
    if (fn === "oklch" && parts.length === 3) {
      const L = parseNum(parts[0], 1);
      const C = parts[1].includes("%") ? parseNum(parts[1], 0.4) : parseFloat(parts[1]);
      const H = parseAngle(parts[2]);
      return { hex: rgb01ToHex(...oklchToRgb01(L, C, H)), alpha: a };
    }
    if (fn === "oklab" && parts.length === 3) {
      const L = parseNum(parts[0], 1);
      const aLab = parts[1].includes("%") ? parseNum(parts[1], 0.4) : parseFloat(parts[1]);
      const bLab = parts[2].includes("%") ? parseNum(parts[2], 0.4) : parseFloat(parts[2]);
      const [r, g, b] = oklabToSrgbRaw(L, aLab, bLab);
      return { hex: rgb01ToHex(r, g, b), alpha: a };
    }
  }

  if (typeof document !== "undefined") {
    probeCtx ??= document.createElement("canvas").getContext("2d");
    if (probeCtx) {
      probeCtx.fillStyle = "#010203";
      const normalized = value;
      probeCtx.fillStyle = normalized;
      const out = probeCtx.fillStyle;
      if (out !== "#010203" || normalized.toLowerCase() === "#010203" || normalized.toLowerCase() === "rgb(1, 2, 3)") {
        if (out.startsWith("#")) return { hex: out.toUpperCase(), alpha: 1 };
        const mm = out.match(/^rgba?\(([^)]+)\)/i);
        if (mm) {
          const [r, g, b, al = "1"] = mm[1].split(",").map((s) => parseFloat(s.trim()));
          return { hex: rgb01ToHex(r / 255, g / 255, b / 255), alpha: clamp01(Number(al)) };
        }
      }
    }
  }
  throw new Error("Invalid color value");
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

/** Search both ends of the lightness axis, retaining the closest passing color. */
export function repairPair(fg: string, bg: string, opacity: number, target: number, role: "fg" | "bg") {
  const [seed, chroma, hue] = oklch(role === "fg" ? fg : bg);
  let closest: string | null = null,
    distance = Infinity;
  for (let index = 0; index <= 100; index++) {
    const lightness = index / 100,
      delta = Math.abs(lightness - seed);
    if (delta >= distance) continue;
    const value = hex(perceptual(lightness, chroma, hue));
    const background = role === "bg" ? value : bg;
    const visible = composite(role === "fg" ? value : fg, background, opacity);
    if (contrastWCAG21(background, visible) >= target) {
      closest = value;
      distance = delta;
    }
  }
  return closest;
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
  const cmy = (c: number) => (v === 0 ? 0 : pct(1 - c / v));
  const hsv = `${hi}°, ${pct(sv)}%, ${pct(v)}%`;
  return {
    HEX: value.toUpperCase(),
    RGB: `rgb(${r}, ${g}, ${b})`,
    RGBA: `rgba(${r}, ${g}, ${b}, 1)`,
    HSL: `hsl(${hi}, ${pct(s)}%, ${pct(l)}%)`,
    HSV: hsv,
    HSB: hsv,
    OKLCH: `oklch(${(okL * 100).toFixed(2)}% ${okC.toFixed(5)} ${okH.toFixed(2)})`,
    CMYK: `${cmy(r0)}%, ${cmy(g0)}%, ${cmy(b0)}%, ${pct(1 - v)}%`,
  };
}

export function inkForHex(value: string): string {
  return contrastWCAG21(value, "#000000") >= contrastWCAG21(value, "#FFFFFF") ? "#000000" : "#FFFFFF";
}
