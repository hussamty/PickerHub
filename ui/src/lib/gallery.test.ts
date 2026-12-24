import { describe, expect, it } from "vitest";
import palettes from "../../../src/palettes.json";
import { ART, artSvg, dice } from "./art";
import { NO_FILTERS, distanceTo, find, fold } from "./gallery";
import type { CollectionPalette, CollectionSet, Five } from "./types";

const set = palettes as unknown as CollectionSet;
const list = set.palettes.map((p) => ({ ...p, family: "Blue", weight: "mid", on: p.colors })) as CollectionPalette[];
const names = (f: Partial<typeof NO_FILTERS>) => find(list, { ...NO_FILTERS, ...f }, set.editions, (tag) => ({ calm: "هادئ calm", Blue: "أزرق Blue" })[tag] ?? tag).map((p) => p.id);

describe("the gallery's search", () => {
  it("shows everything until something is asked", () => {
    expect(names({})).toHaveLength(120);
  });
  it("finds words in both languages, however they are typed", () => {
    expect(names({ query: "damascus" })).toEqual(["damascus-courtyard"]);
    expect(names({ query: "فنَاء دمشقى" })).toEqual(["damascus-courtyard"]);
    expect(fold("أُمّـة إلى")).toBe("امه الي");
    expect(names({ query: "calm quiet" }).length).toBeGreaterThan(5);
    expect(names({ query: "no such palette" })).toEqual([]);
  });
  it("combines filters", () => {
    const both = names({ mood: "calm", use: "interior" });
    expect(both.length).toBeGreaterThan(3);
    expect(both.length).toBeLessThan(names({ mood: "calm" }).length);
    expect(names({ edition: "wild", mood: "vivid" }).every((id) => list.find((p) => p.id === id)!.edition === "wild")).toBe(true);
  });
  it("puts the palettes that have a color first", () => {
    const blue = names({ near: "#1C63C7" });
    expect(blue[0]).toBe("sidi-bou-said");
    expect(blue.length).toBeGreaterThan(3);
    expect(blue.length).toBeLessThan(60);
    expect(distanceTo("#1C63C7", list.find((p) => p.id === "sidi-bou-said")!.colors)).toBeCloseTo(0, 6);
  });
});

describe("posters", () => {
  it("are the same every time, and different from palette to palette", () => {
    const five = list[0].colors as Five;
    for (const kind of ART) {
      expect(artSvg(kind, five, "a")).toBe(artSvg(kind, five, "a"));
      expect(artSvg(kind, five, "a")).not.toBe(artSvg(kind, five, "b"));
    }
    const r = dice("x"), q = dice("x");
    expect([r(), r(), r()]).toEqual([q(), q(), q()]);
  });
  it("use the palette's five colors and nothing else, at any size", () => {
    for (const p of list) for (const [w, h] of [[400, 500], [640, 520], [900, 300]]) {
      const svg = artSvg(p.art, p.colors, p.id, w, h);
      expect(svg).not.toMatch(/NaN|undefined|Infinity/);
      const used = new Set([...svg.matchAll(/#[0-9A-Fa-f]{6}/g)].map((m) => m[0]));
      expect([...used].every((c) => p.colors.includes(c)), `${p.id} ${[...used]}`).toBe(true);
      expect(used.size, `${p.id} at ${w}x${h} shows ${used.size} colors`).toBe(5);
    }
  });
});
