import { describe, expect, it } from "vitest";
import { composite, contrastAPCA, contrastWCAG21, deltaEOK, oklch } from "./color-tools";
import { readColor } from "./css-color";
// The reference both implementations are held to: src/color.rs reads the same file.
import reference from "../../../tests/fixtures/contrast.json";

describe("sRGB workbench", () => {
  it("accepts picker formats and retains alpha", () => {
    for (const input of ["#f00", "rgb(255 0 0)", "hsl(0 100% 50%)", "oklch(62.796% .25768 29.23)"]) {
      expect(readColor(input)?.hex).toBe("#FF0000");
    }
    expect(readColor("#33669980")?.alpha).toBeCloseTo(128 / 255);
    expect(composite("#FFFFFF", "#000000", 0.5)).toBe("#808080");
  });
  it("matches APCA, OKLCH and deltaEOK accurately", () => {
    expect(contrastAPCA("#FFFFFF", "#172D46")).toBeCloseTo(100.5338, 2);
    expect(contrastAPCA("#172D46", "#FFFFFF")).toBeCloseTo(-103.5692, 2);
    const [l, c, h] = oklch("#FF0000");
    expect(l).toBeCloseTo(0.62796, 4);
    expect(c).toBeCloseTo(0.25768, 4);
    expect(h).toBeCloseTo(29.234, 2);
    expect(deltaEOK("#000000", "#FFFFFF")).toBeGreaterThan(0.9);
  });
});

describe("contrast reference shared with Rust", () => {
  it("gives the same WCAG ratio and APCA Lc as the Theme Forge engine", () => {
    expect(reference.pairs.length).toBeGreaterThan(10);
    for (const pair of reference.pairs) {
      expect(contrastWCAG21(pair.foreground, pair.background)).toBeCloseTo(pair.wcag, 5);
      expect(contrastAPCA(pair.background, pair.foreground)).toBeCloseTo(pair.apca, 5);
    }
  });
});
