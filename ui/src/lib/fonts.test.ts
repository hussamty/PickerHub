import { describe, expect, it } from "vitest";
import { best, between, difference, excerpt, fitting, resize, SMALLEST, verdict, weights, within } from "./fonts";
import type { FontCandidate, FontRun, Rect } from "./types";

const candidate = (over: Partial<FontCandidate>): FontCandidate =>
  ({ family: "Cairo", weight: 600, weightRange: [600, 600], wider: 0, heavier: 0, reasons: [], ...over }) as unknown as FontCandidate;
const run = (over: Partial<FontRun>): FontRun => ({ identity: "likely", reasons: [], candidates: [candidate({})], ...over }) as unknown as FontRun;

describe("regions", () => {
  it("stay whole, inside the picture and large enough for a letter", () => {
    expect(within([-20.4, 5.6, 30.2, 2], 200, 100)).toEqual([0, 6, 30, SMALLEST]);
    expect(within([190, 90, 50, 50], 200, 100)).toEqual([150, 50, 50, 50]);
    // A picture smaller than the least region is taken whole.
    expect(within([0, 0, 50, 50], 5, 4)).toEqual([0, 0, 5, 4]);
  });
  it("are drawn from any corner", () => {
    const wanted: Rect = [10, 20, 40, 30];
    expect(between(10, 20, 50, 50, 200, 100)).toEqual(wanted);
    expect(between(50, 50, 10, 20, 200, 100)).toEqual(wanted);
    expect(between(150, 80, 900, 900, 200, 100)).toEqual([150, 80, 50, 20]);
  });
  it("resize from one edge while the other stays", () => {
    const r: Rect = [50, 40, 60, 30];
    expect(resize(r, "e", 10, 99, 200, 100)).toEqual([50, 40, 70, 30]);
    expect(resize(r, "nw", -10, -5, 200, 100)).toEqual([40, 35, 70, 35]);
    // Never past the opposite edge, nor out of the picture.
    expect(resize(r, "w", 500, 0, 200, 100)).toEqual([110 - SMALLEST, 40, SMALLEST, 30]);
    expect(resize(r, "se", 900, 900, 200, 100)).toEqual([50, 40, 150, 60]);
  });
});

it("fits a picture and enlarges a small one only a little", () => {
  expect(fitting(1000, 500, 500, 400)).toBe(0.5);
  expect(fitting(100, 20, 800, 400)).toBe(2);
  expect(fitting(0, 0, 800, 400)).toBe(1);
});
it("starts from the largest line", () => {
  expect(best([])).toBe(-1);
  expect(best([[0, 0, 100, 10], [0, 20, 90, 40], [0, 70, 300, 9]])).toBe(1);
});
it("cuts a specimen between words", () => {
  expect(excerpt("قصير")).toBe("قصير");
  expect(excerpt("Typography is the craft of endowing human language")).toBe("Typography is the craft of endowing");
  expect([...excerpt("🎨".repeat(80))].length).toBe(36);
});

describe("wording", () => {
  it("names a font only when the engine calls it likely", () => {
    expect(verdict(run({}))).toEqual(["الأرجح أنه {0}", ["Cairo"]]);
    expect(verdict(run({ identity: "ambiguous" }))[1]).toEqual([]);
    expect(verdict(run({ identity: "ambiguous", reasons: ["sharedLetterforms"] }))[1]).toEqual(["Cairo"]);
    expect(verdict(run({ identity: "unknown" }))[1]).toEqual([]);
    expect(verdict(run({ identity: "unknown", candidates: [] }))[0]).toBe("لا يوجد لديك خط فيه كل هذه الحروف");
    expect(verdict(run({ identity: "insufficient", candidates: [] }))[1]).toEqual([]);
  });
  it("says how an alternative differs", () => {
    expect(difference(candidate({}))).toEqual(["بالعرض والوزن نفسيهما تقريباً"]);
    expect(difference(candidate({ wider: -5, heavier: 40 }))).toEqual(["أضيق قليلاً", "أثقل بوضوح"]);
  });
  it("shows the uncertainty of a weight", () => {
    expect(weights(candidate({}))).toBe("600");
    expect(weights(candidate({ weightRange: [540.4, 660] }))).toBe("540–660");
  });
});
