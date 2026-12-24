// A moodboard as one picture, arranged as it is on the screen and drawn at twice the size.
import { boards } from "./boards.svelte";
import type { BoardItem } from "./boards";
import { inkForHex } from "./color-tools";
import { pixels } from "./gradient";

const SCALE = 2, PAD = 24, RADIUS = 18;
/** Text in lines that fit, as many as there is room for. */
function lines(x: CanvasRenderingContext2D, text: string, width: number, most: number): string[] {
  const out: string[] = [];
  for (const part of text.split("\n")) {
    let line = "";
    for (const word of part.split(" ")) {
      const next = line ? `${line} ${word}` : word;
      if (line && x.measureText(next).width > width) { out.push(line); line = word; } else line = next;
    }
    out.push(line);
  }
  return out.length > most ? [...out.slice(0, most - 1), `${out[most - 1]}…`] : out;
}
export async function boardPng(grid: HTMLElement, items: readonly BoardItem[]): Promise<Blob> {
  const home = grid.getBoundingClientRect();
  const canvas = document.createElement("canvas");
  canvas.width = Math.round((home.width + PAD * 2) * SCALE);
  canvas.height = Math.round((home.height + PAD * 2) * SCALE);
  const x = canvas.getContext("2d")!;
  x.scale(SCALE, SCALE);
  const style = getComputedStyle(grid);
  x.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--canvas").trim() || "#FFFFFF";
  x.fillRect(0, 0, home.width + PAD * 2, home.height + PAD * 2);
  const family = style.fontFamily;
  for (const item of items) {
    const tile = grid.querySelector<HTMLElement>(`[data-id="${item.id}"]`);
    if (!tile) continue;
    const r = tile.getBoundingClientRect();
    const [left, top, w, h] = [r.left - home.left + PAD, r.top - home.top + PAD, r.width, r.height];
    x.save();
    x.beginPath();
    x.roundRect(left, top, w, h, RADIUS);
    x.clip();
    const words = (text: string, size: number, weight: number, color: string, y: number, code = false) => {
      const rtl = /[\u0600-\u06ff]/.test(text);
      x.direction = rtl ? "rtl" : "ltr";
      x.textAlign = "start";
      x.fillStyle = color;
      x.font = `${weight} ${size}px ${code ? "monospace" : family}`;
      x.fillText(text, rtl ? left + w - 16 : left + 16, y);
    };
    if (item.kind === "picture" && item.picture) {
      const url = boards.url(item.picture.file);
      if (url && url !== "missing") {
        const image = new Image();
        image.src = url;
        await image.decode();
        const scale = Math.max(w / image.naturalWidth, h / image.naturalHeight);
        x.drawImage(image, left + (w - image.naturalWidth * scale) / 2, top + (h - image.naturalHeight * scale) / 2, image.naturalWidth * scale, image.naturalHeight * scale);
      }
    } else if (item.kind === "color" && item.colors) {
      x.fillStyle = item.colors[0];
      x.fillRect(left, top, w, h);
      const ink = inkForHex(item.colors[0]);
      if (item.text) words(item.text, 14, 600, ink, top + h - 34);
      words(item.colors[0], 13, 600, ink, top + h - 16, true);
    } else if (item.kind === "palette" && item.colors) {
      const each = w / item.colors.length;
      item.colors.forEach((hex, i) => { x.fillStyle = hex; x.fillRect(left + i * each, top, each + 0.5, h); });
    } else if (item.kind === "gradient" && item.gradient) {
      const [gw, gh] = [Math.round(w * SCALE), Math.round(h * SCALE)];
      const flat = Object.assign(document.createElement("canvas"), { width: gw, height: gh });
      flat.getContext("2d")!.putImageData(new ImageData(pixels(plain(item.gradient), gw, gh), gw, gh), 0, 0);
      x.drawImage(flat, left, top, w, h);
    } else if (item.kind === "note") {
      x.fillStyle = "#FFF6C9";
      x.fillRect(left, top, w, h);
      x.font = `400 15px ${family}`;
      lines(x, item.text ?? "", w - 34, Math.max(1, Math.floor((h - 24) / 23))).forEach((line, i) => words(line, 15, 400, "#26230F", top + 30 + i * 23));
    }
    x.restore();
  }
  return new Promise((done, fail) => canvas.toBlob((b) => (b ? done(b) : fail(new Error("canvas"))), "image/png"));
}
/** A plain copy: canvas code must not hold on to the page's live state. */
function plain<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}
