// Font Finder's state: the picture on show, the regions marked on it, what the engine said of each,
// and the fonts at hand. It lives while the app runs, so leaving the page and coming back finds it
// as it was; nothing of it is written anywhere. The picture itself stays in Rust, under an id.
import { ipc, superseded, type Report } from "./ipc";
import { best, CHOICES, same, within } from "./fonts";
import { SvelteMap } from "svelte/reactivity";
import type { AppError, FontAnswer, FontCandidate, FontDrawing, FontLibrary, FontMask, FontSource, Rect } from "./types";

let count = 0;
const id = (kind: string) => `${kind}-${Date.now().toString(36)}-${++count}`;

export class Region {
  readonly id = id("region");
  rect = $state<Rect>([0, 0, 0, 0]);
  /** An index into CHOICES. */
  choice = $state(0);
  /** What the person wrote; `null` while the text is the recognizer's. */
  typed = $state<string | null>(null);
  answer = $state.raw<FontAnswer | null>(null);
  error = $state.raw<AppError | null>(null);
  busy = $state(false);
  /** Raised by every change of the region, its text or its language: an older answer is dropped. */
  revision = 0;
  job = "";
  timer = 0;
  /** The run and the candidate open in the comparison. */
  run = $state(0);
  picked = $state("");
  constructor(rect: Rect) {
    this.rect = rect;
  }
  get text(): string {
    return this.typed ?? this.answer?.transcription.text ?? "";
  }
}

/** Any failure as something to show: Rust's own are already so. */
function problem(e: unknown): AppError {
  if (e && typeof e === "object" && "message" in e && "code" in e) return e as AppError;
  console.warn(e);
  return { code: "font_engine", message: "تعذّر تشغيل محرّك الخطوط." };
}

/** Specimens already drawn: the same face at the same size is asked for again and again. */
const masks = new Map<string, Promise<FontMask>>();
export function draw(drawing: FontDrawing): Promise<FontMask> {
  const key = JSON.stringify(drawing);
  let mask = masks.get(key);
  if (mask) masks.delete(key);
  else {
    mask = ipc.fontDraw(drawing);
    mask.catch(() => masks.delete(key));
  }
  masks.set(key, mask);
  if (masks.size > 48) masks.delete(masks.keys().next().value!);
  return mask;
}

class Fonts {
  source = $state.raw<FontSource | null>(null);
  opening = $state(false);
  /** Why the last picture could not be opened, shown where it would have been. */
  refused = $state.raw<AppError | null>(null);
  lines = $state.raw<Rect[]>([]);
  finding = $state(false);
  /** The lines were looked for and there were none, or the search failed. */
  searched = $state(false);
  regions = $state<Region[]>([]);
  activeId = $state("");
  active = $derived(this.regions.find((r) => r.id === this.activeId) ?? null);
  /** Text to show the candidates in, instead of the picture's. It never changes the ranking. */
  sample = $state("");
  /** Crops of the regions, by region and place, for the comparison. */
  crops = new SvelteMap<string, { url: string; width: number; height: number }>();

  library = $state.raw<FontLibrary | null>(null);
  libraryError = $state.raw<AppError | null>(null);
  indexing = $state.raw<{ job: string; done: number; total: number } | null>(null);

  /** The list of available fonts was asked for from another page. */
  libraryAsked = $state(false);
  /** An image dropped in the window while the page is open (components/DropImage), or the id of one
   *  another page has kept (Image analysis, Theme Forge). */
  pending = $state.raw<File | string | null>(null);
  private generation = 0;

  /** Opens a picture from any source. The one on show stays until the new one is ready. */
  async open(read: () => Promise<FontSource | null>) {
    const generation = ++this.generation;
    this.opening = true;
    this.refused = null;
    try {
      const source = await read();
      if (generation !== this.generation) {
        if (source) this.release(source);
        return;
      }
      if (source) {
        this.clear();
        this.source = source;
        void this.propose();
      }
    } catch (e) {
      if (generation === this.generation && !superseded(e)) this.refused = problem(e);
    } finally {
      if (generation === this.generation) this.opening = false;
    }
  }
  /** Stops waiting for a picture; one that arrives late is let go. */
  stopOpening() {
    this.generation++;
    this.opening = false;
  }
  private release(source: FontSource) {
    URL.revokeObjectURL(source.preview);
    ipc.fontRelease(source.id).catch(() => {});
  }
  private clear() {
    for (const r of this.regions) this.stop(r);
    this.stopFinding();
    for (const crop of this.crops.values()) URL.revokeObjectURL(crop.url);
    this.crops.clear();
    masks.clear();
    if (this.source) this.release(this.source);
    this.source = null;
    this.lines = [];
    this.regions = [];
    this.activeId = "";
    this.searched = false;
    this.sample = "";
  }
  close() {
    this.stopOpening();
    this.refused = null;
    this.clear();
  }

  private looking = "";
  /** Looks for lines of text, and starts with the most prominent one unless a region was drawn
   *  meanwhile. */
  async propose() {
    const source = this.source;
    if (!source) return;
    const job = (this.looking = id("lines"));
    this.finding = true;
    try {
      const lines = await ipc.fontLines(source.id, job);
      if (this.looking !== job) return;
      this.lines = lines.map((r) => within(r, source.width, source.height));
      const first = best(this.lines);
      if (first >= 0 && !this.regions.length) this.add(this.lines[first]);
    } catch (e) {
      if (this.looking === job && !superseded(e)) this.refused = problem(e);
    } finally {
      if (this.looking === job) {
        this.finding = false;
        this.searched = true;
      }
    }
  }
  stopFinding() {
    if (this.finding) ipc.fontCancel(this.looking).catch(() => {});
    this.looking = "";
    this.finding = false;
  }

  /** Marks a region and reads it. The same place marked again is only selected. */
  add(rect: Rect, read = true): Region {
    const there = this.regions.find((r) => same(r.rect, rect));
    if (there) {
      this.select(there);
      return there;
    }
    this.regions.push(new Region(rect));
    const region = this.regions.at(-1)!;
    this.activeId = region.id;
    if (read) this.analyse(region, 0);
    return region;
  }
  select(region: Region) {
    this.activeId = region.id;
    // A reading that another region's displaced starts again when its region is opened.
    if (!region.answer && !region.error && !region.busy) this.analyse(region, 0);
  }
  drop(region: Region) {
    this.stop(region);
    const at = this.regions.indexOf(region);
    this.regions = this.regions.filter((r) => r !== region);
    if (this.activeId === region.id) this.activeId = "";
    const next = this.regions[Math.min(at, this.regions.length - 1)];
    if (next && !this.activeId) this.select(next);
  }
  move(region: Region, rect: Rect, delay = 0) {
    if (same(region.rect, rect)) return;
    region.rect = rect;
    // Text the recognizer read belonged to the old place; what a person wrote stays theirs.
    this.analyse(region, delay);
  }
  type(region: Region, text: string) {
    region.typed = text;
    this.analyse(region, 450);
  }
  /** Back to reading the text from the picture. */
  reread(region: Region) {
    region.typed = null;
    this.analyse(region, 0);
  }
  choose(region: Region, choice: number) {
    if (region.choice === choice) return;
    region.choice = choice;
    this.analyse(region, 0);
  }
  /** Stops a region's reading without forgetting its last answer. */
  stop(region: Region) {
    clearTimeout(region.timer);
    region.revision++;
    if (region.job) ipc.fontCancel(region.job).catch(() => {});
    region.job = "";
    region.busy = false;
  }
  analyse(region: Region, delay: number) {
    this.stop(region);
    region.error = null;
    if (region.typed !== null && !region.typed.trim()) {
      region.answer = null;
      return;
    }
    region.busy = true;
    region.timer = window.setTimeout(() => void this.ask(region), delay);
  }
  private async ask(region: Region) {
    const source = this.source;
    if (!source) return;
    const revision = region.revision;
    const job = (region.job = id("match"));
    const current = () => region.revision === revision && region.job === job && this.source?.id === source.id;
    try {
      const answer = await ipc.fontMatch(
        {
          jobId: job,
          sourceId: source.id,
          regionId: region.id,
          inputRevision: revision,
          region: [...region.rect],
          choice: CHOICES[region.choice],
          ...(region.typed !== null && { text: region.typed.trim() }),
        },
        ({ done, total }) => current() && (this.indexing = done < total ? { job: "", done, total } : null),
      );
      if (!current() || answer.jobId !== job || answer.inputRevision !== revision) return;
      region.answer = answer;
      if (region.run >= answer.runs.length) region.run = 0;
      region.picked = "";
      if (!this.library) void this.refresh(false);
    } catch (e) {
      if (!current()) return;
      region.answer = null;
      region.error = superseded(e) ? null : problem(e);
    }
    if (current()) {
      region.busy = false;
      region.job = "";
      if (!this.indexing?.job) this.indexing = null;
    }
  }
  /** The candidate open in the comparison: the one picked, else the first. */
  chosen(region: Region): FontCandidate | null {
    const run = region.answer?.runs[region.run];
    if (!run) return null;
    return [...run.candidates, ...run.alternatives].find((c) => c.faceId === region.picked) ?? run.candidates[0] ?? run.alternatives[0] ?? null;
  }

  /** The region's exact pixels, as the matcher saw them. */
  async crop(region: Region) {
    const source = this.source;
    const key = region.rect.join();
    const kept = this.crops.get(key);
    if (kept || !source) return kept ?? null;
    const { blob, width, height } = await ipc.fontCrop(source.id, [...region.rect]);
    if (this.source?.id !== source.id) return null;
    const crop = { url: URL.createObjectURL(blob), width, height };
    this.crops.set(key, crop);
    while (this.crops.size > 8) {
      const [oldest, { url }] = this.crops.entries().next().value!;
      URL.revokeObjectURL(url);
      this.crops.delete(oldest);
    }
    return crop;
  }

  private reporter(job: string): Report {
    return ({ done, total }) => {
      if (this.indexing?.job === job) this.indexing = { job, done, total };
    };
  }
  /** Runs something that reads fonts, one at a time, with its progress on show. */
  private async during<T>(work: (job: string, report: Report) => Promise<T>): Promise<T | undefined> {
    const job = id("index");
    this.indexing = { job, done: 0, total: 0 };
    this.libraryError = null;
    try {
      return await work(job, this.reporter(job));
    } catch (e) {
      if (!superseded(e)) this.libraryError = problem(e);
    } finally {
      if (this.indexing?.job === job) this.indexing = null;
    }
  }
  async refresh(rebuild: boolean) {
    const library = await this.during((job, report) => ipc.fontRefresh(job, rebuild, report));
    if (library) this.library = library;
    return !!library;
  }
  /** Adds fonts and answers with their source, or nothing when it was given up. */
  async addFonts(kind: "pack" | "file" | "folder") {
    const added = await this.during((job, report) => ipc.fontImport(job, kind, report));
    if (added) await this.changed();
    return added;
  }
  async remove(source: string) {
    const done = await this.during(async () => {
      await ipc.fontRemove(source);
      return true;
    });
    if (done) await this.changed();
    return !!done;
  }
  stopIndexing() {
    if (this.indexing?.job) ipc.fontCancel(this.indexing.job).catch(() => {});
    this.indexing = null;
  }
  /** Other fonts can mean other matches: the open region is read again. */
  private async changed() {
    await this.refresh(false);
    for (const r of this.regions) if (r !== this.active) r.answer = null;
    if (this.active && !this.active.busy) this.analyse(this.active, 0);
  }
}
export const fonts = new Fonts();
