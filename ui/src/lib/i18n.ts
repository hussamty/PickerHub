// Arabic is the source language. The English catalog (desktop/Localization.en.json, carried over
// unchanged) maps each Arabic string to its English text; a missing entry shows the Arabic.
import en from "../en.json";
import extra from "./en-extra.json";
import { app } from "./app.svelte";

const catalog: Record<string, string> = { ...(en as Record<string, string>), ...(extra as Record<string, string>) };

export function t(text: string, ...args: (string | number)[]): string {
  return tr(app.language, text, ...args);
}
/** `t` in a given language rather than the interface's: Theme Forge's samples can be read in either. */
export function tr(language: string, text: string, ...args: (string | number)[]): string {
  let out = language === "en" ? (catalog[text] ?? text) : text;
  args.forEach((a, i) => (out = out.replaceAll(`{${i}}`, language === "ar" ? isolate(String(a)) : String(a))));
  return out;
}
/** A color code, a CSS value or a version inside Arabic text keeps its own left-to-right order: without this
 *  #FF5A3C is drawn as FF5A3C#, and 2.1.0-beta.1 as beta.1-2.1.0. */
function isolate(text: string): string {
  return /^[\x20-\x7e]*[#%()/:][\x20-\x7e]*$|^\d+\.\d+\.\d+/.test(text) ? `\u2066${text}\u2069` : text;
}
/** The color name in the interface language, from a describe() result. */
export function colorName(info: { name: string; english: string } | null | undefined): string {
  if (!info) return "";
  return app.language === "en" ? info.english : info.name;
}
export function has(text: string): boolean {
  return text in catalog;
}
