// The interface's live state. The library itself is owned by Rust; this holds the latest snapshot
// Rust returned, the page on show, and the transient things only the interface knows about.
import { ipc } from "./ipc";
import { TOOLS } from "./tools";
import { NO_FILTERS, type Filters } from "./gallery";
import { stepName } from "./steps-names";
import type { Level } from "./page-level.svelte";
import type { Usage } from "./contrast";
import { forge } from "./forge.svelte";
import type { AppError, Gradient, ImportPreview, Op, Snapshot, Workspace } from "./types";

/** What a message offers to do about itself: "Undo", "Add anyway". `label` is Arabic source text. */
export interface ToastAction {
  label: string;
  run: () => unknown;
}
export interface Toast {
  id: number;
  text: string;
  color?: string;
  tone?: "error" | "info";
  args?: (string | number)[];
  action?: ToastAction;
}
/** The undo steps of the page on show, for work that is not in the library: a contrast pair, a
 *  gradient being edited. They come before the library's own steps. */
export interface PageSteps {
  readonly canUndo: boolean;
  readonly canRedo: boolean;
  undo: () => void;
  redo: () => void;
}
/** A menu row: Arabic source text, or a row with a muted hint (a file extension), a destructive
 *  tone, or a label shown as it is (`raw`, for names people typed). `colors` shows what a palette holds beside its
 *  name, and `on` marks the row in use where one of them always is. */
export type MenuItem = string | { label: string; hint?: string; danger?: boolean; raw?: boolean; colors?: string[]; on?: boolean; /** For a `raw` label: the others have theirs in lib/menu-icons.ts. */ icon?: string };
export type Dialog =
  | { kind: "confirm"; title: string; body?: string; danger?: boolean; action?: string; resolve: (v: boolean) => void }
  | { kind: "prompt"; title: string; value: string; placeholder?: string; resolve: (v: string | null) => void }
  | { kind: "choose"; title: string; options: MenuItem[]; anchor?: DOMRect; resolve: (v: number | null) => void };

let toastId = 0;

class App {
  ws = $state<Workspace | null>(null);
  canUndo = $state(false);
  canRedo = $state(false);
  gradientDraft: Gradient | null = null;
  gradientBaseline: string | null = null;
  undoName = $state<string | null>(null);
  redoName = $state<string | null>(null);
  pageSteps = $state<PageSteps | null>(null);
  /** Colors whose every pair is being compared (components/Matrix.svelte). */
  matrix = $state<{ name: string; colors: { hex: string; name: string }[] } | null>(null);
  /** A small palette shown as a QR code (components/CodeSheet.svelte). */
  code = $state.raw<{ name: string; colors: string[] } | null>(null);
  /** The page whose own steps ran out, once the person knows the next ones are the library's. */
  private left: { page: PageSteps; forward: boolean } | null = null;
  historyRevision = $state(0);
  page = $state(0);
  libraryFilters = $state({ query: "", favorites: false, sort: 0, simulation: 0, cardId: "", pageIndex: 0 });
  tools = $state({
    harmony: 0,
    formats: false,
    perceptual: false,
    historyIndex: 0,
    imageExpanded: false,
    opacity: 100,
    contrastTarget: 4.5,
    textSize: 24,
    weight: 600,
    /** What the contrast pair is for (lib/contrast.ts). */
    usage: "text" as Usage,
  });
  /** Where the daily page is: today's palette, the gallery, or one palette opened from it. */
  daily = $state<{ place: "today" | "gallery" | "one"; id: string; filters: Filters; /** The tool a palette was sent here from. */ from?: number }>({ place: "today", id: "", filters: NO_FILTERS });
  /** The search over palettes, moodboards and the gallery is open (components/ProjectSearch.svelte). */
  searching = $state(false);
  /** The color a search led to, until the palettes page has shown where it is. */
  found = $state("");
  /** A palette file that was read and waits for an answer. */
  importing = $state.raw<ImportPreview | null>(null);
  recentCommands = $state<string[]>([]);
  scrollPositions: Record<number, number> = {};
  sessionKey = "";
  restoreSession(key: string) {
    this.sessionKey = "pickerhub-session-v1-" + key;
    try {
      const s = JSON.parse(localStorage.getItem(this.sessionKey) ?? "{}");
      if (Number.isInteger(s.page) && s.page >= 0 && s.page < TOOLS.length) this.page = s.page;
      if (this.ws?.palettes.some((p) => p.id === s.paletteId)) this.paletteId = s.paletteId;
      const f = s.libraryFilters;
      if (f && typeof f.query === "string" && typeof f.cardId === "string") {
        this.libraryFilters = {
          query: f.query.slice(0, 200),
          cardId: f.cardId,
          favorites: f.favorites === true,
          sort: [0, 1, 2].includes(f.sort) ? f.sort : 0,
          simulation: [0, 1, 2, 3].includes(f.simulation) ? f.simulation : 0,
          pageIndex: Number.isInteger(f.pageIndex) ? Math.max(0, f.pageIndex) : 0,
        };
      }
      if (s.tools && typeof s.tools === "object") {
        const valid = (n: unknown, min: number, max: number): n is number =>
          typeof n === "number" && Number.isFinite(n) && n >= min && n <= max;
        const data = s.tools;
        for (const key of ["formats", "perceptual", "imageExpanded"] as const) this.tools[key] = data[key] === true;
        for (const [key, min, max] of [
          ["harmony", 0, 7],
          ["historyIndex", 0, 255],
          ["opacity", 0, 100],
          ["textSize", 12, 48],
          ["weight", 400, 700],
        ] as const)
          if (valid(data[key], min, max)) this.tools[key] = data[key];
        if ([4.5, 7].includes(data.contrastTarget)) this.tools.contrastTarget = data.contrastTarget;
        if (data.usage === "ui") this.tools.usage = "ui";
      }
      if (/^#[0-9a-f]{6}$/i.test(s.fg)) this.contrastFg = s.fg;
      if (/^#[0-9a-f]{6}$/i.test(s.bg)) this.contrastBg = s.bg;
      if (
        typeof s.gradient?.name === "string" &&
        typeof s.gradient.id === "string" &&
        ["linear", "radial"].includes(s.gradient.type) &&
        Array.isArray(s.gradient.stops) &&
        s.gradient.stops.length >= 2 &&
        s.gradient.stops.length <= 32 &&
        s.gradient.stops.every(
          (stop: { hex: string; pos: number }) => stop && /^#[0-9a-f]{6}$/i.test(stop.hex) && Number.isFinite(stop.pos),
        )
      ) {
        this.gradientDraft = s.gradient;
        this.gradientBaseline = s.baseline;
      }
      forge.restore(s.forge);
      if (Array.isArray(s.recentCommands)) this.recentCommands = s.recentCommands.filter((id: unknown) => typeof id === "string").slice(0, 5);
      if (s.scroll && typeof s.scroll === "object")
        for (let page = 0; page < TOOLS.length; page++)
          if (Number.isFinite(s.scroll[page]) && s.scroll[page] >= 0) this.scrollPositions[page] = s.scroll[page];
    } catch {
      /* Invalid or unavailable session storage leaves the default workbench usable. */
    }
  }
  saveSession() {
    if (!this.sessionKey) return;
    const value = JSON.stringify({
      page: this.page,
      paletteId: this.paletteId,
      libraryFilters: this.libraryFilters,
      tools: this.tools,
      fg: this.contrastFg,
      bg: this.contrastBg,
      gradient: this.gradientDraft,
      baseline: this.gradientBaseline,
      scroll: this.scrollPositions,
      recentCommands: this.recentCommands,
      forge: forge.session(),
    });
    try {
      localStorage.setItem(this.sessionKey, value);
    } catch {
      /* The library is persisted separately. */
    }
  }
  /** The phone companion (src/mobile): the same pages, without what only a desktop has. */
  phone = $state(false);
  /** The window is too narrow for the side bar: 760 px or less, the same width as in the styles (lib/look.svelte.ts). */
  slim = $state(false);
  /** One column, and each page's main action above the bottom bar (components/Dock.svelte): a narrow window, and a
   *  phone whichever way it is held. */
  get compact(): boolean {
    return this.phone || this.slim;
  }
  /** What is open inside the page on show (lib/page-level.svelte.ts). */
  level = $state.raw<Level | null>(null);
  toasts = $state<Toast[]>([]);
  dialog = $state<Dialog | null>(null);
  settingsOpen = $state(false);
  platform = $state("");
  session = $state("");
  version = $state("");
  preview = $state(false);
  /** The palette the library page and "add to palette" act on. */
  paletteId = $state("");
  /** Shared between pages: the contrast pair. */
  contrastFg = $state("#172D46");
  contrastBg = $state("#FFFFFF");
  systemDark = $state(true);
  private timers = new Map<number, ReturnType<typeof setTimeout>>();
  dismiss(id: number) {
    this.pause(id);
    this.toasts = this.toasts.filter((item) => item.id !== id);
  }
  pause(id: number) {
    clearTimeout(this.timers.get(id));
    this.timers.delete(id);
  }
  resume(id: number, delay = 3200) {
    this.pause(id);
    this.timers.set(
      id,
      setTimeout(() => this.dismiss(id), delay),
    );
  }
  /** A Wayland screen-sharing session is open for the live lens. */
  sharing = $state(false);
  /** The eyedropper goes through the desktop portal (Wayland), so there is a capture mode to choose. */
  portal = $state(false);
  /** The capture-mode sheet; `collect` names the palette a multiple pick was meant for. */
  captureMenu = $state<null | { collect?: string }>(null);

  // Derived, not getters: every edit replaces the library snapshot, and with a getter every piece of
  // text read through t() would be worked out again each time. A derived value tells its readers
  // only when it actually changes.
  language = $derived<"ar" | "en">(this.ws?.language ?? "ar");
  theme = $derived.by<"dark" | "light">(() => {
    if (!this.ws) return "dark";
    if (this.ws.followSystemTheme) return this.systemDark ? "dark" : "light";
    return this.ws.theme;
  });
  get palette() {
    const ws = this.ws;
    if (!ws) return null;
    return ws.palettes.find((p) => p.id === this.paletteId) ?? ws.palettes[0];
  }
  get motion(): boolean {
    const reduced = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
    return !(this.ws?.reduceMotion || reduced);
  }

  revision = -1;
  saveFailure = $state(false);
  saving = $state(0);
  async recoverSave(discard = false) {
    try {
      this.set(await ipc.recoverSave(discard));
      this.saveFailure = false;
    } catch (e) {
      this.fail(e);
    }
  }
  set(s: Snapshot) {
    if (s.revision < this.revision) return;
    this.revision = s.revision;
    this.ws = s.workspace;
    this.steps(s);
    if (!s.workspace.palettes.some((p) => p.id === this.paletteId)) this.paletteId = s.workspace.palettes[0]?.id ?? "";
  }

  private steps(s: Pick<Snapshot, "canUndo" | "canRedo" | "undoName" | "redoName">) {
    this.canUndo = s.canUndo;
    this.canRedo = s.canRedo;
    this.undoName = s.undoName;
    this.redoName = s.redoName;
  }

  /** `done` is what to say when it worked. With `undo`, the message offers to take it back. */
  async edit(ops: Op[], done?: string, undo?: { args?: (string | number)[]; color?: string }): Promise<boolean> {
    try {
      this.saving++;
      const reply = await ipc.editChanges(ops, this.revision);
      if ("workspace" in reply) this.set(reply);
      else if (reply.base === this.revision && this.ws) {
        const { color, history, favorite, settings, theme, themeDeleted, palettes } = reply.changes;
        if (settings) Object.assign(this.ws, settings);
        if (color) this.ws.color = color;
        if (history && history.join() !== this.ws.history.join()) this.ws.history = history;
        if (favorite) {
          const c = this.ws.palettes.find((p) => p.id === favorite.palette)?.colors.find((c) => c.id === favorite.id);
          if (c) c.favorite = favorite.value;
        }
        if (theme) {
          const themes = this.ws.themes ?? [];
          const i = themes.findIndex((d) => d.id === theme.id);
          // A new theme comes first, as Rust stores it.
          this.ws.themes = i < 0 ? [theme, ...themes] : themes.map((d, k) => (k === i ? theme : d));
        }
        if (themeDeleted) this.ws.themes = (this.ws.themes ?? []).filter((d) => d.id !== themeDeleted);
        // The palettes whose roles that theme holds.
        for (const { id, roles, theme, themeMode } of palettes ?? []) {
          const p = this.ws.palettes.find((x) => x.id === id);
          if (p) Object.assign(p, { roles, theme: theme ?? undefined, themeMode: themeMode ?? undefined });
        }
        this.revision = reply.revision;
        this.steps(reply);
      } else if (reply.revision > this.revision) this.set(await ipc.boot());
      if (done) this.toast(done, undo?.color, undo?.args, undo ? this.takeBack() : undefined);
      return true;
    } catch (e) {
      this.fail(e);
      return false;
    } finally {
      this.saving--;
    }
  }
  /** Reports how long something took until it was drawn (two frames later), when the local log is on. */
  timed(operation: string, start = performance.now(), sinceLaunch = false) {
    if (!this.ws?.diagnosticsEnabled) return;
    requestAnimationFrame(() =>
      requestAnimationFrame(() => ipc.logTiming(operation, sinceLaunch ? undefined : performance.now() - start).catch(() => {})),
    );
  }
  setting(key: keyof Workspace, value: unknown) {
    return this.edit([{ op: "setting", key, value }]);
  }

  private syncSavedGradient() {
    const current = this.gradientDraft;
    if (current?.id && JSON.stringify(current) === this.gradientBaseline) {
      this.gradientDraft = this.ws?.gradients.find((g) => g.id === current.id) ?? null;
      this.gradientBaseline = this.gradientDraft ? JSON.stringify(this.gradientDraft) : null;
    }
    this.historyRevision++;
  }
  /** The button that takes the edit just made back (or makes it again), and only that edit. */
  takeBack(forward = false): ToastAction {
    const at = this.revision;
    return {
      label: forward ? "إعادة" : "تراجع",
      run: () => {
        if (this.revision === at) return this.travel(forward);
        this.toast("تغيّرت المكتبة بعد ذلك. استخدم زر التراجع في الشريط العلوي.");
      },
    };
  }
  undo() {
    return this.step(false);
  }
  redo() {
    return this.step(true);
  }
  /** The page's own steps first. When they run out, the next press only says what it would undo in
   *  the library, so taking back a contrast color never takes a palette with it. */
  private step(forward: boolean) {
    const page = this.pageSteps;
    if (page && (forward ? page.canRedo : page.canUndo)) {
      this.left = null;
      return forward ? page.redo() : page.undo();
    }
    if (!(forward ? this.canRedo : this.canUndo)) return;
    if (page && (this.left?.page !== page || this.left.forward !== forward)) {
      this.left = { page, forward };
      const next = stepName(forward ? this.redoName : this.undoName);
      this.toast(forward ? "لا شيء آخر لإعادته هنا. الخطوة التالية: {0}" : "لا شيء آخر للتراجع عنه هنا. الخطوة التالية: {0}", undefined, [next], {
        label: forward ? "إعادة" : "تراجع",
        run: () => this.travel(forward),
      });
      return;
    }
    return this.travel(forward);
  }
  private async travel(forward: boolean) {
    const name = stepName(forward ? this.redoName : this.undoName);
    try {
      this.set(await (forward ? ipc.redo() : ipc.undo()));
      this.syncSavedGradient();
      this.toast(forward ? "أُعيد: {0}" : "تراجعت عن: {0}", undefined, [name], this.takeBack(!forward));
    } catch (e) {
      this.fail(e);
    }
  }

  /** Copies a color in the format chosen in Settings (or text as it is) and says what was copied. */
  async copy(text: string, raw = false) {
    try {
      const value = await ipc.copy(text, raw);
      this.toast("نُسخ {0}", /^#[0-9a-f]{6}$/i.test(text) ? text : undefined, [value]);
    } catch (e) {
      this.fail(e);
    }
  }

  /** `text` is Arabic source text, translated when shown; `args` fill its {0}, {1}… A message with an
   *  `action` stays longer, so there is time to reach it. */
  toast(text: string, color?: string, args?: (string | number)[], action?: ToastAction) {
    const id = ++toastId;
    this.toasts = [...this.toasts.slice(-2), { id, text, color, args, action }];
    this.resume(id, action ? 8000 : 3200);
  }
  fail(e: unknown) {
    const lost = (e as AppError)?.code === "io";
    if (lost) this.saveFailure = true;
    const id = ++toastId;
    this.toasts = [...this.toasts.slice(-2), { id, text: this.reason(e), tone: "error" }];
    if (!lost) this.resume(id, 5200);
  }
  /** What went wrong, in the words for the user; the log gets the rest. */
  reason(e: unknown): string {
    const err = e as AppError;
    if (err?.detail) console.warn(err.code, err.detail);
    return typeof e === "string" ? e : (err?.message ?? String(e));
  }

  /** Reads a palette file and shows what is in it (components/ImportSheet.svelte). */
  async importPalette() {
    try {
      this.importing = await ipc.importPalette(this.palette!.id);
    } catch (e) { this.fail(e); }
  }
  /** `action` names what happens, on the button itself: "Delete palette", "Clear history". */
  confirm(title: string, body?: string, danger = false, action?: string) {
    return new Promise<boolean>((resolve) => (this.dialog = { kind: "confirm", title, body, danger, action, resolve }));
  }
  prompt(title: string, value = "", placeholder?: string) {
    return new Promise<string | null>((resolve) => (this.dialog = { kind: "prompt", title, value, placeholder, resolve }));
  }
  choose(title: string, options: MenuItem[], anchor?: DOMRect) {
    return new Promise<number | null>((resolve) => (this.dialog = { kind: "choose", title, options, anchor, resolve }));
  }
}

export const app = new App();
