import { describe, expect, it } from "vitest";
import { sharedColors, type Compared } from "./shared-colors";

const picture = (name: string, ...colors: [string, number][]): Compared => ({ name, colors: colors.map(([hex, percent]) => ({ hex, percent })) });

describe("colors that pictures share", () => {
  it("joins colors that look alike, and leaves out what only one picture has", () => {
    const found = sharedColors([
      picture("a", ["#2856B4", 40], ["#F2C14E", 30], ["#11331F", 30]),
      picture("b", ["#2D5CBA", 50], ["#C8553D", 50]),
      picture("c", ["#3060B0", 20], ["#F0BE50", 60], ["#FFFFFF", 20]),
    ]);
    expect(found.map((c) => c.pictures)).toEqual([[0, 1, 2], [0, 2]]);
    expect(["#2856B4", "#2D5CBA", "#3060B0"]).toContain(found[0].hex);
    expect(["#F2C14E", "#F0BE50"]).toContain(found[1].hex);
  });
  it("counts a picture once, however many shades of a color it has", () => {
    expect(sharedColors([picture("a", ["#2856B4", 40], ["#2D5CBA", 30]), picture("b", ["#C8553D", 100])])).toEqual([]);
  });
  it("answers nothing for one picture or none", () => {
    expect(sharedColors([])).toEqual([]);
    expect(sharedColors([picture("a", ["#2856B4", 100])])).toEqual([]);
  });
});
