// The functional API also works in Tauri's production WebView with frozen built-in prototypes.
import {
  ColorSpace,
  HSL,
  OKLCH,
  OKLab,
  sRGB,
  sRGB_Linear,
  XYZ_D65,
  contrastWCAG21,
  getColor,
  to,
  type ColorTypes,
  type Coords,
} from "colorjs.io/fn";

for (const space of [XYZ_D65, sRGB_Linear, sRGB, HSL, OKLab, OKLCH]) ColorSpace.register(space);

export function hex(color: ColorTypes): string {
  const rgb = to(color, sRGB, { inGamut: { method: "css" } });
  return (
    "#" +
    rgb.coords
      .map((channel) =>
        Math.round(255 * (channel ?? 0))
          .toString(16)
          .padStart(2, "0"),
      )
      .join("")
      .toUpperCase()
  );
}

export function oklch(color: string) {
  return to(color, OKLCH).coords.map((channel) => channel ?? 0);
}

export function perceptual(lightness: number, chroma: number, hue: number) {
  return { space: OKLCH, coords: [lightness, chroma, hue] as Coords, alpha: 1 };
}

export function parseColor(text: string) {
  const value = text.trim();
  const color = getColor(/^[0-9a-f]{3,8}$/i.test(value) ? "#" + value : value);
  return { hex: hex(color), alpha: color.alpha ?? 1 };
}

export function composite(foreground: string, background: string, opacity: number) {
  const fg = to(foreground, sRGB).coords,
    bg = to(background, sRGB).coords;
  const coords = fg.map((value, i) => (value ?? 0) * opacity + (bg[i] ?? 0) * (1 - opacity)) as Coords;
  return hex({ space: sRGB, coords, alpha: 1 });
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
