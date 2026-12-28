// The palette being worked on in the daily page: what it started as, what the user made of it, and the
// answers of the engine for it. It outlives the page, so a visit to another tool loses nothing.
import { app } from "./app.svelte";
import { artFor } from "./art";
import { ipc } from "./ipc";
import type { CollectionPalette, Five, PaletteView } from "./types";

export const PARTS = ["الخلفية", "النص", "اللون الرئيسي", "اللون المساعد", "اللون المميّز"] as const;
export interface Tuning { warmth: number; depth: number; energy: number }
export const STILL: Tuning = { warmth: 0, depth: 0, energy: 0 };
export interface Work { from: Five; tuning: Tuning; locked: boolean[] }

class Studio {
  palette = $state.raw<CollectionPalette | null>(null);
  work = $state.raw<Work>({ from: ["", "", "", "", ""], tuning: STILL, locked: [false, false, false, false, false] });
  view = $state.raw<PaletteView | null>(null);
  /** Which of the five parts were made for a palette that has no color for them (`showAtWork`). */
  made = $state.raw<boolean[]>([]);
  seed = 0;
  #turn = 0;

  readonly changed = $derived(!!this.palette && !!this.view && this.view.colors.join() !== this.palette.colors.join());
  get colors(): Five {
    return this.view?.colors ?? this.palette!.colors;
  }
  open(p: CollectionPalette) {
    if (this.palette?.id === p.id && this.palette.colors.join() === p.colors.join()) return;
    this.palette = p;
    this.made = [];
    this.view = null;
    this.reset();
  }
  /** Any colors, from any tool, as a palette at work. Its poster comes from the colors themselves. */
  async show(name: string, colors: string[]): Promise<boolean> {
    try {
      const { view, made } = await ipc.paletteAssign(colors);
      const id = `own-${view.colors.join("").replaceAll("#", "").toLowerCase()}`;
      this.open({ id, name: { ar: name, en: name }, note: { ar: "", en: "" }, colors: view.colors, on: view.on, moods: [], uses: [], edition: "", date: "", art: artFor(view.colors), family: "", weight: "mid" });
      this.made = made;
      app.daily.id = id;
      app.daily.place = "one";
      if (app.page !== 6) app.daily.from = app.page;
      app.page = 6;
      return true;
    } catch (e) {
      app.fail(e);
      return false;
    }
  }
  reset() {
    this.set({ from: this.palette!.colors, tuning: STILL, locked: [false, false, false, false, false] });
  }
  /** Shows a state of the work; the latest one asked for wins. */
  set(work: Work) {
    this.work = work;
    const turn = ++this.#turn;
    const { warmth, depth, energy } = work.tuning;
    ipc.paletteTune([...work.from], warmth, depth, energy).then(
      (view) => { if (turn === this.#turn) this.view = view; },
      (e) => { if (turn === this.#turn) app.fail(e); },
    );
  }
  tune(change: Partial<Tuning>) {
    this.set({ ...this.work, tuning: { ...this.work.tuning, ...change } });
  }
  lock(i: number) {
    this.work = { ...this.work, locked: this.work.locked.map((l, k) => (k === i ? !l : l)) };
  }
  /** One color by hand. What the sliders did so far becomes part of the palette. */
  recolor(i: number, hex: string) {
    const from = this.colors.map((c, k) => (k === i ? hex : c)) as Five;
    this.set({ ...this.work, from, tuning: STILL });
  }
  /** New colors for the parts that aren't locked. */
  async shuffle(locked = this.work.locked, base: Five = this.colors) {
    const turn = ++this.#turn;
    try {
      const view = await ipc.paletteShuffle([...base], [...locked], ++this.seed);
      if (turn !== this.#turn) return;
      if (view.colors.join() === base.join()) app.toast("لا ألوان أخرى تناسب ما قفلته. افتح قفل لون منها.");
      this.work = { from: view.colors, tuning: STILL, locked: [...locked] };
      this.view = view;
    } catch (e) { app.fail(e); }
  }
}
export const studio = new Studio();
