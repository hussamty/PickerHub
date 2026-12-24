// A palette as a picture to share: its poster, its name and its five codes. Drawn on a canvas with the
// app's own fonts, at a size that prints well.
import { artUrl } from "./art";
import type { Five } from "./types";

const W = 1600, H = 2000, ART = 1360, PAD = 96;
/** The poster for five colors in one mode: `ground` and `ink` are the page and the text on it. */
export async function posterPng(art: string, seed: string, colors: Five, on: Five, name: string, note: string, dark = false): Promise<Blob> {
  const canvas = document.createElement("canvas");
  canvas.width = W;
  canvas.height = H;
  const x = canvas.getContext("2d")!;
  const tones: Five = dark ? [colors[1], colors[0], colors[2], colors[3], colors[4]] : colors;
  const picture = new Image();
  picture.src = artUrl(art, tones, seed, W, ART);
  await Promise.all([picture.decode(), document.fonts.load("700 96px 'Plus Jakarta Sans'", name), document.fonts.load("700 96px 'Noto Kufi Arabic'", name)]);
  x.fillStyle = tones[0];
  x.fillRect(0, 0, W, H);
  x.drawImage(picture, 0, 0, W, ART);
  const rtl = /[\u0600-\u06ff]/.test(name);
  const start = rtl ? W - PAD : PAD;
  x.direction = rtl ? "rtl" : "ltr";
  x.textAlign = "start";
  x.fillStyle = tones[1];
  const family = "'Plus Jakarta Sans', 'Noto Kufi Arabic', sans-serif";
  let size = 112;
  do x.font = `700 ${(size -= 4)}px ${family}`;
  while (x.measureText(name).width > W - PAD * 2 && size > 40);
  x.fillText(name, start, ART + 158);
  size = 40;
  do x.font = `500 ${(size -= 1)}px ${family}`;
  while (x.measureText(note).width > W - PAD * 2 && size > 22);
  x.fillText(note, start, ART + 232);
  // The codes, each on its own color, in the order they are written in CSS.
  const wide = (W - PAD * 2) / 5;
  x.direction = "ltr";
  x.textAlign = "center";
  colors.forEach((hex, i) => {
    x.fillStyle = hex;
    x.beginPath();
    x.roundRect(PAD + i * wide, ART + 320, wide + (i < 4 ? 1 : 0), 180, i === 0 ? [36, 0, 0, 36] : i === 4 ? [0, 36, 36, 0] : 0);
    x.fill();
    x.fillStyle = on[i];
    x.font = "600 38px 'DejaVu Sans Mono', Menlo, Consolas, monospace";
    x.fillText(hex, PAD + (i + 0.5) * wide, ART + 424);
  });
  x.strokeStyle = tones[1] + "40";
  x.lineWidth = 2;
  x.beginPath();
  x.roundRect(PAD, ART + 320, wide * 5, 180, 36);
  x.stroke();
  return new Promise((done, fail) => canvas.toBlob((b) => (b ? done(b) : fail(new Error("canvas"))), "image/png"));
}
