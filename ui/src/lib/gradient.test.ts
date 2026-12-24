import { describe, expect, it } from "vitest";
import { hexToRgb01, rgb01ToHex } from "./color-tools";
import { barCss, gradientCss, gradientFrom, gradientSvg, kindOf, pixels, position, sampler, setKind } from "./gradient";
import type { Gradient } from "./types";

const make = (more: Partial<Gradient> = {}): Gradient => ({ id: "", name: "g", type: "linear", angle: 90, stops: [{ hex: "#0000FF", pos: 0 }, { hex: "#FFFF00", pos: 100 }], ...more });
const at = (g: Gradient, t: number) => {
  const [r, gr, b, a] = sampler(g)(t);
  return [rgb01ToHex(r, gr, b), +a.toFixed(3)];
};

describe("gradients", () => {
  it("write the CSS a browser reads, transparency and conic included", () => {
    const g = make({ stops: [{ hex: "#FF0000", pos: 100, alpha: 50 }, { hex: "#0000FF", pos: 0 }], interpolation: "oklch" });
    expect(gradientCss(g)).toBe("linear-gradient(90deg in oklch, #0000FF 0%, #FF000080 100%)");
    setKind(g, "conic");
    expect(kindOf(g)).toBe("conic");
    expect(g.type).toBe("linear");
    expect(gradientCss(g)).toBe("conic-gradient(from 90deg at center in oklch, #0000FF 0%, #FF000080 100%)");
    setKind(g, "radial");
    expect(gradientCss(g)).toBe("radial-gradient(circle at center in oklch, #0000FF 0%, #FF000080 100%)");
    expect(g.conic).toBeUndefined();
  });
  it("show the blend that is chosen on the bar too (Q3)", () => {
    expect(barCss(make({ interpolation: "oklab" }))).toContain("90deg in oklab");
    expect(barCss(make())).toBe("linear-gradient(90deg, #0000FF 0%, #FFFF00 100%)");
  });
  it("blend as CSS does", () => {
    expect(at(make(), 0.5)).toEqual(["#808080", 1]);
    // The colors WebKitGTK 2.52 draws at each eighth of the way, read from a screenshot.
    const drawn: [string, [string, string], string][] = [
      ["oklch", ["#0000FF", "#FFFF00"], "#005EFF #008DF8 #00B2DF #00CFBC #00E495 #1BF268 #B0FA36"],
      ["oklab", ["#0000FF", "#FFFF00"], "#0053F4 #1D77E7 #4793D8 #6CACC7 #90C2B2 #B5D796 #DAEC6F"],
      ["oklch", ["#808080", "#FF8000"], "#918278 #A18370 #B18367 #C1845D #D18451 #E08342 #F0822E"],
      ["oklch", ["#2856B4", "#FF6B4A"], "#5454BE #7753C1 #9651BC #B251B0 #CC529F #E25588 #F35E6C"],
      ["oklch", ["#13804E", "#FF7ACB"], "#518430 #7D8400 #A48000 #C67A00 #E2732A #F66E61 #FF7196"],
    ];
    for (const [interpolation, [a, b], line] of drawn) {
      const color = sampler(make({ interpolation, stops: [{ hex: a, pos: 0 }, { hex: b, pos: 100 }] }));
      line.split(" ").forEach((hex, i) => {
        const want = hexToRgb01(hex),
          got = color((i + 1) / 8);
        for (let c = 0; c < 3; c++) expect(Math.abs(want[c] - got[c]) * 255, `${interpolation} ${a} ${b} at ${i + 1}/8`).toBeLessThan(2.5);
      });
    }
    // Alpha is multiplied in: a see-through red does not darken what it blends into.
    expect(at(make({ stops: [{ hex: "#FF0000", pos: 0, alpha: 0 }, { hex: "#0000FF", pos: 100 }] }), 0.5)).toEqual(["#0000FF", 0.5]);
    // Before the first stop and after the last one the color holds; two stops in one place are an edge.
    const edge = make({ stops: [{ hex: "#111111", pos: 50 }, { hex: "#EEEEEE", pos: 50 }] });
    expect([at(edge, 0)[0], at(edge, 0.49)[0], at(edge, 0.51)[0]]).toEqual(["#111111", "#111111", "#EEEEEE"]);
  });
  it("place colors where CSS does", () => {
    expect(position(make({ angle: 90 }), 200, 100)(200, 50)).toBeCloseTo(1);
    expect(position(make({ angle: 0 }), 200, 100)(100, 0)).toBeCloseTo(1);
    expect(position(make({ angle: 45 }), 100, 100)(100, 0)).toBeCloseTo(1);
    expect(position(make({ type: "radial" }), 200, 100)(200, 100)).toBeCloseTo(1);
    expect(position(make({ type: "radial", shape: "ellipse" }), 200, 100)(200, 100)).toBeCloseTo(1);
    expect(position(make({ type: "radial", origin: "top" }), 200, 100)(100, 0)).toBeCloseTo(0);
    expect(position(make({ conic: true, angle: 0 }), 100, 100)(100, 50)).toBeCloseTo(0.25);
    expect(position(make({ conic: true, angle: 90 }), 100, 100)(100, 50)).toBeCloseTo(0);
  });
  it("become pictures", () => {
    const data = pixels(make(), 64, 4);
    expect([...data.slice(0, 4)].map((v) => Math.round(v / 16))).toEqual([0, 0, 16, 16]);
    expect(data[63 * 4]).toBeGreaterThan(245);
    expect(gradientSvg(make({ conic: true }))).toBeNull();
    const svg = gradientSvg(make({ interpolation: "oklab", stops: [{ hex: "#FF0000", pos: 0, alpha: 40 }, { hex: "#0000FF", pos: 100 }] }))!;
    expect(svg.match(/<stop /g)!.length).toBe(33);
    expect(svg).toContain('stop-opacity="0.4"');
  });
  it("run through a palette", () => {
    expect(gradientFrom("p", ["#111111", "#222222", "#333333"]).stops.map((s) => s.pos)).toEqual([0, 50, 100]);
    expect(gradientFrom("p", ["#111111"]).stops).toHaveLength(2);
  });
});
