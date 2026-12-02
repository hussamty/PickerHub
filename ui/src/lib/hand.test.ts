import { describe, expect, it } from "vitest";
import { BOX, HOTSPOT, ORIGIN, mode, outsideClient, place, want } from "./hand";

describe("hand cursor", () => {
  it("reads --hand, treating unknown and unset values as idle", () => {
    expect(want(" pointer")).toBe("pointer");
    expect(want("grab ")).toBe("grab");
    expect(want("")).toBe("idle");
    expect(want(null)).toBe("idle");
    expect(want("crosshair")).toBe("idle");
  });

  it("presses, grips and keeps precision while the button is down", () => {
    expect(mode("idle", false)).toBe("idle");
    expect(mode("idle", true)).toBe("press");
    expect(mode("pointer", false)).toBe("pointer");
    expect(mode("pointer", true)).toBe("press");
    expect(mode("grab", false)).toBe("grab");
    expect(mode("grab", true)).toBe("grabbing");
    expect(mode("precision", true)).toBe("precision");
  });

  it("gives text fields back to the system I-beam", () => {
    expect(mode("text", false)).toBe("hidden");
    expect(mode("text", true)).toBe("hidden");
  });

  it("keeps the fingertip on the pointer with the box on whole pixels", () => {
    // The drawing is shifted by half a unit, so a whole-pixel pointer gives a whole-pixel box…
    expect(Number.isInteger(ORIGIN.x) && Number.isInteger(ORIGIN.y)).toBe(true);
    expect(ORIGIN.x - HOTSPOT.x).toBeGreaterThanOrEqual(6); // …with room for the poses round it.
    expect(BOX - ORIGIN.x + HOTSPOT.x).toBeGreaterThanOrEqual(28 + 6);
    expect(place(100, 50, 1)).toEqual([84, 42]);
    // At 125 % and 150 % the box lands on device pixels, within half a device pixel of the pointer.
    for (const ratio of [1.25, 1.5, 2]) {
      const [x, y] = place(100.4, 50.3, ratio);
      expect(Number.isInteger(Math.round(x * ratio * 1e6) / 1e6)).toBe(true);
      expect(Number.isInteger(Math.round(y * ratio * 1e6) / 1e6)).toBe(true);
      expect(Math.abs(x + ORIGIN.x - 100.4)).toBeLessThanOrEqual(0.5 / ratio + 1e-9);
      expect(Math.abs(y + ORIGIN.y - 50.3)).toBeLessThanOrEqual(0.5 / ratio + 1e-9);
    }
    expect(place(10, 10, 0)).toEqual([-6, 2]);
  });

  it("tells a scrollbar from the content beside it", () => {
    const box = { left: 100, top: 20 };
    // A 200 x 100 client area with a 10 px scrollbar on the right (left to right text)…
    const ltr = { left: 0, top: 0, width: 200, height: 100 };
    expect(outsideClient(150, 60, box, ltr)).toBe(false);
    expect(outsideClient(305, 60, box, ltr)).toBe(true);
    // …and on the left in right-to-left text, where clientLeft includes its width.
    const rtl = { left: 10, top: 0, width: 200, height: 100 };
    expect(outsideClient(105, 60, box, rtl)).toBe(true);
    expect(outsideClient(115, 60, box, rtl)).toBe(false);
  });
});
