// The palettes the app ships, today's among them, and what the user likes. Rust has the collection and
// decides whose day it is (src/collection.rs); this keeps the one copy every page reads.
import { app } from "./app.svelte";
import { ipc } from "./ipc";
import type { CollectionPalette, CollectionSet, Words } from "./types";

/** A `YYYY-MM-DD` date on this computer's calendar, `back` days ago. */
export function localDate(back = 0, now = new Date()): string {
  const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - back);
  return `${String(d.getFullYear()).padStart(4, "0")}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}
export const words = (w: Words) => (app.language === "en" ? w.en : w.ar);

export const MOOD_LABELS: Record<string, string> = {
  calm: "هادئ", warm: "دافئ", natural: "طبيعي", cool: "بارد", vivid: "حيوي", deep: "عميق",
  soft: "ناعم", earthy: "ترابي", playful: "مرح", elegant: "أنيق", retro: "كلاسيكي", fresh: "منعش",
};
export const USE_LABELS: Record<string, string> = {
  web: "مواقع", app: "تطبيقات", brand: "هويات بصرية", social: "منشورات التواصل", packaging: "تغليف", editorial: "مجلات", interior: "ديكور", event: "فعاليات",
};
/** Hue families in wheel order, with the color that stands for each in the filter. */
export const FAMILIES: [string, string, string][] = [
  ["Red", "أحمر", "#D63A33"], ["Pink", "وردي", "#F4A7B9"], ["Orange", "برتقالي", "#F08A2A"], ["Brown", "بني", "#8F5230"], ["Yellow", "أصفر", "#F2CB3A"], ["Green", "أخضر", "#3F9A5A"],
  ["Teal", "فيروزي", "#1F9AA0"], ["Blue", "أزرق", "#2F6FD6"], ["Violet", "بنفسجي", "#7B5BE0"], ["Purple", "أرجواني", "#8A3F86"], ["Magenta", "ماجنتا", "#D0428F"],
];
const DAYS = 7;

class Collection {
  set = $state.raw<CollectionSet | null>(null);
  /** The last seven days' palettes, today's first. */
  days = $state.raw<string[]>([]);
  today = $state("");
  /** Whether this build can fetch weekly palettes, once it is known. */
  weekly = $state(false);
  #loading: Promise<void> | null = null;
  readonly byId = $derived(new Map((this.set?.palettes ?? []).map((p) => [p.id, p])));

  /** Reads the collection, and again when the date has changed. */
  async load() {
    const today = localDate();
    if (this.today === today) return;
    this.#loading ??= this.#read(today).finally(() => (this.#loading = null));
    await this.#loading;
  }
  async #read(today: string) {
    try {
      this.weekly = await ipc.weeklySupported();
      const [set, days] = [await ipc.collection(today), await ipc.paletteDays(localDate(DAYS - 1), DAYS)];
      this.set = set;
      this.days = days.reverse();
      this.today = today;
    } catch (e) { return app.fail(e); }
    // New palettes are fetched behind what is already on show.
    if (this.weekly && app.ws?.weeklyPalettes === "on") this.refresh(false);
  }
  /** Fetches this week's palettes, if there are any new ones. Being offline changes nothing. */
  async refresh(now: boolean) {
    try {
      if (!(await ipc.weeklyCheck(now)).fresh) return;
      this.set = await ipc.collection(this.today);
      this.days = (await ipc.paletteDays(localDate(DAYS - 1), DAYS)).reverse();
    } catch (e) { app.fail(e); }
  }
  /** The user's answer about weekly palettes, here or in Settings. */
  async setWeekly(on: boolean) {
    if (!(await app.setting("weeklyPalettes", on ? "on" : "off"))) return;
    if (on) await this.refresh(true);
    else {
      this.today = "";
      await this.load();
    }
  }
  get(id: string): CollectionPalette | undefined {
    return this.byId.get(id);
  }
  /** What the user likes: their own choices or, until there are any, what earlier versions learned. */
  get taste(): Record<string, number> {
    return app.ws?.dailyTaste ?? this.set?.taste ?? {};
  }
  /** Counts a choice toward the palette's moods. */
  like(p: Pick<CollectionPalette, "moods">, by: number) {
    const next = { ...this.taste };
    for (const mood of p.moods) next[mood] = Math.max(-6, Math.min(6, (next[mood] ?? 0) + by));
    app.setting("dailyTaste", next);
  }
  /** How well a palette fits the user's taste. */
  score(p: CollectionPalette): number {
    return p.moods.reduce((sum, mood) => sum + (this.taste[mood] ?? 0), 0) / Math.sqrt(p.moods.length || 1);
  }
  /** Palettes for the user, without this week's. Close scores are told apart by the date, so the row
   *  changes from day to day; nothing is shown before there is a taste to go by. */
  forYou(count: number): CollectionPalette[] {
    if (!this.set || !Object.values(this.taste).some((n) => n > 0)) return [];
    const seen = new Set(this.days);
    const turn = (id: string) => { let n = 7; for (const c of id + this.today) n = (n * 31 + c.charCodeAt(0)) % 9973; return n / 9973; };
    return this.set.palettes
      .filter((p) => !seen.has(p.id))
      .map((p) => [this.score(p) + turn(p.id) * 1.5, p] as const)
      .sort((a, b) => b[0] - a[0])
      .slice(0, count)
      .map(([, p]) => p);
  }
}
export const collection = new Collection();
