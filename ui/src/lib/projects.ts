// Projects. A project is a name that palettes, themes, gradients and moodboards share, and nothing more: it is
// there as long as something is in it (crates/store/src/projects.rs keeps the names).
import { boardColors, type Board } from "./boards";
import type { FontScript, Gradient, Palette, TextRole, ThemeDocument, Workspace } from "./types";

export const KINDS = ["palette", "theme", "gradient", "board"] as const;
export type Kind = (typeof KINDS)[number];
/** What each kind is called when there may be several. */
export const KIND_LABELS: Record<Kind, string> = { palette: "لوحات الألوان", theme: "المظاهر", gradient: "التدرجات", board: "لوحات الإلهام" };
export interface Project { name: string; palettes: Palette[]; themes: ThemeDocument[]; gradients: Gradient[]; boards: Board[] }
/** Anything that can be in a project, as a list shows it. */
export interface Thing { kind: Kind; id: string; name: string; colors: string[]; project: string }

/** Everything in the library that can be in a project. A theme that holds a palette's roles is left out: it
 *  goes where its palette goes. */
export function things(ws: Workspace): Thing[] {
  const roles = new Set(ws.palettes.map((p) => p.theme).filter(Boolean));
  return [
    ...ws.palettes.map((p): Thing => ({ kind: "palette", id: p.id, name: p.name, colors: p.colors.map((c) => c.hex), project: p.collection })),
    ...(ws.themes ?? []).filter((d) => !roles.has(d.id)).map((d): Thing => ({ kind: "theme", id: d.id, name: d.name, colors: d.primitives.map((p) => p.hex), project: d.collection ?? "" })),
    ...ws.gradients.map((g): Thing => ({ kind: "gradient", id: g.id, name: g.name, colors: g.stops.map((s) => s.hex), project: g.collection ?? "" })),
    ...(ws.boards ?? []).map((b): Thing => ({ kind: "board", id: b.id, name: b.name, colors: boardColors(b.items).map((c) => c.hex), project: b.collection ?? "" })),
  ];
}
/** Every project with what is in it, by name. */
export function projectsIn(ws: Workspace, language = "ar"): Project[] {
  const all = new Map<string, Project>();
  const at = (name: string | undefined) => {
    if (!name) return;
    if (!all.has(name)) all.set(name, { name, palettes: [], themes: [], gradients: [], boards: [] });
    return all.get(name);
  };
  for (const p of ws.palettes) at(p.collection)?.palettes.push(p);
  for (const d of ws.themes ?? []) at(d.collection)?.themes.push(d);
  for (const g of ws.gradients) at(g.collection)?.gradients.push(g);
  for (const b of ws.boards ?? []) at(b.collection)?.boards.push(b);
  return [...all.values()].sort((a, b) => a.name.localeCompare(b.name, language, { numeric: true }));
}
export const size = (p: Project) => p.palettes.length + p.themes.length + p.gradients.length + p.boards.length;
/** The colors a project is known by: its fullest palette's, or the next best thing it has. */
export function lead(p: Project): string[] {
  const palette = p.palettes.reduce<Palette | null>((best, x) => (Math.min(5, x.colors.length) > Math.min(5, best?.colors.length ?? 0) ? x : best), null);
  if (palette && palette.colors.length >= 3) return palette.colors.slice(0, 5).map((c) => c.hex);
  const theme = p.themes[0];
  if (theme) return theme.primitives.slice(0, 5).map((c) => c.hex);
  const board = p.boards.map((b) => boardColors(b.items, 5)).find((c) => c.length);
  if (board) return board.map((c) => c.hex);
  return (palette?.colors ?? p.gradients[0]?.stops ?? []).slice(0, 5).map((c) => c.hex);
}
export interface ProjectFont { family: string; license: string; styles: string[]; uses: { role: TextRole; script: FontScript; theme: string }[] }
/** The fonts its themes use, each family once. */
export function fontsIn(p: Project): ProjectFont[] {
  const all = new Map<string, ProjectFont>();
  for (const theme of p.themes)
    for (const [role, scripts] of Object.entries(theme.typography ?? {}))
      for (const [script, font] of Object.entries(scripts ?? {})) {
        if (!font) continue;
        const known = all.get(font.family) ?? { family: font.family, license: font.license ?? "", styles: [], uses: [] };
        const style = font.style || String(font.weight);
        if (!known.styles.includes(style)) known.styles.push(style);
        known.uses.push({ role: role as TextRole, script: script as FontScript, theme: theme.name });
        all.set(font.family, known);
      }
  return [...all.values()];
}
