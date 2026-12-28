// Typed WebView facade for the commands registered in the Rust application.
import { Channel, invoke, type InvokeOptions } from "@tauri-apps/api/core";
import type { BoardPicture } from "./boards";
import { readable } from "./pictures";
import type { Boot, ChangeSet, CollectionSet, ColorInfo, FontAction, FontAnswer, FontDrawing, FontLibrary, FontMask, FontScript, FontSource, FoundFont, Frame, ImageResult, ImportPreview, NameRow, Op, PaletteView, Rect, Snapshot, ThemeFont } from "./types";

function readImage(buffer: ArrayBuffer): ImageResult {
  const length = new DataView(buffer).getUint32(0, true);
  const info = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 4, length)));
  return { ...info, preview: URL.createObjectURL(new Blob([buffer.slice(4 + length)], { type: "image/png" })) };
}

/** Rust's binary replies: the length of a JSON header, the header, then the bytes. */
function unpack<T>(buffer: ArrayBuffer): [T, Uint8Array<ArrayBuffer>] {
  const length = new DataView(buffer).getUint32(0, true);
  return [JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 4, length))), new Uint8Array(buffer, 4 + length)];
}
function readSource(buffer: ArrayBuffer): FontSource | null {
  if (!buffer.byteLength) return null;
  const [{ source, ...info }, png] = unpack<{ source: string; name: string; width: number; height: number }>(buffer);
  return { id: source, ...info, preview: URL.createObjectURL(new Blob([png], { type: "image/png" })) };
}
/** A picture only the web view can read comes back as the file it was, and goes in again as PNG. */
async function drawn<T>(buffer: ArrayBuffer, own: (b: ArrayBuffer) => T, again: (png: Uint8Array, name: string) => Promise<T>): Promise<T | null> {
  if (!buffer.byteLength) return null;
  const [info, bytes] = unpack<{ foreign?: boolean; name: string }>(buffer);
  if (!info.foreign) return own(buffer);
  const png = await readable(new File([bytes], info.name));
  return again(new Uint8Array(await png.arrayBuffer()), info.name);
}
/** How a request takes a file's bytes. Android's web view can't put any in one: there they go as text (mobile/bridge.ts). */
export const wire = { text: false };
const asText = (bytes: Uint8Array | ArrayBuffer) =>
  new Promise<string>((done, no) => {
    const reader = new FileReader();
    reader.onload = () => done((reader.result as string).replace(/^[^,]*,/, ""));
    reader.onerror = () => no(reader.error);
    reader.readAsDataURL(new Blob([bytes as BlobPart]));
  });
/** Calls a command with a file's bytes; what else it needs rides in headers. */
export async function send<T>(command: string, bytes: Uint8Array | ArrayBuffer, options?: InvokeOptions): Promise<T> {
  return invoke<T>(command, wire.text ? { base64: await asText(bytes) } : bytes, options);
}
/** The page a picture is kept for. */
export type Keep = "images" | "forge";
/** A newer version of the app. `size` is what a phone would fetch, in bytes. */
export type Update = { version: string; current: string; notes: string | null; date: string | null; size?: number };
export type Report = (progress: { done: number; total: number }) => void;
function channel(report?: Report) {
  const progress = new Channel<{ done: number; total: number }>();
  if (report) progress.onmessage = report;
  return progress;
}

/** Whether an image read was refused only because a newer one replaced it, on this page or on
 *  another: Rust reads one image at a time (crates/shell/src/images.rs). Nothing to report. */
export const superseded = (e: unknown) => (e as { code?: string } | null)?.code === "superseded";

/** A title as a file name, without its extension. */
export const fileName = (title: string) => title.replace(/[\\/:*?"<>|\u0000-\u001f]/g, "-").replace(/^[.\s]+|[.\s]+$/g, "").slice(0, 80) || "PickerHub";

export const ipc = {
  boot: () => invoke<Boot>("boot"),
  describe: (hex: string) => invoke<ColorInfo>("describe", { hex }),
  names: (hexes: string[]) => invoke<NameRow[]>("names", { hexes }),
  frame: (hex: string, kind: number) => invoke<Frame>("frame", { hex, kind }),
  matrix: (hexes: string[]) => invoke<number[][]>("matrix", { hexes }),
  visions: (hexes: string[]) => invoke<string[][]>("visions", { hexes }),
  editChanges: (ops: Op[], base: number) => invoke<Snapshot | ChangeSet>("edit_changes", { ops, base }),
  recoverSave: (discard: boolean) => invoke<Snapshot>("recover_save", { discard }),
  undo: () => invoke<Snapshot>("undo"),
  redo: () => invoke<Snapshot>("redo"),
  copy: (text: string, raw = false) => invoke<string>("copy", { text, raw }),
  exportPalette: (id: string, format: string) => invoke<string | null>("export_palette", { id, format }),
  exportColors: (name: string, colors: [string, string][], format: string) =>
    invoke<string | null>("export_colors", { name, colors, format }),
  exportText: (name: string, text: string) => invoke<string | null>("export_text", { name, text }),
  /** Saves a picture drawn here. The bytes go as they are, with a name any system takes beside them. */
  exportPng: async (name: string, png: Blob) => send<string | null>("export_png", await png.arrayBuffer(), { headers: { "x-name": encodeURIComponent(`${fileName(name)}.png`) } }),
  /** A theme written out as "css", "tailwind" or "tokens", for the modes given: [file name, text]. */
  themeExport: (id: string, format: string, modes: string[]) => invoke<[string, string]>("theme_export", { id, format, modes }),
  /** A small palette as a QR code: its squares as an SVG path, one unit each, and the text a camera reads. */
  paletteCode: (name: string, colors: string[]) => invoke<{ size: number; path: string; text: string }>("palette_code", { name, colors }),
  importPalette: (into: string) => invoke<ImportPreview | null>("import_palette", { into }),
  qaReport: (text: string) => invoke<void>("qa_report", { text }),
  supportReport: () => invoke<string | null>("support_report"),
  /** Saves a project as a ZIP, with the pages made here (lib/project-page.ts). `missing` pictures aren't on this device. */
  projectExport: (name: string, pages: [string, string][], places: [string, string][]) => invoke<{ file: string; missing: number } | null>("project_export", { name, pages, places }),
  projectOpen: () => invoke<{ name: string; missing: number; snapshot: Snapshot } | null>("project_open"),
  backupExport: () => invoke<string | null>("backup_export"),
  backupRestore: () => invoke<Snapshot | null>("backup_restore"),
  /** `today` is a local date: a weekly palette waits for its day. */
  collection: (today: string) => invoke<CollectionSet>("collection", { today }),
  weeklySupported: () => invoke<boolean>("weekly_supported"),
  /** Asks for this week's palettes when the user has said yes, at most once a day unless `now`. */
  weeklyCheck: (now: boolean) => invoke<{ fresh: boolean; why?: string }>("weekly_check", { now }),
  /** The palettes of `count` days from a local date, as ids. */
  paletteDays: (from: string, count: number) => invoke<string[]>("palette_days", { from, count }),
  paletteView: (colors: string[]) => invoke<PaletteView>("palette_view", { colors }),
  /** Warmer or cooler, deeper or lighter, livelier or calmer: each from -1 to 1. */
  paletteTune: (colors: string[], warmth: number, depth: number, energy: number) => invoke<PaletteView>("palette_tune", { colors, warmth, depth, energy }),
  paletteShuffle: (colors: string[], locked: boolean[], seed: number) => invoke<PaletteView>("palette_shuffle", { colors, locked, seed }),
  /** Any colors as the five parts; `made` marks the ones the palette didn't have. */
  paletteAssign: (colors: string[]) => invoke<{ view: PaletteView; made: boolean[] }>("palette_assign", { colors }),
  /** Keeps a picture for a moodboard: smaller, and without the data photos carry. */
  boardPictureAdd: (bytes: Uint8Array) => send<BoardPicture>("board_picture_add", bytes),
  boardPicturePaste: () =>
    invoke<ArrayBuffer>("board_picture_paste").then((b) => drawn(b, (own) => unpack<BoardPicture>(own)[0], (png) => ipc.boardPictureAdd(png))),
  boardPicture: (file: string) => invoke<ArrayBuffer>("board_picture", { file }),
  boardUsage: () => invoke<{ used: number; limit: number; unused: number }>("board_usage"),
  boardTidy: () => invoke<number>("board_tidy"),
  cancelImage: () => invoke<void>("cancel_image"),
  /** `keep` leaves the original in Rust for a while under the reply's `source`, one for each page. */
  analyzeImage: (bytes: Uint8Array, name: string, count = 16, keep?: Keep) =>
    send<ArrayBuffer>("analyze_image", bytes, {
      headers: { "x-name": encodeURIComponent(name), "x-count": String(count), ...(keep && { "x-keep": keep }) },
    }).then(readImage),
  analyzeImageFile: (count = 16, keep?: Keep) =>
    invoke<ArrayBuffer>("analyze_image_file", { count, keep }).then((b) => drawn(b, readImage, (png, name) => ipc.analyzeImage(png, name, count, keep))),
  /** The original's own pixel; `x` and `y` run from 0 to 1 across the picture. */
  imagePixel: (source: string, x: number, y: number) => invoke<{ hex: string; alpha: number; x: number; y: number; width: number; height: number }>("image_pixel", { source, x, y }),
  pick: () => invoke<{ hex: string; copied: string | null; snapshot: Snapshot } | null>("pick"),
  pickMany: (palette: string) => invoke<Snapshot>("pick_many", { palette }),
  showWindow: () => invoke<void>("show_window"),
  windowCanvas: (color: string) => invoke<void>("window_canvas", { color }),
  trayLabels: (labels: { pick: string; show: string; hide: string; settings: string; quit: string }) =>
    invoke<void>("tray_labels", { labels }),
  trayAvailable: () => invoke<boolean>("tray_available"),
  applyShortcut: (enabled: boolean, shortcut: string, quick: boolean) =>
    invoke<void>("apply_shortcut", { enabled, shortcut, quick }),
  stopSharing: () => invoke<void>("stop_sharing"),
  updateSupported: () => invoke<boolean>("update_supported"),
  updateCheck: () => invoke<Update | null>("update_check"),
  updateInstall: (report?: Report) => invoke<void>("update_install", { progress: channel(report) }),
  logTiming: (operation: string, milliseconds?: number) => invoke<void>("log_timing", { operation, milliseconds }),
  startSharing: () => invoke<boolean>("start_sharing"),
  capturePortal: () => invoke<boolean>("capture_portal"),
  sharing: () => invoke<boolean>("sharing"),
  pasteImage: (count = 16, keep?: Keep) => invoke<ArrayBuffer>("paste_image", { count, keep }).then((b) => drawn(b, readImage, (png, name) => ipc.analyzeImage(png, name, count, keep))),

  fontOpen: (bytes: Uint8Array, name: string) =>
    send<ArrayBuffer>("font_open", bytes, { headers: { "x-name": encodeURIComponent(name) } }).then(readSource),
  fontOpenFile: () => invoke<ArrayBuffer>("font_open_file").then((b) => drawn(b, readSource, (png, name) => ipc.fontOpen(png, name))),
  fontPaste: () => invoke<ArrayBuffer>("font_paste").then((b) => drawn(b, readSource, (png, name) => ipc.fontOpen(png, name))),
  fontCapture: () => invoke<ArrayBuffer>("font_capture").then(readSource),
  fontAdopt: (source: string) => invoke<ArrayBuffer>("font_adopt", { source }).then(readSource),
  fontRelease: (source: string) => invoke<void>("font_release", { source }),
  fontLines: (source: string, job: string) => invoke<Rect[]>("font_lines", { source, job }),
  fontCrop: (source: string, region: Rect) =>
    invoke<ArrayBuffer>("font_crop", { source, region }).then((b) => {
      const [info, png] = unpack<{ width: number; height: number; scale: number }>(b);
      return { ...info, blob: new Blob([png], { type: "image/png" }) };
    }),
  fontMatch: (request: { jobId: string; sourceId: string; regionId: string; inputRevision: number; region: Rect; choice: string; text?: string }, report?: Report) =>
    invoke<FontAnswer>("font_match", { request, progress: channel(report) }),
  fontCancel: (job: string) => invoke<void>("font_cancel", { job }),
  fontDraw: (drawing: FontDrawing) =>
    invoke<ArrayBuffer>("font_draw", { drawing }).then((b): FontMask => {
      const [info, data] = unpack<Omit<FontMask, "data">>(b);
      return { ...info, data };
    }),
  fontRefresh: (job: string, rebuild: boolean, report?: Report) => invoke<FontLibrary>("font_refresh", { job, rebuild, progress: channel(report) }),
  fontImport: (job: string, kind: "pack" | "file" | "folder", report?: Report) =>
    invoke<{ name: string; faces: number } | null>("font_import", { job, kind, progress: channel(report) }),
  fontRemove: (id: string) => invoke<void>("font_remove", { id }),
  fontLicense: (face: string) => invoke<string>("font_license", { face }),
  fontSave: (face: string) => invoke<string | null>("font_save", { face }),
  fontLink: (face: string, action: FontAction) => invoke<string>("font_link", { face, action }),
  fontFind: (wanted: Pick<ThemeFont, "family" | "weight" | "italic" | "sha256" | "index">[]) => invoke<(FoundFont | null)[]>("font_find", { wanted }),
  fontPortable: (face: string, styled: Pick<ThemeFont, "style" | "weight" | "italic"> & { axes: Record<string, number> }) =>
    invoke<ThemeFont>("font_portable", { face, styled }),
  /** Code that uses a font, as "css", "tailwind", "tokens", "flutter" or "pubspec": [file name, text]. */
  fontCode: (font: ThemeFont, script: FontScript, format: string) => invoke<[string, string]>("font_code", { font, script, format }),
};
