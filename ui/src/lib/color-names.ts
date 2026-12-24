// The names of a palette's colors as they are shown. A color the app named itself is stored in Arabic, and shown
// in English in an English interface; a name someone gave stays as it is. Rust does the same for the files it
// writes (crates/store/src/export.rs, `in_language`).
import { app } from "./app.svelte";
import { ipc } from "./ipc";
import type { NameRow } from "./types";

/** `row` is what `ipc.names` says of the color, once it has. */
export function shownName(name: string, row: NameRow | undefined): string {
  if (app.language !== "en" || !row) return name;
  if (name === row.name) return row.english;
  return name === row.prevName ? (row.prevEnglish ?? row.english) : name;
}
/** Many at once, for a page written in one go. */
export async function shownNames(colors: { hex: string; name: string }[]): Promise<string[]> {
  if (app.language !== "en" || !colors.length) return colors.map((c) => c.name);
  const rows = new Map((await ipc.names([...new Set(colors.map((c) => c.hex))])).map((r) => [r.hex, r]));
  return colors.map((c) => shownName(c.name, rows.get(c.hex)));
}
