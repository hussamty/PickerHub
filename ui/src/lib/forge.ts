// Theme Forge in the interface: names for what Rust decides, and the small pure helpers the page
// and its tests share. Rust owns every rule, check and repair (src/forge); nothing here changes a
// theme. Labels are Arabic source text, translated where they are shown (t()).
import type { ImageResult, ThemeChange, ThemeDocument, ThemeFinding, ThemeSource, ThemeToken } from "./types";

export const MODES = ["light", "dark"] as const;
export type Mode = (typeof MODES)[number];
export const MODE_NAMES: Record<string, string> = { light: "فاتح", dark: "داكن" };

/** Every role, in the order Rust shows and exports them. */
export const ROLES = [
  "background",
  "surface",
  "border",
  "text",
  "muted",
  "primary",
  "onPrimary",
  "accent",
  "onAccent",
  "focus",
  "success",
  "warning",
  "danger",
] as const;
/** Roles that can be pointed at one of the image's colors; the others follow one of these. */
export const ASSIGNABLE: readonly string[] = ["background", "text", "primary", "accent", "success", "warning", "danger"];
/** The roles as a designer groups them. */
export const ROLE_GROUPS = [
  { name: "الصفحة", roles: ["background", "surface", "border"] },
  { name: "النص", roles: ["text", "muted"] },
  { name: "العلامة", roles: ["primary", "onPrimary", "accent", "onAccent", "focus"] },
  { name: "الحالات", roles: ["success", "warning", "danger"] },
] as const;
export const ROLE_NAMES: Record<string, string> = {
  background: "الخلفية",
  surface: "السطح",
  border: "الحدود",
  text: "النص",
  muted: "النص الثانوي",
  primary: "الأساسي",
  onPrimary: "النص على الأساسي",
  accent: "التمييز",
  onAccent: "النص على التمييز",
  focus: "التركيز",
  success: "النجاح",
  warning: "التحذير",
  danger: "الخطر",
};
/** Where each role is used, in one line. */
export const ROLE_USES: Record<string, string> = {
  background: "لون الصفحة نفسها",
  surface: "البطاقات والقوائم فوق الصفحة",
  border: "الحدود والفواصل وأطر الحقول",
  text: "العناوين والنص الأساسي",
  muted: "الشروح والتلميحات",
  primary: "الأزرار والروابط الرئيسية",
  onPrimary: "النص والأيقونات على اللون الأساسي",
  accent: "الرسوم والعناصر المميزة",
  onAccent: "النص على لون التمييز",
  focus: "حلقة التركيز حول العنصر النشط",
  success: "رسائل النجاح",
  warning: "التحذيرات",
  danger: "الأخطاء والإجراءات الخطرة",
};
/** Each rule code Rust writes on a token (src/forge/rules.rs, RULES), said in plain words. */
export const RULE_TEXT: Record<string, string> = {
  lightestNeutral: "أفتح لون محايد في صورتك، لتبقى الصفحة هادئة.",
  darkestNeutral: "أغمق لون محايد في صورتك.",
  quietMainColor: "لا ألوان محايدة في صورتك، فاستُخدم لونها الأكبر بعد تهدئته حتى يقارب الرمادي.",
  besideBackground: "خطوة صغيرة في الإضاءة عن الخلفية، بدرجتها نفسها، لتبرز البطاقات عن الصفحة.",
  quietBackground: "درجة الخلفية بخطوة أوضح، لتظهر الحدود دون أن تزاحم المحتوى.",
  softerText: "لون النص نفسه أخف قليلاً، للنصوص الثانوية.",
  mostColorful: "أكثر ألوان صورتك حيوية، مع مراعاة مساحته فيها حتى لا تغلب نقطة صغيرة لون العلامة.",
  noColor: "لا ألوان زاهية في صورتك، فاستُخدم أغمق لون محايد.",
  distinctColor: "أكثر الألوان الباقية حيوية، ويبعد عن الأساسي 30 درجة على الأقل في عجلة الألوان.",
  nextColor: "ثاني أكثر الألوان حيوية في صورتك.",
  primaryVariant: "لا لون آخر في صورتك، فاستُخدم الأساسي بإضاءة مختلفة.",
  imageHue: "اللون المناسب من صورتك نفسها: الأخضر أو الكهرماني أو الأحمر.",
  standardHue: "درجة قياسية: صورتك لا تحوي لوناً مناسباً لا يشبه الأساسي أو التمييز، والحالة يجب ألا تبدو كزر.",
  primaryFocus: "بدرجة اللون الأساسي، ليبدو التركيز جزءاً من العلامة.",
  standardFocus: "أزرق قياسي: الأساسي قريب من لون الخطر، وقد يبدو الحقل المركّز كأنه حقل فيه خطأ.",
  chosen: "اخترت هذا اللون من صورتك لهذا الدور.",
  bestInk: "أبيض أو شبه أسود، أيهما أوضح على اللون تحته. يتبعه تلقائياً إن تغيّر.",
};
export const ORIGIN_NAMES: Record<string, string> = { source: "من الصورة", derived: "مشتق", repaired: "مُصلح", edited: "معدّل" };
export const ORIGIN_TEXT: Record<string, string> = {
  source: "لون صورتك كما هو تماماً.",
  derived: "درجة لون صورتك بإضاءة تناسب هذا الدور في هذا الوضع.",
  repaired: "عُدّلت إضاءته ليحقق التباين المطلوب، وبقيت درجته.",
  edited: "عدّلته بنفسك.",
};
export const CHANGE_NAMES: Record<string, string> = {
  repair: "إصلاح تباين",
  edit: "تعديل يدوي",
  assign: "تغيير لون المصدر",
  reset: "إعادة إلى لون القاعدة",
  revert: "تراجع عن تغيير",
};
/** A WCAG level as a designer reads it. Never a color alone: the page shows an icon beside it. */
export const LEVEL_NAMES: Record<string, string> = {
  AAA: "AAA",
  AA: "AA",
  AA18: "للنص الكبير فقط",
  UI: "يكفي للرسوم والعناصر",
  fail: "أقل من المطلوب",
};

/** The texts here speak of a picture. A theme made from a palette says "palette" in its place, in either
 *  language, and has no shares to tell: its colors came as equals. */
export const fromPalette = (doc: ThemeDocument) => doc.source.kind === "palette";
export const ofSource = (doc: ThemeDocument, text: string) =>
  fromPalette(doc) ? text.replaceAll("صورتك", "لوحتك").replaceAll("الصورة", "اللوحة").replaceAll("image", "palette") : text;

export const roleName = (role: string) => ROLE_NAMES[role] ?? role;
export function pairRoles(pair: string): [string, string] {
  const [fg = "", bg = ""] = pair.split("/");
  return [fg, bg];
}
/** "onPrimary" → "on-primary", as the exported CSS names it. */
export const kebab = (role: string) => role.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());

/** A mode's roles as CSS custom properties (`--t-on-primary: #FFFFFF; …`), for the live preview. */
export function themeVars(roles: Record<string, ThemeToken> | undefined): string {
  if (!roles) return "";
  return ROLES.filter((r) => roles[r]).map((r) => `--t-${kebab(r)}: ${roles[r].hex}`).join("; ");
}

/** A mode's roles with every color as `see` shows it: the interactive preview's color-vision
 *  simulation, worked out by Rust (src/vision.rs). For display only; the theme keeps its colors. */
export function seenAs(roles: Record<string, ThemeToken>, see: (hex: string) => string): Record<string, ThemeToken> {
  return Object.fromEntries(Object.entries(roles).map(([role, token]) => [role, { ...token, hex: see(token.hex) }]));
}

/** What the samples remember while the preview is open: one state for every pane, so both modes
 *  answer the same interaction. Never saved; closing the preview lets it go. */
export interface SampleState {
  month: number;
  lastYear: boolean;
  section: number;
  query: string;
  project: number;
  notes: boolean;
  unread: number;
  area: number;
  email: string;
  dirty: boolean;
  frequency: number;
  digest: boolean;
  mentions: boolean;
  submitted: boolean;
  confirm: boolean;
  quantity: number;
  added: boolean;
  /** The image color chosen for the sample product; -1 for the one the primary role came from. */
  cover: number;
  wished: boolean;
  large: boolean;
  saved: boolean;
  more: boolean;
  /** A short message at the foot of the sample, by its source text; empty when there is none. */
  toast: string;
}
export const newSample = (): SampleState => ({
  month: 5,
  lastYear: true,
  section: 0,
  query: "",
  project: -1,
  notes: false,
  unread: 2,
  area: 0,
  email: "",
  dirty: false,
  frequency: 1,
  digest: true,
  mentions: false,
  submitted: false,
  confirm: false,
  quantity: 1,
  added: false,
  cover: -1,
  wished: false,
  large: false,
  saved: false,
  more: false,
  toast: "",
});

/** The interactive preview's sample screens. */
export const SCENES = ["لوحة المتابعة", "الإعدادات", "المتجر", "قراءة بلغتين", "حالات العناصر"] as const;
/** The preview's widths in CSS pixels: the stage's own width, a tablet and a phone. */
export const WIDTHS = [0, 768, 390] as const;
export const WIDTH_NAMES = ["سطح المكتب", "جهاز لوحي", "هاتف"] as const;
/** Typical vision, then Rust's color-vision previews in the order `visions` answers them. */
export const VISIONS = ["رؤية عادية", "عمى الأحمر (Protanopia)", "عمى الأخضر (Deuteranopia)", "عمى الأزرق (Tritanopia)", "عمى الألوان الكلي (Achromatopsia)"] as const;

/** The pairs Rust checks that one part of the preview shows, in Rust's order. A part names the
 *  roles it paints (`uses`), the role it fills itself with, if any (`own`), and the role painted
 *  beneath it (`under`): its text, icons and lines are read on its own fill, or else on what lies
 *  beneath it. A fill against the page is a shape, not text, and Rust's pairs measure text, so it is
 *  left out, as are pairs Rust does not check. */
export function pairsHere(doc: ThemeDocument, mode: string, uses: readonly string[], own: string, under: string): ThemeFinding[] {
  const ground = own || under;
  const wanted = new Set(uses.filter((role) => role !== own).map((role) => `${role}/${ground}`));
  return findingsIn(doc, mode).filter((f) => wanted.has(f.pair));
}

/** Label extracted areas consistently, even when a tiny accent occupies less than 1%. */
export function shareText(percent: number): string {
  if (percent > 0 && percent < 0.1) return "<0.1";
  return String(percent >= 10 ? Math.round(percent) : Math.round(percent * 10) / 10);
}

export { ratioText } from "./contrast";
/** How visible a change is, from its OKLab distance (about 0.02 is the smallest step people see). */
export function deltaWords(delta: number): string {
  if (delta < 0.02) return "بالكاد يُلاحظ";
  if (delta < 0.05) return "تغيير طفيف";
  if (delta < 0.1) return "تغيير ملحوظ";
  return "تغيير كبير";
}

export const findingsIn = (doc: ThemeDocument, mode: string) => doc.findings.filter((f) => f.mode === mode);
export const finding = (doc: ThemeDocument, mode: string, pair: string) =>
  doc.findings.find((f) => f.mode === mode && f.pair === pair);
/** How many pairs pass in a mode, or across every mode. */
export function health(doc: ThemeDocument, mode?: string): { total: number; failing: number } {
  const list = mode ? findingsIn(doc, mode) : doc.findings;
  return { total: list.length, failing: list.filter((f) => !f.passes).length };
}
/** Failing pairs that "Fix all" can repair without making another pair fail. */
export function safeRepairs(doc: ThemeDocument, mode?: string): ThemeFinding[] {
  return doc.findings.filter((f) => !f.passes && (!mode || f.mode === mode) && f.suggestions.some((s) => s.breaks.length === 0));
}
/** The pairs a role takes part in, in one mode. */
export const pairsOf = (doc: ThemeDocument, mode: string, role: string) =>
  findingsIn(doc, mode).filter((f) => f.foreground === role || f.background === role);
/** The pair ids, in the order Rust checks them. */
export function pairIds(doc: ThemeDocument): string[] {
  const seen: string[] = [];
  for (const f of doc.findings) if (!seen.includes(f.pair)) seen.push(f.pair);
  return seen;
}
/** The pairs below target in at least one mode, in the order Rust checks them. */
export const failingPairs = (doc: ThemeDocument) => pairIds(doc).filter((p) => doc.findings.some((f) => f.pair === p && !f.passes));
/** The pair whose details are open in the matrix: the one chosen, in `mode`, or else the first pair
 *  below target (in `mode` first, then in any mode). None when nothing was chosen and every pair
 *  passes: the matrix then opens closed. */
export function openFinding(doc: ThemeDocument, mode: string, pair: string): ThemeFinding | null {
  const chosen = pair ? finding(doc, mode, pair) : undefined;
  return chosen ?? findingsIn(doc, mode).find((f) => !f.passes) ?? doc.findings.find((f) => !f.passes) ?? null;
}
/** The newest change that can still be reverted, for "Revert" in the log. */
export const revertible = (c: ThemeChange) => !c.reverted && c.kind !== "revert";

/** The next item when a key moves through a list of `length` items: Up and Down always, Left and
 *  Right along the reading direction when the list runs across, Home and End. null for other keys. */
export function nextIndex(current: number, length: number, key: string, options: { rtl?: boolean; across?: boolean } = {}): number | null {
  if (length <= 0) return null;
  const forward = options.rtl ? "ArrowLeft" : "ArrowRight";
  const back = options.rtl ? "ArrowRight" : "ArrowLeft";
  if (key === "Home") return 0;
  if (key === "End") return length - 1;
  let step = 0;
  if (key === "ArrowDown" || (options.across && key === forward)) step = 1;
  else if (key === "ArrowUp" || (options.across && key === back)) step = -1;
  if (!step) return null;
  return (((current + step) % length) + length) % length;
}
/** The next cell when an arrow key moves through a grid: rows by Up and Down, columns along the
 *  reading direction, stopping at the edges. null when the key does not move or the edge is reached. */
export function gridMove(row: number, col: number, rows: number, cols: number, key: string, rtl = false): [number, number] | null {
  const forward = rtl ? "ArrowLeft" : "ArrowRight";
  const back = rtl ? "ArrowRight" : "ArrowLeft";
  const [r, c] =
    key === "ArrowDown" ? [row + 1, col]
    : key === "ArrowUp" ? [row - 1, col]
    : key === forward ? [row, col + 1]
    : key === back ? [row, col - 1]
    : key === "Home" ? [row, 0]
    : key === "End" ? [row, cols - 1]
    : [row, col];
  if (r < 0 || c < 0 || r >= rows || c >= cols || (r === row && c === col)) return null;
  return [r, c];
}

/** Tells the latest request from the ones it replaced: `next()` before asking, `current(n)` when
 *  the answer arrives, `cancel()` to drop whatever is in flight. */
export class Ticket {
  private n = 0;
  next() {
    return ++this.n;
  }
  current(ticket: number) {
    return ticket === this.n;
  }
  cancel() {
    this.n++;
  }
}

/** A new theme's id: 32 hex digits, like the library's other ids. */
export function newThemeId(random: (bytes: Uint8Array<ArrayBuffer>) => Uint8Array<ArrayBuffer> = (b) => crypto.getRandomValues(b)): string {
  return Array.from(random(new Uint8Array(16)), (b) => b.toString(16).padStart(2, "0")).join("");
}
/** The longest theme name Rust keeps (src/forge/mod.rs, MAX_NAME), in UTF-16 units as an input's
 *  maxlength counts them. */
export const MAX_NAME = 100;
/** The start of `text` that fits in `max` UTF-16 units, without splitting a character. */
export function clip(text: string, max: number): string {
  let out = "";
  for (const ch of text) {
    if (out.length + ch.length > max) break;
    out += ch;
  }
  return out;
}
/** A theme's first name: the image's file name without its extension, or `fallback`. */
export function themeName(file: string, fallback: string): string {
  const name = file.replace(/\.[a-z0-9]{2,5}$/i, "").replace(/[_-]+/g, " ").trim();
  return clip(name, MAX_NAME).trim() || fallback;
}
/** What Rust needs to make a theme from an analysed image: the colors kept, and where they came
 *  from. The picture itself stays here and is never stored, only its name, size and fingerprint. */
export function themeInput(result: ImageResult, kept: readonly boolean[]): { source: Partial<ThemeSource>; colors: { hex: string; percent: number }[] } {
  return {
    source: { kind: "image", label: result.name, fingerprint: result.fingerprint ?? "", width: result.width, height: result.height },
    colors: result.colors.filter((_, i) => kept[i] !== false).map((c) => ({ hex: c.hex, percent: c.percent })),
  };
}
