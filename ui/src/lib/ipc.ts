// Typed WebView facade for the commands registered in the Rust application.
import { invoke } from "@tauri-apps/api/core";
import type { ChangeSet, ImageResult, Boot, ColorInfo, Contrast, Frame, NameRow, Op, Palette, Snapshot } from "./types";

function readImage(buffer: ArrayBuffer): ImageResult {
  const length = new DataView(buffer).getUint32(0, true);
  const info = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 4, length)));
  return { ...info, preview: URL.createObjectURL(new Blob([buffer.slice(4 + length)], { type: "image/png" })) };
}

export const ipc = {
  boot: () => invoke<Boot>("boot"),
  describe: (hex: string) => invoke<ColorInfo>("describe", { hex }),
  names: (hexes: string[]) => invoke<NameRow[]>("names", { hexes }),
  frame: (hex: string, kind: number) => invoke<Frame>("frame", { hex, kind }),
  fromHsv: (h: number, s: number, v: number) => invoke<string>("from_hsv", { h, s, v }),
  contrast: (fg: string, bg: string) => invoke<Contrast>("contrast", { fg, bg }),
  matrix: (hexes: string[]) => invoke<number[][]>("matrix", { hexes }),
  visions: (hexes: string[]) => invoke<string[][]>("visions", { hexes }),
  vision: (hex: string) => invoke<string[]>("vision", { hex }),
  edit: (ops: Op[]) => invoke<Snapshot>("edit", { ops }),
  editChanges: (ops: Op[], base: number) => invoke<Snapshot | ChangeSet>("edit_changes", { ops, base }),
  recoverSave: (discard: boolean) => invoke<Snapshot>("recover_save", { discard }),
  undo: () => invoke<Snapshot>("undo"),
  redo: () => invoke<Snapshot>("redo"),
  copy: (text: string, raw = false) => invoke<string>("copy", { text, raw }),
  exportPalette: (id: string, format: string) => invoke<string | null>("export_palette", { id, format }),
  exportColors: (name: string, colors: [string, string][], format: string) =>
    invoke<string | null>("export_colors", { name, colors, format }),
  exportText: (name: string, text: string) => invoke<string | null>("export_text", { name, text }),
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
  analyzeImage: (bytes: Uint8Array, name: string, count = 16) =>
    invoke<ArrayBuffer>("analyze_image", bytes, { headers: { "x-name": encodeURIComponent(name), "x-count": String(count) } }).then(
      readImage,
    ),
  analyzeImageFile: (count = 16) =>
    invoke<ArrayBuffer>("analyze_image_file", { count }).then((b) => (b.byteLength ? readImage(b) : null)),
  pick: () => invoke<{ hex: string; copied: string | null; snapshot: Snapshot } | null>("pick"),
  pickMany: (palette: string) => invoke<Snapshot>("pick_many", { palette }),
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
  pasteImage: (count = 16) => invoke<ArrayBuffer>("paste_image", { count }).then(readImage),
};
