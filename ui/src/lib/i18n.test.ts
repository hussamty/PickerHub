// Arabic is the source language: a text without an English one shows its Arabic in the English interface. So every
// Arabic text the apps can say, in the interface or from Rust, has its entry in en.json or en-extra.json.
import { describe, expect, it } from "vitest";
import en from "../en.json";
import extra from "./en-extra.json";

const catalog = { ...en, ...extra } as Record<string, string>;
const interfaceCode = import.meta.glob<string>(["../**/*.svelte", "../**/*.ts", "!../**/*.test.ts"], { query: "?raw", import: "default", eager: true });
const rust = import.meta.glob<string>(["../../../{src,src-tauri/src,mobile/src}/**/*.rs", "../../../crates/*/src/**/*.rs"], { query: "?raw", import: "default", eager: true });
/** Files with both languages side by side, and one with letters to draw. */
const BOTH = /\/(PaletteScene\.svelte|Region\.svelte|names\.rs|old_names\.rs|tests\.rs|face\.rs)$/;
/** Single texts with their English beside them: samples of type, the weekly edition, and the words about a picture that
 *  a palette's theme trades for its own (forge.ts). */
const BESIDE = ["لون يبقى في الذاكرة", "كل لون هنا خرج من صورتك.", "كل أسبوع", "سبع لوحات جديدة كل أسبوع.", "صورتك", "لوحتك", "اللوحة"];
const ARABIC = /[\u0620-\u064a]/;

const lines = (code: string) => code.replace(/<!--[\s\S]*?-->/g, "").replace(/^\s*(\/\/|\/?\*).*$/gm, "").replace(/\s\/\/\s.*$/gm, "");
const plain = (text: string) => text.replaceAll('\\"', '"').replaceAll("\\n", "\n");

/** What stands in double quotes, but for a quoted attribute with an expression in it. */
const quoted = (code: string) => [...code.matchAll(/"((?:[^"\\\n]|\\.)*)"/g)].map((m) => m[1]).filter((x) => !/\{(?!\d\})/.test(x));
/** What `t()` is given in single quotes, as it is inside an attribute: t('…'), t(x ? '…' : '…'). */
const handed = (code: string) => [...code.matchAll(/\bt\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g)].flatMap((m) => [...m[1].matchAll(/'((?:[^'\\\n]|\\.)*)'/g)].map((x) => x[1]));

/** Shorter than three letters it is a letter on show, not a text. */
const missing = (files: Record<string, string>, texts: (code: string) => string[]) =>
  Object.entries(files).filter(([file]) => !BOTH.test(file)).flatMap(([file, code]) => {
    const said = new Set(texts(lines(code)).map(plain));
    return [...said].filter((x) => ARABIC.test(x) && x.length > 2 && !(x in catalog) && !BESIDE.includes(x)).map((x) => `${file.split("/").pop()}: ${x}`);
  });

describe("the English interface", () => {
  it("has a text for everything the interface says", () => {
    expect(Object.keys(interfaceCode).length).toBeGreaterThan(90);
    expect(missing(interfaceCode, (code) => [...quoted(code), ...handed(code)])).toEqual([]);
  });
  it("has a text for everything Rust answers", () => {
    const files = Object.fromEntries(Object.entries(rust).map(([file, code]) => [file, code.split(/#\[cfg\((?:all\()?test/)[0]]));
    expect(Object.keys(files).length).toBeGreaterThan(50);
    expect(missing(files, quoted)).toEqual([]);
  });
  it("keeps every {0} of the Arabic", () => {
    const parts = (text: string) => [...new Set(text.match(/\{\d\}/g))].sort().join();
    expect(Object.entries(catalog).filter(([ar, english]) => parts(ar) !== parts(english)).map(([ar]) => ar)).toEqual([]);
  });
});
