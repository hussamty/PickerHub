import { describe, expect, it } from "vitest";
import { boardColors, moved, nextSize, sizeFor, type BoardItem } from "./boards";

const picture = (id: string, size: BoardItem["size"], ...colors: [string, number][]): BoardItem => ({ id, kind: "picture", size, picture: { file: "x", width: 1, height: 1, colors: colors.map(([hex, percent]) => ({ hex, percent })) } });

describe("moodboards", () => {
  it("give a picture a shape near its own", () => {
    expect([sizeFor(1600, 900), sizeFor(900, 1600), sizeFor(1000, 900), sizeFor(10, 0)]).toEqual(["wide", "tall", "small", "wide"]);
    expect(["small", "wide", "tall", "large"].map((s) => nextSize(s as never))).toEqual(["wide", "tall", "large", "small"]);
  });
  it("move one thing and keep the rest in order", () => {
    expect(moved(["a", "b", "c", "d"], 0, 2)).toEqual(["b", "c", "a", "d"]);
    expect(moved(["a", "b", "c", "d"], 3, 0)).toEqual(["d", "a", "b", "c"]);
    expect(moved(["a", "b"], 0, 99)).toEqual(["b", "a"]);
  });
  it("come down to colors that differ, the heaviest first", () => {
    const items = [picture("a", "large", ["#1B3A5C", 70], ["#1D3C5E", 20], ["#E8A33D", 10]), picture("b", "small", ["#F2EDE4", 80], ["#C8452E", 20])];
    const found = boardColors(items, 4);
    expect(found.map((c) => c.hex)).toEqual(["#1B3A5C", "#F2EDE4", "#E8A33D", "#C8452E"]);
    expect(found[0].share).toBeGreaterThan(60);
    expect(found.reduce((s, c) => s + c.share, 0)).toBeCloseTo(100, 5);
  });
  it("keep a color put there by hand, however many pictures there are", () => {
    const greys = Array.from({ length: 5 }, (_, i) => picture(String(i), "small", ["#8A8A88", 60], ["#4A4A49", 40]));
    const found = boardColors([...greys, { id: "c", kind: "color", size: "small", colors: ["#D8497B"] }], 3).map((c) => c.hex);
    expect(found).toContain("#D8497B");
  });
  it("have none when there is nothing to take them from", () => {
    expect(boardColors([])).toEqual([]);
    expect(boardColors([{ id: "n", kind: "note", size: "small", text: "x" }, { id: "z", kind: "hologram", size: "small" }])).toEqual([]);
  });
});
