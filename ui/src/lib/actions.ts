// Actions shared by several pages.
import { app, type MenuItem } from "./app.svelte";
import { ipc } from "./ipc";

export const FORMATS = ["css", "scss", "json", "csv", "txt", "gpl", "tailwind.css", "scale.css", "svg", "ase", "aco"] as const;
const FORMAT_NAMES: Record<(typeof FORMATS)[number], string> = {
  css: "متغيرات CSS",
  scss: "متغيرات SCSS",
  json: "ملف JSON",
  csv: "جدول CSV",
  txt: "ملف نصي",
  gpl: "لوحة GIMP وInkscape",
  "tailwind.css": "سمة Tailwind v4",
  "scale.css": "سلّم درجات OKLCH",
  svg: "عينات SVG",
  ase: "تبادل عينات Adobe",
  aco: "عينات Photoshop",
};
/** The export formats as menu rows: what each file is for, with its extension beside it. */
export const FORMAT_MENU: MenuItem[] = FORMATS.map((f) => ({ label: FORMAT_NAMES[f], hint: "." + (f.includes(".") ? f.split(".").pop() : f) }));

/** Adds colors to the palette selected on the library page. */
export async function addToPalette(hexes: string[]) {
  const p = app.palette;
  if (!p || hexes.length === 0) return;
  await app.edit([{ op: "addColors", palette: p.id, hexes }], hexes.length > 1 ? "أُضيفت الألوان إلى اللوحة" : "أُضيفت إلى اللوحة الحالية");
}

/** Asks for a format and saves colors that are not a saved palette. */
export async function exportColors(name: string, colors: [string, string][]) {
  const choice = await app.choose("صيغة التصدير", FORMAT_MENU);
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

export const isHex = (s: string) => /^#?[0-9a-f]{6}$/i.test(s.trim());
export const normalHex = (s: string) => ("#" + s.trim().replace(/^#/, "")).toUpperCase();
