import { describe, expect, it } from "vitest";
import { cells, map, overlayCss, overlayFor, read, type Backdrop } from "./backdrop";
import { contrastWCAG21 } from "./color-tools";

/** A picture drawn by a function that gives each pixel's color. */
function draw(w: number, h: number, paint: (x: number, y: number) => [number, number, number, number?]): Backdrop {
  const data = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const [r, g, b, a = 255] = paint(x, y);
      data.set([r, g, b, a], (y * w + x) * 4);
    }
  return { w, h, data };
}
const all = (b: Backdrop) => [{ x: 0, y: 0, w: b.w, h: b.h }];

describe("text over a picture", () => {
  it("agrees with the plain ratio on a flat ground", () => {
    const flat = draw(30, 30, () => [0x28, 0x56, 0xb4]);
    const r = read(cells(flat, all(flat)), "#FFFFFF", 1, 4.5)!;
    expect(r.worst.ratio).toBeCloseTo(contrastWCAG21("#FFFFFF", "#2856B4"), 2);
    expect(r.worst.hex).toBe("#2856B4");
    expect(r.passing).toBe(1);
  });
  it("finds the worst place, and says how much passes", () => {
    // Dark, with one pale patch at the lower right.
    const b = draw(120, 60, (x, y) => (x >= 90 && y >= 45 ? [230, 230, 230] : [20, 30, 60]));
    const r = read(cells(b, all(b)), "#FFFFFF", 1, 4.5)!;
    expect(r.worst.ratio).toBeLessThan(1.3);
    expect(r.worst.x).toBeGreaterThan(90);
    expect(r.worst.y).toBeGreaterThan(45);
    expect(r.passing).toBeCloseTo(1 - (30 * 15) / (120 * 60), 2);
  });
  it("reads only the ground under the text", () => {
    const b = draw(120, 60, (x) => (x < 60 ? [255, 255, 255] : [10, 10, 10]));
    const right = cells(b, [{ x: 66, y: 10, w: 40, h: 20 }]);
    expect(read(right, "#FFFFFF", 1, 4.5)!.passing).toBe(1);
    const left = cells(b, [{ x: 6, y: 10, w: 40, h: 20 }]);
    expect(read(left, "#FFFFFF", 1, 4.5)!.worst.ratio).toBeCloseTo(1, 3);
    expect(cells(b, [{ x: 400, y: 10, w: 40, h: 20 }])).toEqual([]);
    expect(read([], "#FFFFFF", 1, 4.5)).toBeNull();
  });
  it("lets one stray pixel decide nothing, and a small patch decide", () => {
    const stray = draw(90, 90, (x, y) => (x === 45 && y === 45 ? [255, 255, 255] : [20, 20, 20]));
    expect(read(cells(stray, all(stray)), "#FFFFFF", 1, 4.5)!.passing).toBe(1);
    const patch = draw(90, 90, (x, y) => (x >= 45 && x < 51 && y >= 45 && y < 51 ? [255, 255, 255] : [20, 20, 20]));
    expect(read(cells(patch, all(patch)), "#FFFFFF", 1, 4.5)!.worst.ratio).toBeCloseTo(1, 3);
  });
  it("takes see-through text and see-through pictures as they are seen", () => {
    const dark = draw(9, 9, () => [0, 0, 0]);
    expect(read(cells(dark, all(dark)), "#FFFFFF", 0.5, 4.5)!.worst.ratio).toBeCloseTo(contrastWCAG21("#808080", "#000000"), 1);
    const clear = draw(9, 9, () => [0, 0, 0, 0]);
    expect(read(cells(clear, all(clear)), "#000000", 1, 4.5)!.worst.ratio).toBeCloseTo(21, 3);
  });
});

describe("an overlay that passes", () => {
  const photo = draw(90, 60, (x, y) => [40 + x * 2, 90 + y * 2, 200 - x]);
  const ground = cells(photo, all(photo));
  it("is the thinnest that does", () => {
    const o = overlayFor(ground, "#FFFFFF", 1, 4.5, "#000000")!;
    expect(read(ground, "#FFFFFF", 1, 4.5, o)!.worst.ratio).toBeGreaterThanOrEqual(4.5);
    expect(read(ground, "#FFFFFF", 1, 4.5, { ...o, alpha: o.alpha - 0.01 })!.worst.ratio).toBeLessThan(4.5);
  });
  it("is none when the color can't help", () => {
    expect(overlayFor(ground, "#FFFFFF", 1, 4.5, "#FFFFFF")).toBeNull();
    expect(overlayFor(ground, "#808080", 1, 7, "#000000")).toBeNull();
  });
  it("can be written as CSS", () => {
    expect(overlayCss({ hex: "#0B2E3A", alpha: 0.46 }, "url(photo.jpg)")).toBe("background: linear-gradient(rgb(11 46 58 / 46%) 0 100%), url(photo.jpg);");
  });
  it("shows where text can go", () => {
    const half = draw(80, 40, (x) => (x < 40 ? [250, 250, 250] : [10, 10, 10]));
    const m = map(half, "#FFFFFF", 1, 4.5, null, 8);
    expect([m.cols, m.rows]).toEqual([10, 5]);
    expect([...m.ok.slice(0, 10)]).toEqual([0, 0, 0, 0, 0, 1, 1, 1, 1, 1]);
  });
});
