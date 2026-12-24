import { describe, expect, it } from "vitest";
import { balance, balanced, grey, hexOf, inFrame, patch, settle, type Rgb } from "./camera";

const pixels = (...colors: Rgb[]) => colors.flatMap((c) => [...c, 255]);

describe("a color from the camera", () => {
  it("is the patch's own, whatever is stuck to it", () => {
    const clean = Array.from({ length: 81 }, () => [200, 90, 60] as Rgb);
    expect(hexOf(patch(pixels(...clean)))).toBe("#C85A3C");
    const dusty = clean.map((c, i) => (i % 9 === 0 ? ([20, 20, 20] as Rgb) : i % 11 === 0 ? ([255, 255, 255] as Rgb) : c));
    expect(hexOf(patch(pixels(...dusty)))).toBe("#C85A3C");
    expect(patch([])).toEqual([0, 0, 0]);
  });
  it("averages light and not numbers", () => {
    // Half black, half white: the eye sees light grey, not the middle number.
    const [v] = patch(pixels(...Array.from({ length: 40 }, (_, i) => (i % 2 ? [255, 255, 255] : [0, 0, 0]) as Rgb)));
    expect(Math.round(v)).toBe(188);
  });
  it("comes out neutral after white paper was shown under the same light", () => {
    // A warm lamp: paper looks yellowish, and so does a grey card.
    const lamp = (c: Rgb): Rgb => balanced(c, [1, 0.82, 0.5]);
    const gains = balance(lamp([235, 235, 235]))!;
    for (const true_ of [[128, 128, 128], [40, 90, 180], [200, 60, 50]] as Rgb[]) {
      const seen = balanced(lamp(true_), gains);
      seen.forEach((v, k) => expect(Math.abs(v - true_[k])).toBeLessThan(1));
    }
    expect(balanced([10, 20, 30], null)).toEqual([10, 20, 30]);
  });
  it("takes no wall or shadow for paper", () => {
    expect(balance([20, 18, 15])).toBeNull();
    expect(balance([200, 30, 30])).toBeNull();
    expect(balance([250, 0, 0])).toBeNull();
    expect(balance([245, 238, 220])).not.toBeNull();
  });
  it("keeps the hue of what is too bright", () => {
    const [r, g, b] = balanced([250, 200, 100], [2, 2, 2]);
    expect(Math.round(r)).toBe(255);
    expect(g).toBeGreaterThan(b);
    expect(g).toBeLessThan(255);
  });
  it("is steady in the hand and quick to follow", () => {
    const near = settle([100, 100, 100], [104, 100, 100]);
    expect(near[0]).toBeLessThan(102);
    expect(settle([100, 100, 100], [250, 20, 20])).toEqual([250, 20, 20]);
    expect(settle(null, [1, 2, 3])).toEqual([1, 2, 3]);
  });
});

describe("the frame", () => {
  it("turns grey for the QR reader", () => {
    expect([...grey(pixels([0, 0, 0], [255, 255, 255], [255, 0, 0]))]).toEqual([0, 255, 76]);
  });
  it("is read where the finger points, though the view cuts it", () => {
    // A wide frame in a tall view: only its middle third shows.
    const view = { w: 300, h: 600 }, frame = { w: 1920, h: 1080 };
    expect(inFrame(0.5, 0.5, view, frame)).toEqual([960, 540]);
    const [x0, y0] = inFrame(0, 0, view, frame);
    expect([x0, y0]).toEqual([690, 0]);
    const [x1, y1] = inFrame(1, 1, view, frame);
    expect([x1, y1]).toEqual([1230, 1080]);
  });
});
