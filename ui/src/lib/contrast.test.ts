import { describe, expect, it } from "vitest";
import { contrastWCAG21 } from "./color-tools";
import { apcaTarget, fixes, isLargeText, levelFor, nearestFix, ratioNumber, ratioText, requiredRatio } from "./contrast";
import { ratioText as forgeRatioText } from "./forge";

describe("ratios", () => {
  it("never round up to a pass", () => {
    // The audit's case (F3): 4.498 was shown as 4.50 beside "Fail".
    const ratio = contrastWCAG21("#058A25", "#FFFFFF");
    expect(ratio).toBeLessThan(4.5);
    expect(ratioText(ratio)).toBe("4.49:1");
    expect(ratioNumber(ratio, 1)).toBe("4.4");
    expect(ratioText(4.5)).toBe("4.50:1");
    expect(ratioText(21)).toBe("21.00:1");
    expect(ratioText(1)).toBe("1.00:1");
  });
  it("are written the same way in Theme Forge", () => {
    for (const r of [1, 2.999, 3, 4.499999, 4.5, 6.996, 21]) expect(forgeRatioText(r)).toBe(ratioText(r));
  });
});

describe("what a pair must reach", () => {
  it("counts text as large by size and weight", () => {
    expect(isLargeText(24, 400)).toBe(true);
    expect(isLargeText(23.9, 600)).toBe(false);
    expect(isLargeText(18.66, 700)).toBe(true);
    expect(isLargeText(18.66, 600)).toBe(false);
    expect(isLargeText(18, 700)).toBe(false);
  });
  it("asks less of large text and of interface elements", () => {
    expect(requiredRatio("text", "AA", false)).toBe(4.5);
    expect(requiredRatio("text", "AA", true)).toBe(3);
    expect(requiredRatio("text", "AAA", false)).toBe(7);
    expect(requiredRatio("text", "AAA", true)).toBe(4.5);
    expect(requiredRatio("ui", "AA", false)).toBe(3);
    expect(requiredRatio("ui", "AAA", true)).toBe(3);
  });
  it("gives one verdict for the use", () => {
    // The audit's case (F4): 48 px bold passes at 3:1.
    expect(levelFor(3.2, "text", isLargeText(48, 700))).toBe("AA");
    expect(levelFor(3.2, "text", isLargeText(16, 400))).toBe("");
    expect(levelFor(7.1, "text", false)).toBe("AAA");
    expect(levelFor(21, "ui", false)).toBe("AA");
    expect(levelFor(2.99, "ui", false)).toBe("");
  });
  it("advises an APCA level by size and weight, less for larger text", () => {
    expect(apcaTarget("text", 14, 400)).toBe(90);
    expect(apcaTarget("text", 18, 400)).toBe(75);
    expect(apcaTarget("text", 16, 500)).toBe(75);
    expect(apcaTarget("text", 24, 400)).toBe(60);
    expect(apcaTarget("text", 24, 700)).toBe(45);
    expect(apcaTarget("text", 48, 700)).toBe(45);
    expect(apcaTarget("ui", 12, 400)).toBe(30);
  });
});

describe("fixes", () => {
  it("offers both directions for both colors, the least visible first", () => {
    const list = fixes("#6A6A6A", "#7A7A7A", 1, 4.5);
    expect(new Set(list.map((f) => `${f.role}-${f.lighter}`))).toEqual(new Set(["fg-false", "bg-true"]));
    for (const f of list) expect(f.ratio).toBeGreaterThanOrEqual(4.5);
    expect([...list].sort((a, b) => a.delta - b.delta)).toEqual(list);
  });
  it("keeps the background light when it can (C6)", () => {
    // Fixing the background once jumped from white to #505050. Making the text darker is nearer.
    const list = fixes("#9AA5B1", "#FFFFFF", 1, 4.5);
    expect(list[0].role).toBe("fg");
    expect(list[0].lighter).toBe(false);
    expect(list.filter((f) => f.role === "bg").every((f) => !f.lighter)).toBe(true);
  });
  it("goes no further than it must", () => {
    const [best] = fixes("#058A25", "#FFFFFF", 1, 4.5);
    expect(best.ratio).toBeLessThan(4.6);
    expect(best.delta).toBeLessThan(0.01);
  });
  it("leaves a passing pair alone and says when nothing reaches", () => {
    expect(fixes("#000000", "#FFFFFF", 1, 7)).toEqual([]);
    expect(nearestFix("#000000", "#FFFFFF", 1, 7, "fg")).toBe("#000000");
    expect(fixes("#FFFFFF", "#FFFFFF", 0, 4.5)).toEqual([]);
    expect(nearestFix("#FFFFFF", "#FFFFFF", 0, 4.5, "fg")).toBeNull();
  });
  it("measures translucent text as it is seen", () => {
    const fix = nearestFix("#777777", "#FFFFFF", 0.8, 4.5, "fg");
    expect(fix).not.toBeNull();
  });
});
