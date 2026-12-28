import { describe, expect, it } from "vitest";
// A theme exactly as Rust writes it; src/forge/tests.rs keeps it current.
import fixture from "../../../tests/fixtures/theme.json";
// Rust's own lists, read as text, so the names here never fall behind the rules there.
import modRs from "../../../src/forge/mod.rs?raw";
import rulesRs from "../../../src/forge/rules.rs?raw";
import opsRs from "../../../src/forge/ops.rs?raw";
import contrastRs from "../../../src/forge/contrast.rs?raw";
import visionRs from "../../../src/vision.rs?raw";
import en from "../en.json";
import extra from "./en-extra.json";
import {
  ASSIGNABLE,
  CHANGE_NAMES,
  LEVEL_NAMES,
  MAX_NAME,
  MODES,
  MODE_NAMES,
  ORIGIN_NAMES,
  ORIGIN_TEXT,
  ROLES,
  ROLE_GROUPS,
  ROLE_NAMES,
  ROLE_USES,
  RULE_TEXT,
  SCENES,
  Ticket,
  VISIONS,
  WIDTHS,
  WIDTH_NAMES,
  clip,
  deltaWords,
  failingPairs,
  finding,
  findingsIn,
  gridMove,
  health,
  kebab,
  newThemeId,
  nextIndex,
  ofSource,
  openFinding,
  pairIds,
  newSample,
  pairRoles,
  pairsHere,
  pairsOf,
  ratioText,
  revertible,
  safeRepairs,
  seenAs,
  shareText,
  themeInput,
  themeName,
  themeVars,
} from "./forge";
import { PANELS } from "./forge.svelte";
import type { ImageResult, ThemeDocument } from "./types";

const doc = fixture as unknown as ThemeDocument;
const catalog: Record<string, string> = { ...(en as Record<string, string>), ...(extra as Record<string, string>) };

/** The quoted names in one of Rust's `pub const NAME: [&str; N] = [...]` lists. */
function rustList(source: string, name: string): string[] {
  const list = source.match(new RegExp(`pub const ${name}: \\[&str; \\d+\\] = \\[([^\\]]*)\\]`))?.[1];
  if (!list) throw new Error(`Rust has no ${name} list`);
  return [...list.matchAll(/"([^"]+)"/g)].map((m) => m[1]);
}
const sorted = (list: Iterable<string>) => [...list].sort();
const arabic = /[\u0600-\u06FF]/;

describe("image area labels", () => {
  it("keeps small accents visible without overstating their size", () => {
    expect([0, 0.01, 0.3, 3.42, 21.8].map(shareText)).toEqual(["0", "<0.1", "0.3", "3.4", "22"]);
  });
});

describe("names for what Rust decides", () => {
  it("cover exactly Rust's roles, rules, origins and change kinds", () => {
    expect([...ROLES]).toEqual(rustList(modRs, "ROLES"));
    expect([...ASSIGNABLE]).toEqual(rustList(modRs, "ASSIGNABLE"));
    expect(sorted(Object.keys(RULE_TEXT))).toEqual(sorted(rustList(rulesRs, "RULES")));
    expect(sorted(Object.keys(ORIGIN_NAMES))).toEqual(sorted(rustList(modRs, "ORIGINS")));
    expect(sorted(Object.keys(ORIGIN_TEXT))).toEqual(sorted(rustList(modRs, "ORIGINS")));
    expect(sorted(Object.keys(CHANGE_NAMES))).toEqual(sorted(rustList(modRs, "CHANGE_KINDS")));
    expect(sorted(Object.keys(ROLE_NAMES))).toEqual(sorted(ROLES));
    expect(sorted(Object.keys(ROLE_USES))).toEqual(sorted(ROLES));
    expect(sorted(Object.keys(doc.modes))).toEqual(sorted(MODES));
    expect(Number(modRs.match(/pub const MAX_NAME: usize = (\d+);/)?.[1])).toBe(MAX_NAME);
  });
  it("speak of a palette when the theme was made from one", () => {
    const made = { ...doc, source: { ...doc.source, kind: "palette" } } as ThemeDocument;
    const about = [...Object.values(RULE_TEXT), ...Object.values(ORIGIN_NAMES), ...Object.values(ORIGIN_TEXT), "ألوان صورتك", "اللون المأخوذ من صورتك، في الفاتح والداكن"];
    for (const text of about.flatMap((ar) => [ar, catalog[ar]])) {
      expect(ofSource(doc, text)).toBe(text);
      expect(ofSource(made, text)).not.toMatch(/صور|image|picture/i);
    }
    expect(ofSource(made, catalog["ألوان صورتك"])).toBe("Your palette's colors");
  });
  it("put every role in exactly one group", () => {
    expect(sorted(ROLE_GROUPS.flatMap((g) => g.roles))).toEqual(sorted(ROLES));
  });
  it("name every level Rust can give a pair", () => {
    const body = contrastRs.slice(contrastRs.indexOf("pub fn level"), contrastRs.indexOf("\n}\n", contrastRs.indexOf("pub fn level")));
    const levels = [...body.matchAll(/=> "(\w+)"/g)].map((m) => m[1]);
    expect(sorted(levels)).toEqual(sorted(Object.keys(LEVEL_NAMES)));
    for (const f of doc.findings) expect(LEVEL_NAMES[f.level], f.level).toBeTruthy();
  });
  it("list the pairs in the order Rust checks them", () => {
    const block = modRs.slice(modRs.indexOf("pub const PAIRS"));
    const pairs = [...block.slice(0, block.indexOf("];")).matchAll(/pair\("(\w+)", "(\w+)", "\w+"\)/g)].map((m) => `${m[1]}/${m[2]}`);
    expect(pairs).toHaveLength(14);
    expect(pairIds(doc)).toEqual(pairs);
    expect(pairRoles("onPrimary/primary")).toEqual(["onPrimary", "primary"]);
  });
});

describe("English for every word the designer reads", () => {
  it("translates every label, rule and Rust refusal", () => {
    // What Rust says when it refuses an operation; the toast translates it.
    const refusals = [...(opsRs + modRs).matchAll(/ForgeError::new\(\s*"\w+",\s*"([^"]+)"/g)].map((m) => m[1]);
    expect(refusals.length).toBeGreaterThanOrEqual(5);
    const labels = [
      ...Object.values(MODE_NAMES),
      ...Object.values(ROLE_NAMES),
      ...Object.values(ROLE_USES),
      ...Object.values(RULE_TEXT),
      ...Object.values(ORIGIN_NAMES),
      ...Object.values(ORIGIN_TEXT),
      ...Object.values(CHANGE_NAMES),
      ...Object.values(LEVEL_NAMES),
      ...ROLE_GROUPS.map((g) => g.name),
      ...PANELS,
      ...SCENES,
      ...WIDTH_NAMES,
      ...VISIONS,
      ...refusals,
    ].filter((s) => arabic.test(s));
    expect(labels.length).toBeGreaterThan(70);
    expect(labels.filter((s) => !catalog[s])).toEqual([]);
  });
  it("translates every Arabic string in the Theme Forge screens", () => {
    const files = import.meta.glob(["../components/Forge*.svelte", "../pages/ThemeForge.svelte", "./forge.svelte.ts"], {
      query: "?raw",
      import: "default",
      eager: true,
    }) as Record<string, string>;
    expect(Object.keys(files).length).toBeGreaterThanOrEqual(10);
    // The preview's card in the other reading direction is Arabic on purpose in an English interface.
    const other = /^(ملخص المشروع|اكتمل ٧٢٪ من المهام، والمراجعة التالية يوم الأحد\.|٧٢٪ مكتمل|متابعة|التفاصيل)$/;
    const missing: string[] = [];
    for (const [file, text] of Object.entries(files)) {
      const name = file.split("/").pop();
      for (const [, s] of text.matchAll(/"([^"\n]*[\u0600-\u06FF][^"\n]*)"/g)) if (!catalog[s] && !other.test(s)) missing.push(`${name}: ${s}`);
      // Arabic written straight into the markup, or in a template string, would skip the catalog.
      const bare = text
        .replace(/"[^"\n]*"/g, "")
        .replace(/<!--[\s\S]*?-->|\/\*[\s\S]*?\*\//g, "")
        .replace(/\/\/.*$/gm, "");
      if (arabic.test(bare)) missing.push(`${name}: Arabic outside a quoted string`);
    }
    expect(missing).toEqual([]);
  });
  it("keeps every placeholder in the English text", () => {
    const holes = (s: string) => sorted(s.match(/\{\d\}/g) ?? []).join();
    const broken = Object.entries(extra as Record<string, string>).filter(([ar, english]) => holes(ar) !== holes(english));
    expect(broken).toEqual([]);
  });
});

describe("the fixture theme", () => {
  it("reads health per mode and across both", () => {
    expect(health(doc)).toEqual({ total: 28, failing: 2 });
    expect(health(doc, "light")).toEqual({ total: 14, failing: 2 });
    expect(health(doc, "dark")).toEqual({ total: 14, failing: 0 });
    expect(findingsIn(doc, "dark")).toHaveLength(14);
    expect(finding(doc, "light", "muted/background")?.passes).toBe(false);
    expect(finding(doc, "light", "primary/background")?.ratio).toBeGreaterThanOrEqual(4.5);
  });
  it("offers Fix all only what breaks nothing else", () => {
    expect(safeRepairs(doc).map((f) => `${f.mode} ${f.pair}`)).toEqual(["light muted/background", "light muted/surface"]);
    expect(safeRepairs(doc, "dark")).toEqual([]);
    const broken = structuredClone(doc);
    for (const f of broken.findings) for (const s of f.suggestions) s.breaks = ["text/surface"];
    expect(safeRepairs(broken)).toEqual([]);
    expect(health(broken).failing).toBe(2);
  });
  it("narrows the matrix to the pairs below target, in Rust's order", () => {
    expect(failingPairs(doc)).toEqual(["muted/background", "muted/surface"]);
    const passing = structuredClone(doc);
    for (const f of passing.findings) f.passes = true;
    expect(failingPairs(passing)).toEqual([]);
  });
  it("opens the pair chosen, or else the first below target, or none", () => {
    // Chosen: that pair, in the mode asked for, passing or not.
    expect(openFinding(doc, "dark", "text/background")).toMatchObject({ mode: "dark", pair: "text/background", passes: true });
    // Nothing chosen: the first failing pair in the mode on show, then in any mode.
    expect(openFinding(doc, "light", "")).toMatchObject({ mode: "light", pair: "muted/background" });
    expect(openFinding(doc, "dark", "")).toMatchObject({ mode: "light", pair: "muted/background" });
    // A pair the theme does not have counts as nothing chosen.
    expect(openFinding(doc, "light", "nope/nothing")).toMatchObject({ pair: "muted/background" });
    const passing = structuredClone(doc);
    for (const f of passing.findings) f.passes = true;
    expect(openFinding(passing, "light", "")).toBeNull();
    expect(openFinding(passing, "light", "primary/surface")?.pair).toBe("primary/surface");
  });
  it("finds the pairs a role takes part in", () => {
    expect(pairsOf(doc, "light", "primary").map((f) => f.pair)).toEqual(["primary/background", "primary/surface", "onPrimary/primary"]);
    expect(pairsOf(doc, "light", "border")).toEqual([]);
  });
  it("lets only changes still standing be reverted", () => {
    const by = Object.fromEntries(doc.changes.map((c) => [c.id, c]));
    expect(by.c1.kind).toBe("repair");
    expect(revertible(by.c1)).toBe(true);
    expect(by.c2.reverted).toBe(true);
    expect(revertible(by.c2)).toBe(false);
    expect(by.c4.kind).toBe("revert");
    expect(by.c4.reverts).toBe("c2");
    expect(revertible(by.c4)).toBe(false);
    expect(by.c1.follows.map((f) => f.role)).toEqual(["onPrimary"]);
  });
  it("keeps the designer's colors apart from the roles made from them", () => {
    expect(doc.primitives[0].hex).toBe("#F3EBDD");
    expect(doc.primitives.every((p) => p.ramp.length === 11)).toBe(true);
    expect(doc.modes.light.primary.origin).toBe("repaired");
    expect(doc.modes.light.muted.origin).toBe("edited");
    expect(doc.modes.dark.danger.locked).toBe(true);
    // The repaired color is a new value; its source color is unchanged.
    expect(doc.primitives.find((p) => p.id === doc.modes.light.primary.source)?.hex).toBe("#C8553D");
  });
});

describe("preview variables", () => {
  it("names roles the way the exported CSS does", () => {
    expect(kebab("onPrimary")).toBe("on-primary");
    expect(kebab("background")).toBe("background");
  });
  it("gives one custom property per role, in Rust's order", () => {
    const vars = themeVars(doc.modes.light).split("; ");
    expect(vars).toHaveLength(13);
    expect(vars[0]).toBe("--t-background: #F3EBDD");
    expect(vars).toContain("--t-on-primary: #FFFFFF");
    expect(vars).toContain("--t-primary: #B7462F");
    expect(themeVars(undefined)).toBe("");
  });
});

describe("numbers as a designer reads them", () => {
  it("cuts ratios instead of rounding them up into a pass", () => {
    expect(ratioText(4.4999)).toBe("4.49:1");
    expect(ratioText(4.5)).toBe("4.50:1");
    expect(ratioText(4.51)).toBe("4.51:1"); // 4.51 × 100 is 450.99999999999994 in floating point
    expect(ratioText(1.13)).toBe("1.13:1");
    expect(ratioText(3)).toBe("3.00:1");
    expect(ratioText(21)).toBe("21.00:1");
  });
  it("describes how visible a change is", () => {
    expect(deltaWords(0)).toBe("بالكاد يُلاحظ");
    expect(deltaWords(0.0199)).toBe("بالكاد يُلاحظ");
    expect(deltaWords(0.02)).toBe("تغيير طفيف");
    expect(deltaWords(doc.changes[0].delta)).toBe("تغيير طفيف");
    expect(deltaWords(0.05)).toBe("تغيير ملحوظ");
    expect(deltaWords(0.1)).toBe("تغيير كبير");
    for (const d of [0, 0.03, 0.07, 0.2]) expect(catalog[deltaWords(d)]).toBeTruthy();
  });
});

describe("keyboard movement", () => {
  it("moves through a list with Up, Down, Home and End, wrapping around", () => {
    expect(nextIndex(0, 3, "ArrowDown")).toBe(1);
    expect(nextIndex(2, 3, "ArrowDown")).toBe(0);
    expect(nextIndex(0, 3, "ArrowUp")).toBe(2);
    expect(nextIndex(1, 3, "Home")).toBe(0);
    expect(nextIndex(1, 3, "End")).toBe(2);
    expect(nextIndex(1, 3, "Enter")).toBeNull();
    expect(nextIndex(0, 0, "ArrowDown")).toBeNull();
  });
  it("moves across a row along the reading direction", () => {
    expect(nextIndex(0, 3, "ArrowRight")).toBeNull();
    expect(nextIndex(0, 3, "ArrowRight", { across: true })).toBe(1);
    expect(nextIndex(0, 3, "ArrowLeft", { across: true })).toBe(2);
    // Right to left, the next item is on the left.
    expect(nextIndex(0, 3, "ArrowLeft", { across: true, rtl: true })).toBe(1);
    expect(nextIndex(0, 3, "ArrowRight", { across: true, rtl: true })).toBe(2);
  });
  it("moves through the contrast matrix and stops at its edges", () => {
    expect(gridMove(0, 0, 14, 2, "ArrowDown")).toEqual([1, 0]);
    expect(gridMove(0, 0, 14, 2, "ArrowUp")).toBeNull();
    expect(gridMove(13, 1, 14, 2, "ArrowDown")).toBeNull();
    expect(gridMove(0, 0, 14, 2, "ArrowRight")).toEqual([0, 1]);
    expect(gridMove(0, 1, 14, 2, "ArrowRight")).toBeNull();
    expect(gridMove(0, 0, 14, 2, "ArrowLeft", true)).toEqual([0, 1]);
    expect(gridMove(0, 0, 14, 2, "ArrowRight", true)).toBeNull();
    expect(gridMove(5, 1, 14, 2, "Home")).toEqual([5, 0]);
    expect(gridMove(5, 0, 14, 2, "End")).toEqual([5, 1]);
    expect(gridMove(5, 1, 14, 2, "End")).toBeNull();
    expect(gridMove(5, 1, 14, 2, "Tab")).toBeNull();
  });
});

describe("requests that arrive late", () => {
  it("knows the latest request from the ones it replaced", () => {
    const ticket = new Ticket();
    const a = ticket.next();
    const b = ticket.next();
    expect(ticket.current(a)).toBe(false);
    expect(ticket.current(b)).toBe(true);
    ticket.cancel();
    expect(ticket.current(b)).toBe(false);
  });
  it("shows only the latest answer, whatever order they finish in", async () => {
    const ticket = new Ticket();
    const shown: string[] = [];
    const ask = (value: string, ms: number) => {
      const n = ticket.next();
      return new Promise<void>((done) =>
        setTimeout(() => {
          if (ticket.current(n)) shown.push(value);
          done();
        }, ms),
      );
    };
    await Promise.all([ask("first image", 30), ask("second image", 5)]);
    expect(shown).toEqual(["second image"]);
    const late = ask("cancelled", 5);
    ticket.cancel();
    await late;
    expect(shown).toEqual(["second image"]);
  });
});

describe("a new theme", () => {
  it("gets a 32-digit id like the library's other ids", () => {
    expect(newThemeId((bytes) => bytes.map((_, i) => i))).toBe("000102030405060708090a0b0c0d0e0f");
    const id = newThemeId();
    expect(id).toMatch(/^[0-9a-f]{32}$/);
    expect(newThemeId()).not.toBe(id);
  });
  it("is named after the image", () => {
    expect(themeName("sunset_photo-2.png", "New theme")).toBe("sunset photo 2");
    expect(themeName("غروب الشمس.jpeg", "New theme")).toBe("غروب الشمس");
    expect(themeName(".png", "New theme")).toBe("New theme");
    expect(themeName("", "New theme")).toBe("New theme");
    expect(themeName("a".repeat(150) + ".webp", "x")).toHaveLength(MAX_NAME);
  });
  it("fits a long name in what Rust keeps, without splitting a character", () => {
    // Rust and an input's maxlength count UTF-16 units: an emoji is two.
    const name = themeName("🎨".repeat(80) + ".png", "x");
    expect(name).toBe("🎨".repeat(50));
    expect(name.length).toBeLessThanOrEqual(MAX_NAME);
    expect(clip("ab🎨", 3)).toBe("ab");
    expect(clip("abc", 3)).toBe("abc");
  });
  it("sends Rust the colors kept and where they came from, never the picture", () => {
    const result: ImageResult = {
      name: "sunset.png",
      width: 480,
      height: 320,
      previewWidth: 240,
      previewHeight: 160,
      preview: "blob:picture",
      fingerprint: "00ff",
      colors: [
        { hex: "#F3EBDD", percent: 46 },
        { hex: "#2B211C", percent: 18 },
        { hex: "#C8553D", percent: 14 },
      ] as ImageResult["colors"],
    };
    const input = themeInput(result, [true, false, true]);
    expect(input.colors).toEqual([
      { hex: "#F3EBDD", percent: 46 },
      { hex: "#C8553D", percent: 14 },
    ]);
    expect(input.source).toEqual({ kind: "image", label: "sunset.png", fingerprint: "00ff", width: 480, height: 320 });
    expect(JSON.stringify(input)).not.toContain("blob:");
    expect(themeInput({ ...result, fingerprint: undefined }, []).source.fingerprint).toBe("");
    expect(themeInput(result, []).colors).toHaveLength(3);
  });
});

describe("the interactive preview", () => {
  it("offers Rust's color-vision previews, in the order Rust answers them, after typical vision", () => {
    const count = Number(visionRs.match(/const MATRICES: \[\[f64; 9\]; (\d+)\]/)?.[1]);
    expect(count).toBe(4);
    expect(VISIONS).toHaveLength(count + 1);
    expect(VISIONS.slice(1).map((v) => v.match(/\((\w+)\)/)?.[1])).toEqual(["Protanopia", "Deuteranopia", "Tritanopia", "Achromatopsia"]);
  });
  it("has a name for each width, and a phone narrower than a tablet", () => {
    expect(WIDTH_NAMES).toHaveLength(WIDTHS.length);
    expect(WIDTHS[0]).toBe(0);
    expect(WIDTHS[2]).toBeLessThan(WIDTHS[1]);
  });
  it("names the pairs a part is read in: its text on its own fill, or on what lies beneath it", () => {
    const ids = (uses: string[], own: string, under: string) => pairsHere(doc, "light", uses, own, under).map((f) => f.pair);
    // Text on a card, muted text on the page.
    expect(ids(["text"], "", "surface")).toEqual(["text/surface"]);
    expect(ids(["muted"], "", "background")).toEqual(["muted/background"]);
    // A filled button: its ink on its fill; the fill against the page is a shape, not text.
    expect(ids(["primary", "onPrimary"], "primary", "background")).toEqual(["onPrimary/primary"]);
    // A status on a card, accent and focus as graphics on a card.
    expect(ids(["success"], "", "surface")).toEqual(["success/surface"]);
    expect(ids(["accent", "focus"], "", "surface")).toEqual(["accent/surface", "focus/surface"]);
    // Pairs Rust does not check, and roles it does not know, show nothing.
    expect(ids(["border"], "", "surface")).toEqual([]);
    expect(ids(["sparkle"], "", "surface")).toEqual([]);
    // In Rust's order, whatever order the part lists its roles in.
    expect(ids(["text", "muted"], "", "background")).toEqual(["text/background", "muted/background"]);
    expect(ids(["muted", "text"], "", "background")).toEqual(["text/background", "muted/background"]);
    // Each mode answers with its own findings.
    expect(pairsHere(doc, "dark", ["muted"], "", "background")[0].mode).toBe("dark");
  });
  it("shows a simulation without touching the theme's colors", () => {
    const roles = doc.modes.light;
    const seen = seenAs(roles, (hex) => (hex === roles.primary.hex ? "#777777" : hex));
    expect(seen.primary.hex).toBe("#777777");
    expect(seen.primary.generated).toBe(roles.primary.generated);
    expect(seen.text.hex).toBe(roles.text.hex);
    expect(roles.primary.hex).not.toBe("#777777");
  });
  it("starts every preview with sample state of its own", () => {
    const a = newSample();
    a.quantity = 4;
    expect(newSample().quantity).toBe(1);
    expect(newSample().toast).toBe("");
  });
});
