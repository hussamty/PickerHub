import { describe, expect, it } from "vitest";
import { readColor } from "./css-color";
// The table both readers are held to: src/css_color.rs reads the same file.
import table from "../../../tests/fixtures/css-colors.json";

describe("reading a color as people paste it", () => {
  it.each(table.valid as { text: string; hex: string; alpha: number; clipped?: boolean; meant?: { text: string; hex: string } }[])(
    "reads $text",
    ({ text, hex, alpha, clipped, meant }) => {
      const color = readColor(text);
      expect(color).not.toBeNull();
      expect(color!.hex).toBe(hex);
      expect(color!.alpha).toBeCloseTo(alpha, 4);
      expect(color!.clipped ?? false).toBe(clipped ?? false);
      expect(color!.meant).toEqual(meant);
      if (meant) expect(readColor(meant.text)?.hex).toBe(meant.hex);
    },
  );
  it.each(table.invalid)("refuses %j", (text) => expect(readColor(text)).toBeNull());
});
