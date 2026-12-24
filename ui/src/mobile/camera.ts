// What the camera page works out from pixels: a steady color from a noisy patch, the same color under a
// daylight-white light, and a grey picture small enough to search for a QR code. Averages are taken in linear
// light, as light itself adds up; on the numbers of sRGB they come out too dark.
export type Rgb = [number, number, number];

const linear = (v: number) => (v <= 10.31475 ? v / 3294.6 : ((v / 255 + 0.055) / 1.055) ** 2.4);
const coded = (v: number) => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
const byte = (v: number) => Math.max(0, Math.min(255, Math.round(v)));

/** The color of a patch of RGBA pixels. The darkest and lightest fifth are left out, so a speck of dust, a
 *  glint or the edge of the next thing doesn't tint it. */
export function patch(data: ArrayLike<number>): Rgb {
  const px: { y: number; c: Rgb }[] = [];
  for (let i = 0; i + 3 < data.length; i += 4) {
    const c: Rgb = [linear(data[i]), linear(data[i + 1]), linear(data[i + 2])];
    px.push({ y: 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2], c });
  }
  if (!px.length) return [0, 0, 0];
  px.sort((a, b) => a.y - b.y);
  const cut = Math.floor(px.length / 5);
  const kept = px.slice(cut, px.length - cut);
  return [0, 1, 2].map((k) => coded(kept.reduce((s, p) => s + p.c[k], 0) / kept.length)) as Rgb;
}

/** How much each channel is raised so that `white`, a sheet of paper under this light, comes out neutral.
 *  Null when it can't be one: too dark, or a color of its own rather than a tint of the light. */
export function balance(white: Rgb): Rgb | null {
  const c = white.map(linear);
  const most = Math.max(...c), least = Math.min(...c);
  if (most < 0.08 || least <= 0 || most / least > 4) return null;
  return c.map((v) => most / v) as Rgb;
}
export function balanced(color: Rgb, gains: Rgb | null): Rgb {
  if (!gains) return color;
  const c = color.map((v, k) => linear(v) * gains[k]);
  // One channel past the limit is cut alone only when there is no choice: the others come down with it, so
  // the hue stays.
  const over = Math.max(1, ...c);
  return c.map((v) => coded(v / over)) as Rgb;
}
export const hexOf = (c: Rgb) => "#" + c.map((v) => byte(v).toString(16).padStart(2, "0")).join("").toUpperCase();

/** A step from one reading toward the next: a hand that trembles moves the numbers less than what it points
 *  at does, so small changes are followed slowly and large ones at once. */
export function settle(from: Rgb | null, to: Rgb): Rgb {
  if (!from) return to;
  const off = Math.hypot(...to.map((v, k) => v - from[k]));
  const k = Math.min(1, 0.25 + off / 48);
  return to.map((v, i) => from[i] + (v - from[i]) * k) as Rgb;
}

/** RGBA pixels as grey, a byte to a pixel. */
export function grey(data: ArrayLike<number>): Uint8Array<ArrayBuffer> {
  const out = new Uint8Array(data.length >> 2);
  for (let i = 0, k = 0; k < out.length; i += 4, k++) out[k] = (data[i] * 77 + data[i + 1] * 150 + data[i + 2] * 29) >> 8;
  return out;
}

/** Where a point of the view, from 0 to 1 each way, lies in a frame that covers the view and is cut by it. */
export function inFrame(x: number, y: number, view: { w: number; h: number }, frame: { w: number; h: number }): [number, number] {
  const scale = Math.max(view.w / frame.w, view.h / frame.h);
  const at = (p: number, v: number, f: number) => (f - v / scale) / 2 + (p * v) / scale;
  return [at(x, view.w, frame.w), at(y, view.h, frame.h)];
}
