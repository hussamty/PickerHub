// Actions shared by every tool. Colors found in one place go to any other through one menu, "Send
// to…", so a palette, a picture or today's colors reach a theme, a gradient or a contrast check the
// same way from everywhere.
import { app, type MenuItem } from "./app.svelte";
import { boards } from "./boards.svelte";
import { ipc } from "./ipc";
import { t } from "./i18n";
import { MAX_NAME, MODES, clip, health, newThemeId } from "./forge";
import { forge } from "./forge.svelte";
import { gradientFrom } from "./gradient";
import { studio } from "./studio.svelte";
import { FORGE_PAGE } from "./tools";
import type { Gradient, Palette, ThemeDocument } from "./types";

export const FORMATS = ["css", "scss", "json", "csv", "txt", "gpl", "tailwind.css", "scale.css", "svg", "ase", "aco"] as const;
const FORMAT_NAMES: Record<(typeof FORMATS)[number], string> = {
  css: "متغيرات CSS",
  scss: "متغيرات SCSS",
  json: "ملف JSON",
  csv: "جدول CSV",
  txt: "ملف نصي",
  gpl: "ملف ألوان GIMP وInkscape",
  "tailwind.css": "إعدادات Tailwind v4",
  "scale.css": "درجات كاملة من كل لون (OKLCH)",
  svg: "رسم SVG بالألوان",
  ase: "ملف ألوان Adobe",
  aco: "ملف ألوان Photoshop",
};
/** The export formats as menu rows: what each file is for, with its extension beside it. */
export const FORMAT_MENU: MenuItem[] = FORMATS.map((f) => ({ label: FORMAT_NAMES[f], hint: "." + (f.includes(".") ? f.split(".").pop() : f) }));

/** Colors on their way from one tool to another. `share` is how much of the whole a color is, when
 *  the source knows it. */
export interface Shade {
  hex: string;
  name?: string;
  share?: number;
}
export interface Source {
  name: string;
  colors: Shade[];
}

export const paletteName = (p: Palette) => (p.collection ? `${p.collection} · ${p.name}` : p.name);

/** Asks which palette, the current one first. "" is a new one, not made yet; null is a change of mind. */
export async function choosePalette(title: string, anchor?: DOMRect, except = "", fresh = true): Promise<string | null> {
  const list = app.ws!.palettes.filter((p) => p.id !== except);
  list.sort((a, b) => Number(b.id === app.paletteId) - Number(a.id === app.paletteId));
  const i = await app.choose(title, [...list.map((p) => ({ label: paletteName(p), raw: true, hint: String(p.colors.length), colors: p.colors.slice(0, 5).map((c) => c.hex) })), ...(fresh ? ["لوحة جديدة…"] : [])], anchor);
  if (i == null) return null;
  return list[i]?.id ?? "";
}
/** Makes a palette and shows nothing: the message says where the colors went. */
export async function newPalette(name: string, hexes: string[], title = "لوحة جديدة"): Promise<boolean> {
  const chosen = await app.prompt(title, name, "اسم اللوحة");
  if (!chosen) return false;
  if (!(await app.edit([{ op: "addPalette", name: chosen, colors: hexes }], "حُفظت اللوحة {0}", { args: [chosen], color: hexes[0] }))) return false;
  app.paletteId = app.ws!.palettes.at(-1)!.id;
  return true;
}
/** Adds colors to a palette, leaving out those it already has, and says so. */
export async function addTo(id: string, hexes: string[]): Promise<boolean> {
  const p = app.ws?.palettes.find((x) => x.id === id);
  if (!p || !hexes.length) return false;
  const have = new Set(p.colors.map((c) => c.hex.toUpperCase()));
  const fresh = [...new Set(hexes.map((h) => h.toUpperCase()))].filter((h) => !have.has(h));
  const add = (list: string[], text: string, args: (string | number)[]) => app.edit([{ op: "addColors", palette: id, hexes: list }], text, { args, color: list.length === 1 ? list[0] : undefined });
  if (!fresh.length) {
    app.toast(hexes.length > 1 ? "كل هذه الألوان موجودة في {0}" : "اللون موجود في {0}", hexes[0], [p.name], {
      label: "إضافة مع ذلك",
      run: () => add(hexes, "أُضيف إلى {0}", [p.name]),
    });
    return false;
  }
  if (fresh.length < hexes.length) return add(fresh, "أُضيف {1} إلى {0}، و{2} موجود من قبل", [p.name, fresh.length, hexes.length - fresh.length]);
  return add(fresh, fresh.length > 1 ? "أُضيفت الألوان ({1}) إلى {0}" : "أُضيف إلى {0}", [p.name, fresh.length]);
}
/** Adds colors to the palette in use or, opened from a control, to the one chosen in its menu. */
export async function addToPalette(hexes: string[], anchor?: DOMRect) {
  if (!hexes.length) return;
  if (!anchor) return void (await addTo(app.palette!.id, hexes));
  const id = await choosePalette("إضافة إلى لوحة", anchor);
  if (id === null) return;
  if (id) await addTo(id, hexes);
  else await newPalette("", hexes);
}

/** Asks for a format and saves colors that are not a saved palette. */
export async function exportColors(name: string, colors: [string, string][], anchor?: DOMRect) {
  const choice = await app.choose("صيغة التصدير", FORMAT_MENU, anchor);
  if (choice == null) return;
  try {
    if (await ipc.exportColors(name, colors, FORMATS[choice])) app.toast("حُفظ الملف");
  } catch (e) { app.fail(e); }
}

/** Sets a color as the contrast pair's text or background and opens the contrast page. */
export function useInContrast(hex: string, role: "fg" | "bg") {
  if (role === "fg") app.contrastFg = hex; else app.contrastBg = hex;
  app.page = 2;
}
/** Every pair of the colors, or the pair itself when there are two. */
export function checkContrast(source: Source) {
  const [a, b] = source.colors;
  if (source.colors.length === 2) {
    app.contrastFg = a.hex;
    app.contrastBg = b.hex;
    app.page = 2;
  } else app.matrix = { name: source.name, colors: source.colors.map((c) => ({ hex: c.hex, name: c.name || c.hex })) };
}

/** Opens a gradient in the editor, asking first when it would replace unsaved work. */
export async function openGradient(gradient: Gradient) {
  if (app.gradientDraft && JSON.stringify(app.gradientDraft) !== app.gradientBaseline) {
    const i = await app.choose("في صفحة التدرج تعديلات غير محفوظة", ["استبدالها", "إلغاء"]);
    if (i !== 0) return;
  }
  app.gradientDraft = gradient;
  app.gradientBaseline = JSON.stringify(gradient);
  app.page = 4;
}

/** Makes a theme from colors and opens it (Rust chooses the roles and repairs the contrast). */
export async function makeTheme(source: Source): Promise<boolean> {
  const id = newThemeId();
  const even = 100 / source.colors.length;
  const seen = new Set<string>();
  const colors = source.colors
    .filter((c) => !seen.has(c.hex) && seen.add(c.hex))
    .slice(0, 16)
    .map((c) => ({ hex: c.hex, percent: c.share ?? even }));
  const name = clip(source.name, MAX_NAME).trim() || t("مظهر جديد");
  if (!(await app.edit([{ op: "createTheme", id, name, source: { kind: "palette", label: name }, colors }]))) return false;
  const made = app.ws?.themes?.find((d) => d.id === id);
  forge.discard();
  forge.open(id, made?.source.natural);
  app.page = FORGE_PAGE;
  if (made) tellMade(made);
  return true;
}
/** What is said of a new theme: how many of its pairs can't be read, in light and in dark, as its page counts them. On a
 *  phone the message covers the tab they are in, so it leads there itself. */
export function tellMade(made: ThemeDocument) {
  const [light, dark] = MODES.map((mode) => health(made, mode).failing);
  if (!light && !dark) return app.toast("أُنشئ المظهر، وكل ألوانه واضحة معاً.");
  app.toast("أُنشئ المظهر. فيه ألوان لا تتضح معاً: {0} في الفاتح و{1} في الداكن.", undefined, [light, dark], {
    label: "عرضها",
    run: () => {
      forge.open(made.id, light && (made.source.natural !== "dark" || !dark) ? "light" : "dark");
      forge.panel = 1;
      app.page = FORGE_PAGE;
    },
  });
}

/** A palette's roles, in Theme Forge: thirteen of them, in light and dark, with their checks and exports. A
 *  palette from before has seven; they keep their colors and the rest are made around them. */
export async function openRoles(p: Palette, role = "") {
  let id = app.ws?.themes?.some((d) => d.id === p.theme) ? p.theme! : "";
  if (!id) {
    if (!p.colors.length && !Object.keys(p.roles).length) return void app.toast("أضف لوناً إلى اللوحة أولاً.");
    id = newThemeId();
    const had = Object.keys(p.roles).length > 0;
    if (!(await app.edit([{ op: "paletteTheme", palette: p.id, id }]))) return;
    app.toast(had ? "ألوان الواجهة للوحة {0} هنا الآن: 13 لوناً للفاتح ومثلها للداكن." : "أُنشئت ألوان الواجهة من لوحة {0}.", undefined, [p.name]);
  }
  forge.discard();
  const made = app.ws?.palettes.find((x) => x.id === p.id);
  forge.open(id, app.ws?.themes?.find((d) => d.id === id)?.source.natural);
  if (made?.themeMode) forge.mode = made.themeMode;
  if (role) forge.role = role;
  forge.editing = !!role && app.compact;
  forge.panel = 0;
  app.page = FORGE_PAGE;
}

/** The most colors a QR code takes (crates/images/src/qr.rs). */
const MAX_CODE = 24;
/** "Send to…": the one menu that takes colors from any tool to any other. */
export async function sendColors(source: Source, anchor?: DOMRect) {
  const { name, colors } = source;
  if (!colors.length) return;
  const hexes = colors.map((c) => c.hex);
  const targets: [MenuItem, () => unknown][] = [
    ["إضافة إلى لوحة…", () => addToPalette(hexes, anchor ?? new DOMRect(innerWidth / 2 - 130, innerHeight / 3, 260, 0))],
    ["حفظ كلوحة جديدة…", () => newPalette(name, hexes)],
    ["معاينتها في تصميم", () => studio.show(name, hexes)],
    ["إضافة إلى لوحة إلهام", () => boards.add([{ kind: hexes.length === 1 ? "color" : "palette", size: hexes.length === 1 ? "small" : "wide", colors: hexes.slice(0, 12), text: name.slice(0, 80) }], "أُضيف إلى {0}")],
    ["إنشاء مظهر", () => makeTheme(source)],
    ["إنشاء تدرج", () => openGradient(gradientFrom(name, hexes))],
    ["فحص التباين", () => checkContrast(source)],
    ["نسخ كل الألوان", () => app.copy(hexes.join("\n"), true)],
    ...(new Set(hexes).size <= MAX_CODE ? [["رمز QR", () => (app.code = { name, colors: [...new Set(hexes)] })] as [MenuItem, () => unknown]] : []),
    ["تصدير…", () => exportColors(name, colors.map((c) => [c.name || c.hex, c.hex]), anchor)],
  ];
  const i = await app.choose("استخدام الألوان في", targets.map(([item]) => item), anchor);
  if (i != null) await targets[i][1]();
}
/** Where a menu opened by this event grows from. */
export const anchorOf = (e: Event) => (e.currentTarget as HTMLElement).getBoundingClientRect();

/** The latest request wins, at most one per frame: for drags that ask Rust for every position. */
export function perFrame<A extends unknown[], R>(fn: (...a: A) => Promise<R>, done: (r: R) => void) {
  let pending: A | null = null, busy = false, revision = 0, frame = 0;
  async function run() {
    frame=0;
    const args=pending; if (!args) return;
    pending=null; busy=true;
    const current=revision;
    try {const result=await fn(...args); if(current===revision)done(result);}
    catch(e){if(current===revision)app.fail(e);}
    finally {busy=false;if(pending)frame=requestAnimationFrame(run);}
  }
  function schedule(...args:A) {
    revision++;pending=args;
    if(!busy&&!frame)frame=requestAnimationFrame(run);
  }
  schedule.cancel=()=>{revision++;pending=null;cancelAnimationFrame(frame);frame=0;};
  return schedule;
}
