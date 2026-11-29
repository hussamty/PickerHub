import { describe, expect, it } from "vitest";
import { contrastWCAG21 } from "colorjs.io/fn";
import { composite, parseColor, repairPair } from "./color-tools";

describe("sRGB workbench", () => {
  it("accepts picker formats and retains alpha", () => {
    for (const input of ["#f00", "rgb(255 0 0)", "hsl(0 100% 50%)", "oklch(62.796% .25768 29.23)"]) {
      expect(parseColor(input).hex).toBe("#FF0000");
    }
    expect(parseColor("#33669980").alpha).toBeCloseTo(128 / 255);
    expect(composite("#FFFFFF", "#000000", 0.5)).toBe("#808080");
  });
  it("repairs either role and reports unreachable alpha targets", () => {
    for (const role of ["fg", "bg"] as const) {
      const value = repairPair("#777777", "#888888", 1, 4.5, role);
      expect(value).toBeTruthy();
      expect(contrastWCAG21(role === "bg" ? value! : "#888888", role === "fg" ? value! : "#777777")).toBeGreaterThanOrEqual(4.5);
    }
    expect(repairPair("#FFFFFF", "#FFFFFF", 0, 7, "fg")).toBeNull();
  });
});
