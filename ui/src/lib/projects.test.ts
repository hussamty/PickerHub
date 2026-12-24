import { describe, expect, it } from "vitest";
import fixture from "../../../tests/fixtures/theme.json";
import { fileName } from "./ipc";
import { tr } from "./i18n";
import { projectFiles } from "./project-page";
import { fontsIn, lead, projectsIn, size, things, type Project } from "./projects";
import type { Gradient, Palette, ThemeDocument, Workspace } from "./types";

const theme = (more: Partial<ThemeDocument>) => ({ ...(fixture as unknown as ThemeDocument), ...more }) as ThemeDocument;
const palette = (id: string, collection: string, hexes: string[], more: Partial<Palette> = {}): Palette => ({ id, name: `Palette ${id}`, collection, roles: {}, colors: hexes.map((hex, i) => ({ id: `${id}${i}`, name: `color ${i}`, hex, favorite: false })), ...more });
const gradient = (id: string, collection?: string): Gradient => ({ id, name: "Dusk", type: "linear", angle: 90, collection, stops: [{ hex: "#0D2648", pos: 0 }, { hex: "#E7B93F", pos: 100 }] });
const picture = (n: number) => `${String(n).padStart(32, "0")}.jpg`;
const ws = {
  palettes: [palette("a", "Shop", ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B", "#111111"], { theme: "t1" }), palette("b", "", ["#FFFFFF"]), palette("c", "مدونة 10", ["#FFFFFF"]), palette("d", "مدونة 9", [])],
  themes: [theme({ id: "t1", collection: "Shop" }), theme({ id: "t2", name: "Loose" })],
  gradients: [gradient("g1", "Shop"), gradient("g2")],
  boards: [
    {
      id: "b1", name: "Ideas", collection: "Shop",
      items: [
        { id: "1", kind: "picture", size: "wide", picture: { file: picture(1), width: 8, height: 6, name: "Sea: view?" } },
        { id: "2", kind: "picture", size: "small", picture: { file: picture(2), width: 8, height: 6, name: "Sea: view?" } },
        { id: "3", kind: "picture", size: "small", picture: { file: picture(1), width: 8, height: 6 } },
        { id: "4", kind: "note", size: "small", text: "<b>Calm</b> & bold" },
      ],
    },
    { id: "b2", name: "ideas", collection: "Shop", items: [{ id: "1", kind: "picture", size: "small", picture: { file: picture(3), width: 8, height: 6, name: "" } }] },
  ],
} as unknown as Workspace;
const shop = () => projectsIn(ws).find((p) => p.name === "Shop")!;

describe("projects", () => {
  it("gather what shares a name, in the order people read names", () => {
    expect(projectsIn(ws).map((p) => p.name)).toEqual(["مدونة 9", "مدونة 10", "Shop"]);
    const p = shop();
    expect([p.palettes.length, p.themes.length, p.gradients.length, p.boards.length, size(p)]).toEqual([1, 1, 1, 2, 5]);
  });
  it("offer everything that can go in one, but not the roles that go with their palette", () => {
    const all = things(ws);
    expect(all.filter((x) => x.kind === "theme").map((x) => x.id)).toEqual(["t2"]);
    expect(all.find((x) => x.id === "g2")!.project).toBe("");
    expect(all).toHaveLength(4 + 1 + 2 + 2);
  });
  it("are known by their fullest palette, or the next best thing", () => {
    expect(lead(shop())).toEqual(["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B"]);
    expect(lead({ ...shop(), palettes: [] })).toEqual(theme({}).primitives.slice(0, 5).map((p) => p.hex));
    expect(lead({ ...shop(), palettes: [], themes: [], boards: [] })).toEqual(["#0D2648", "#E7B93F"]);
    expect(lead({ name: "x", palettes: [], themes: [], gradients: [], boards: [] })).toEqual([]);
  });
  it("list each font family once, with where it is used", () => {
    const font = { family: "Cairo", style: "Bold", weight: 700, italic: false, generic: "sans-serif", license: "OFL-1.1" };
    const p: Project = { ...shop(), themes: [theme({ typography: { heading: { arabic: font, latin: { ...font, family: "Inter", license: "" } }, body: { arabic: { ...font, style: "Regular" } } } })] };
    expect(fontsIn(p).map((f) => [f.family, f.styles.join(), f.uses.length])).toEqual([["Cairo", "Bold,Regular", 2], ["Inter", "Bold", 1]]);
  });
});

describe("an exported project's page", () => {
  const say = (language: string) => (text: string, ...args: (string | number)[]) => tr(language, text, ...args);
  const made = (p: Project, language: "ar" | "en" = "en") => projectFiles(p, { art: "sun", five: ["#F5F8FC", "#0D2648", "#1C63C7", "#E7B93F", "#D8497B"] }, language, say(language), new Date(2026, 11, 24));
  it("names every file once, in ways any system takes", () => {
    const { pages, places } = made(shop());
    expect(pages.map(([path]) => path)).toEqual(["index.html", "gradients/Dusk.css", "gradients/Dusk.svg"]);
    expect(places).toEqual([
      ["moodboards/Ideas/01 Sea- view-.jpg", picture(1)],
      ["moodboards/Ideas/02 Sea- view-.jpg", picture(2)],
      ["moodboards/ideas 2/01.jpg", picture(3)],
    ]);
    for (const [path] of [...pages, ...places]) for (const part of path.split("/")) expect(fileName(part.replace(/\.[a-z]+$/, ""))).toBe(part.replace(/\.[a-z]+$/, ""));
  });
  it("shows what people wrote and runs none of it", () => {
    const p = { ...shop(), name: `"><script>alert(1)</script>` };
    const html = made(p).pages[0][1];
    expect(html).not.toContain("<script");
    expect(html).not.toContain("<b>Calm");
    expect(html).toContain("&#60;b&#62;Calm&#60;/b&#62; &#38; bold");
    expect(html).not.toMatch(/https?:\/\/(?!www\.w3\.org)/);
  });
  it("is whole in both languages", () => {
    for (const language of ["ar", "en"] as const) {
      const html = made(shop(), language).pages[0][1];
      expect(html).toContain(`<html lang="${language}" dir="${language === "ar" ? "rtl" : "ltr"}">`);
      expect(html).toContain(encodeURIComponent("02 Sea- view-.jpg"));
      for (const hex of ["#1C63C7", "project.json", "WCAG 2"]) expect(html).toContain(hex);
      expect(html).not.toMatch(/undefined|NaN|\[object|\{\d\}/);
      if (language === "en") expect(html.replace(/<style>[\s\S]*?<\/style>/, "")).not.toMatch(/[\u0600-\u06FF]/);
    }
  });
  it("has nothing to say of what isn't there", () => {
    const { pages, places } = projectFiles({ name: "Bare", palettes: [palette("d", "Bare", [])], themes: [], gradients: [], boards: [] }, null, "en", say("en"));
    expect(pages).toHaveLength(1);
    expect(places).toEqual([]);
    expect(pages[0][1]).not.toContain("palettes");
  });
});
