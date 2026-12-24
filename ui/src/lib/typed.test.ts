import { describe, expect, it } from "vitest";
import { readTyped } from "./typed";

describe("typed colors", () => {
  it("say when transparency was blended, and offer the solid color (Q5)", () => {
    const typed = readTyped("rgba(255, 0, 0, 0.5)", "#111111")!;
    expect(typed.hex).toBe("#880909");
    expect(typed.notes).toHaveLength(1);
    expect(typed.notes[0]).toMatchObject({ args: ["#111111"], hex: "#FF0000" });
  });
  it("offer the likely reading of a lightness without its percent sign (F1)", () => {
    const typed = readTyped("oklch(70 0.1 200)", "#FFFFFF")!;
    expect(typed.hex).toBe("#FFFFFF");
    expect(typed.notes.at(-1)).toMatchObject({ labelArgs: ["oklch(70% 0.1 200)"], hex: "#40B1B7" });
  });
  it("say when a color had to be brought into sRGB", () => {
    expect(readTyped("color(display-p3 0 1 0)", "#FFFFFF")!.notes).toHaveLength(1);
  });
  it("stay quiet about an ordinary color, and refuse what is not one", () => {
    expect(readTyped("hsl(210 50 40)", "#FFFFFF")).toEqual({ hex: "#336699", notes: [] });
    expect(readTyped("blue-ish", "#FFFFFF")).toBeNull();
  });
});
