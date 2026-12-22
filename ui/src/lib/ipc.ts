// Typed WebView facade for the commands registered in the Rust application.
import { Channel, invoke } from "@tauri-apps/api/core";
import type {
  ChangeSet, ImageResult, Boot, ColorInfo, Frame, NameRow, Op, Palette, Snapshot,
  FontAction, FontAnswer, FontDrawing, FontLibrary, FontMask, FontScript, FontSource, FoundFont, Rect, ThemeFont,
} from "./types";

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
/** The page a picture is kept for. */
export type Keep = "images" | "forge";
export type Report = (progress: { done: number; total: number }) => void;
function channel(report?: Report) {
  const progress = new Channel<{ done: number; total: number }>();
  if (report) progress.onmessage = report;
  return progress;
}

/** Whether an image read was refused only because a newer one replaced it, on this page or on
 *  another: Rust reads one image at a time (src-tauri/src/images.rs). Nothing to report. */
export const superseded = (e: unknown) => (e as { code?: string } | null)?.code === "superseded";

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
  /** A theme written out as "css", "tailwind" or "tokens", for the modes given: [file name, text]. */
  themeExport: (id: string, format: string, modes: string[]) => invoke<[string, string]>("theme_export", { id, format, modes }),
  semantic: (kind: "css" | "tokens" | "report" | "tailwind", themes: Record<string, Record<string, string>>) =>
    invoke<[string, string]>("semantic", { kind, themes }),
  contrastChecks: (roles: Record<string, string>) =>
    invoke<{ foreground: string; background: string; ratio: number; aa: boolean; large: boolean; aaa: boolean }[]>(
      "contrast_checks",
      { roles },
    ),
  importPalette: (into: string) =>
    invoke<{ palette: Palette; unique: number; duplicates: number } | null>("import_palette", { into }),
  qaReport: (text: string) => invoke<void>("qa_report", { text }),
  supportReport: () => invoke<string | null>("support_report"),
  backupExport: () => invoke<string | null>("backup_export"),
  backupRestore: () => invoke<Snapshot | null>("backup_restore"),
  daily: (action: string, value?: string) => invoke<any>("daily", { action, value }),
  cancelImage: () => invoke<void>("cancel_image"),
  /** `keep` leaves the original in Rust for a while under the reply's `source`, one for each page. */
  analyzeImage: (bytes: Uint8Array, name: string, count = 16, keep?: Keep) =>
    invoke<ArrayBuffer>("analyze_image", bytes, {
      headers: { "x-name": encodeURIComponent(name), "x-count": String(count), ...(keep && { "x-keep": keep }) },
    }).then(readImage),
  analyzeImageFile: (count = 16, keep?: Keep) =>
    invoke<ArrayBuffer>("analyze_image_file", { count, keep }).then((b) => (b.byteLength ? readImage(b) : null)),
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
  updateCheck: () => invoke<{ version: string; current: string; notes: string | null; date: string | null } | null>("update_check"),
  updateInstall: () => invoke<void>("update_install"),
  logTiming: (operation: string, milliseconds?: number) => invoke<void>("log_timing", { operation, milliseconds }),
  startSharing: () => invoke<boolean>("start_sharing"),
  capturePortal: () => invoke<boolean>("capture_portal"),
  sharing: () => invoke<boolean>("sharing"),
  pasteImage: (count = 16, keep?: Keep) => invoke<ArrayBuffer>("paste_image", { count, keep }).then(readImage),

  fontOpen: (bytes: Uint8Array, name: string) =>
    invoke<ArrayBuffer>("font_open", bytes, { headers: { "x-name": encodeURIComponent(name) } }).then(readSource),
  fontOpenFile: () => invoke<ArrayBuffer>("font_open_file").then(readSource),
  fontPaste: () => invoke<ArrayBuffer>("font_paste").then(readSource),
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
