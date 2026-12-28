// Font Finder's geometry and wording, apart from the page so they can be tested on their own.
import type { FontCandidate, FontReason, FontRun, FontScript, Rect, TextRole } from "./types";

/** The smallest region that can hold a letter, in the picture's own pixels. */
export const SMALLEST = 8;
export const ZOOMS = [0.05, 8] as const;

const clamp = (v: number, low: number, high: number) => Math.min(Math.max(v, low), Math.max(low, high));

/** A rectangle inside a picture, in whole pixels and never smaller than a letter. */
export function within([x, y, w, h]: Rect, width: number, height: number): Rect {
  const least = (side: number) => Math.min(SMALLEST, side);
  const W = Math.round(clamp(w, least(width), width));
  const H = Math.round(clamp(h, least(height), height));
  return [Math.round(clamp(x, 0, width - W)), Math.round(clamp(y, 0, height - H)), W, H];
}
/** The rectangle between two corners, in either order. */
export function between(x0: number, y0: number, x1: number, y1: number, width: number, height: number): Rect {
  const [a, b] = [clamp(Math.min(x0, x1), 0, width), clamp(Math.max(x0, x1), 0, width)];
  const [c, d] = [clamp(Math.min(y0, y1), 0, height), clamp(Math.max(y0, y1), 0, height)];
  return within([a, c, b - a, d - c], width, height);
}
/** Drags one edge or corner ("n", "se"…); the opposite one stays where it is. */
export function resize([x, y, w, h]: Rect, handle: string, dx: number, dy: number, width: number, height: number): Rect {
  let [left, top, right, bottom] = [x, y, x + w, y + h];
  if (handle.includes("w")) left = clamp(left + dx, 0, right - SMALLEST);
  if (handle.includes("e")) right = clamp(right + dx, left + SMALLEST, width);
  if (handle.includes("n")) top = clamp(top + dy, 0, bottom - SMALLEST);
  if (handle.includes("s")) bottom = clamp(bottom + dy, top + SMALLEST, height);
  return within([left, top, right - left, bottom - top], width, height);
}
/** The zoom that shows a whole picture, enlarging a small one a little. */
export function fitting(width: number, height: number, viewWidth: number, viewHeight: number): number {
  if (!(width > 0 && height > 0 && viewWidth > 0 && viewHeight > 0)) return 1;
  return clamp(Math.min(viewWidth / width, viewHeight / height, 2), ZOOMS[0], ZOOMS[1]);
}
export const zoomed = (zoom: number) => clamp(zoom, ZOOMS[0], ZOOMS[1]);

/** The proposed line to start from: the one with the most lettering in it. */
export function best(lines: Rect[]): number {
  let at = -1;
  lines.forEach((r, i) => {
    if (at < 0 || r[2] * r[3] > lines[at][2] * lines[at][3]) at = i;
  });
  return at;
}
export const same = (a: Rect, b: Rect) => a.every((v, i) => v === b[i]);

/** The start of a text that fits a specimen, cut between words. */
export function excerpt(text: string, most = 36): string {
  const chars = [...text];
  if (chars.length <= most) return text;
  const cut = chars.slice(0, most).join("");
  const space = cut.lastIndexOf(" ");
  return space > most / 2 ? cut.slice(0, space) : cut;
}

export const NEARNESS: Record<FontCandidate["nearness"], string> = {
  nearlyIdentical: "مطابق تقريباً",
  veryClose: "قريب جداً",
  similar: "مشابه",
  distant: "بعيد",
};
export const ORIGINS: Record<FontCandidate["origin"], string> = {
  bundled: "يأتي مع PickerHub",
  pack: "من حزمة خطوط",
  imported: "من خطوطك المضافة",
  system: "مثبّت على جهازك",
};
export const LICENSES: Record<FontCandidate["license"]["status"], string> = {
  verifiedOpen: "مجاني، ورخصته مؤكدة",
  commercial: "خط تجاري",
  restricted: "استخدامه مقيّد",
  unknown: "رخصته غير مؤكدة",
};
/** What a theme's fonts are shown with: each script in its own language, in either interface. */
export const SAMPLES: Record<TextRole, Record<FontScript, string>> = {
  heading: { arabic: "لون يبقى في الذاكرة", latin: "Color you remember" },
  body: { arabic: "كل لون هنا خرج من صورتك.", latin: "Every color here came from your picture." },
};
export const SCRIPT_NAMES: Record<FontScript, string> = { latin: "الإنجليزية", arabic: "العربية" };
export const CHOICES = ["auto", "english", "arabic", "mixed"] as const;
export const CHOICE_NAMES = ["تلقائي", "English", "العربية", "مختلط"] as const;

/** What the engine concluded, in one sentence: [text, its arguments]. */
export function verdict(run: FontRun): [string, string[]] {
  const first = run.candidates[0]?.family ?? "";
  switch (run.identity) {
    case "likely":
      return ["الأرجح أنه {0}", [first]];
    case "ambiguous":
      return run.reasons.includes("sharedLetterforms")
        ? ["{0}، أو عائلة ترسم الحروف نفسها", [first]]
        : ["عدة خطوط تطابقه بالقدر نفسه", []];
    case "unknown":
      return run.candidates.length ? ["الخط الأصلي ليس بين خطوطك على الأرجح", []] : ["لا يوجد لديك خط فيه كل هذه الحروف", []];
    default:
      return ["النص قصير جداً لمعرفة خطه", []];
  }
}
/** Why the engine holds back, and what would help. The first that applies is the one to act on. */
export const REASONS: Record<FontReason, string> = {
  noInk: "لم نجد حروفاً في هذه المنطقة. ارسمها حول سطر واحد واضح.",
  shortText: "النص قصير. اختر كلمة أطول أو سطراً كاملاً.",
  smallText: "الحروف صغيرة جداً في الصورة. استخدم نسخة أكبر منها.",
  lowContrast: "الحروف قريبة من لون خلفيتها. اختر موضعاً أوضح.",
  cutOff: "حافة المنطقة تقطع بعض الحروف. وسّعها قليلاً.",
  noCoverage: "لا خط لديك يحوي كل هذه الحروف. أضف خطوطاً أو صحّح النص.",
  weakFit: "لا مطابقة قوية. ما يلي أقرب ما لديك، وليس اسم الخط الأصلي.",
  closeMatches: "الفروق بين الأوائل أصغر من أن تحسم بينها. قارنها بنفسك.",
  sharedLetterforms: "هذه العائلات تشترك في رسم هذه الحروف، فلا يفرّق بينها النص المحدد.",
};

/** How an alternative differs from the picture, in one sentence: its parts, for the page to join. */
export function difference(c: FontCandidate): string[] {
  const parts: string[] = [];
  const by = (value: number, small: number, large: number, less: [string, string], more: [string, string]) => {
    if (Math.abs(value) < small) return;
    parts.push((value < 0 ? less : more)[Math.abs(value) >= large ? 1 : 0]);
  };
  by(c.wider, 3, 10, ["أضيق قليلاً", "أضيق بوضوح"], ["أعرض قليلاً", "أعرض بوضوح"]);
  by(c.heavier, 8, 25, ["أخف قليلاً", "أخف بوضوح"], ["أثقل قليلاً", "أثقل بوضوح"]);
  return parts.length ? parts : ["بالعرض والوزن نفسيهما تقريباً"];
}
/** "600" or "550–650": the weights that fit about as well. */
export function weights(c: FontCandidate): string {
  const [low, high] = c.weightRange.map(Math.round);
  return low === high ? String(Math.round(c.weight)) : `${low}–${high}`;
}
