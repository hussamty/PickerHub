// Shapes of what Rust sends. They mirror crates/store/src/model.rs and src-tauri/src/commands.rs.
export interface Swatch { id: string; name: string; hex: string; favorite: boolean }
export interface Palette { id: string; name: string; colors: Swatch[]; collection: string; roles: Record<string, string> }
export interface Stop { hex: string; pos: number }
export interface Gradient { interpolation?:string; shape?:string; origin?:string; id: string; name: string; type: "linear" | "radial"; angle: number; stops: Stop[] }
export interface Discovery { english?: string; id: string; name: string; createdAt: string; light: Record<string, string>; dark: Record<string, string> }
export interface Workspace {
  version: number;
  nameScheme: number;
  color: string;
  limit: number;
  useWaylandScreenSharing: boolean;
  reduceMotion: boolean;
  diagnosticsEnabled: boolean;
  language: "ar" | "en";
  reduceTransparency: boolean;
  libraryView: "grid" | "list" | "deck";
  followSystemTheme: boolean;
  autoCopy: boolean;
  copyFormat: "HEX" | "RGB" | "HSL" | "RGBA" | "OKLCH";
  hexUppercase: boolean;
  hexPrefix: boolean;
  globalShortcut: boolean;
  quickPick: boolean;
  shortcut: "Ctrl+Shift+P" | "Ctrl+Alt+P" | "Ctrl+Shift+C";
  theme: "dark" | "light";
  discoveries: Discovery[];
  brandLocks: Record<string, string>;
  history: string[];
  palettes: Palette[];
  gradients: Gradient[];
  /** New in 2.0: a live blur behind every pane. */
  systemCursor?: boolean; customCursor?: boolean; neutralCanvas?: boolean; pinnedNavigation?: boolean; comfortableText?: boolean;
  fullGlass?: boolean;
  /** New in 2.0: closing the window hides it in the tray instead of quitting. */
  minimizeToTray?: boolean;
  /** Theme Forge documents, newest first. Absent from a library that has none. */
  themes?: ThemeDocument[];
}
/** A small edit's reply: only the fields that changed, for a client already at revision `base`. */
export interface ChangeSet {
  revision: number;
  base: number;
  canUndo: boolean;
  canRedo: boolean;
  changes: {
    color?: string;
    history?: string[];
    favorite?: { palette: string; id: string; value: boolean };
    settings?: Partial<Workspace>;
    /** A Theme Forge edit: the theme as it now stands, or the id of the theme that was deleted. */
    theme?: ThemeDocument;
    themeDeleted?: string;
  };
}
export interface Snapshot { revision:number;workspace: Workspace; canUndo: boolean; canRedo: boolean }
export interface Boot extends Snapshot { profile:string; recoveryNotice: string | null; platform: string; session: string; version: string; preview: boolean }
export interface ColorInfo {
  hex: string;
  name: string;
  english: string;
  base: string;
  family: string;
  shade: string;
  hue: number;
  ink: string;
  tone: string;
  reference: string;
  formats: Record<"HEX" | "RGB" | "RGBA" | "HSL" | "HSV" | "HSB" | "OKLCH" | "CMYK", string>;
  white: number;
  black: number;
}
export interface Frame extends ColorInfo { harmony: { hex: string; ink: string }[]; hsl: [number, number, number]; hsv: [number, number, number] }
export interface NameRow { hex: string; name: string; english: string; prevName?: string; prevEnglish?: string; ink: string; base: string; family: string; shade: string }
export interface AppError { code: string; message: string; detail?: string }
export type Op =
  | { op: "setColor"; hex: string }
  | { op: "remember"; hex: string }
  | { op: "forget"; hex: string }
  | { op: "clearHistory" }
  | { op: "setting"; key: string; value: unknown }
  | { op: "addPalette"; name: string; colors: string[] }
  | { op: "renamePalette"; id: string; name: string }
  | { op: "deletePalette"; id: string }
  | { op: "setCollection"; id: string; collection: string }
  | { op: "setRoles"; id: string; roles: Record<string, string> }
  | { op: "addColors"; palette: string; hexes: string[] }
  | { op: "renameColor"; palette: string; id: string; name: string }
  | { op: "deleteColors"; palette: string; ids: string[] }
  | { op: "favorite"; palette: string; id: string; value: boolean }
  | { op: "moveColor"; palette: string; id: string; to: number }
  | { op: "moveColorsTo"; from: string; to: string; ids: string[] }
  | { op: "dedupe"; palette: string }
  | { op: "import"; palette: Palette; into: string | null }
  | { op: "saveGradient"; gradient: Gradient }
  | { op: "deleteGradient"; id: string }
  | { op: "archive"; discovery: Discovery }
  | { op: "brandLock"; role: string; hex: string | null }
  | { op: "createTheme"; id: string; name: string; source: Partial<ThemeSource>; colors: { hex: string; percent: number }[] }
  | { op: "renameTheme"; id: string; name: string }
  | { op: "deleteTheme"; id: string }
  | { op: "setThemeRole"; id: string; mode: string; role: string; hex: string }
  | { op: "assignThemeRole"; id: string; role: string; primitive: string }
  | { op: "lockThemeRole"; id: string; mode: string; role: string; value: boolean }
  | { op: "resetThemeRole"; id: string; mode: string; role: string }
  | { op: "repairTheme"; id: string; mode: string; pair: string; hex: string }
  | { op: "repairThemeAll"; id: string; mode: string | null }
  | { op: "revertThemeChange"; id: string; change: string }
  | { op: "themeToPalette"; id: string; mode: string }
  | { op: "noteThemeExport"; id: string; format: string; file: string };
export const ROLES = ["background", "surface", "primary", "accent", "text", "muted", "border"] as const;
export const ROLE_LABELS: Record<string, string> = {
  background: "الخلفية", surface: "السطح", primary: "الأساسي", accent: "التمييز", text: "النص", muted: "النص الثانوي", border: "الحدود",
};
export interface ImageColor { hex: string; name: string; english: string; family: string; percent: number; x?: number; y?: number; depth?: number }
export interface ImageResult { name: string; width: number; height: number; previewWidth: number; previewHeight: number; preview: string; colors: ImageColor[]; fingerprint?: string }

// Theme Forge documents, as src/forge/mod.rs writes them. Rust owns every rule and every check;
// the interface only shows a document and asks for operations on it.
export interface ThemeSource { kind: "image" | "palette"; label: string; fingerprint: string; width: number; height: number; natural: "light" | "dark" }
/** One of the image's colors, exactly as extracted: the designer's own color, never changed. */
export interface ThemePrimitive {
  id: string;
  hex: string;
  token: string;
  family: string;
  tone: "neutral" | "tinted" | "chromatic";
  percent: number;
  oklch: [number, number, number];
  /** Shades 50 to 950. */
  ramp: string[];
}
export type ThemeOrigin = "source" | "derived" | "repaired" | "edited";
export interface ThemeToken { hex: string; generated: string; source: string; origin: ThemeOrigin; rule: string; locked: boolean }
export interface ThemeFollow { mode: string; role: string; before: string; after: string; origin: string }
export interface ThemeSuggestion {
  role: string;
  before: string;
  after: string;
  /** The perceptual size of the change (OKLab distance). */
  delta: number;
  ratio: number;
  apca: number;
  lighter: boolean;
  breaks: string[];
  follows: ThemeFollow[];
}
export interface ThemeFinding {
  mode: string;
  pair: string;
  foreground: string;
  background: string;
  kind: "text" | "ui";
  ratio: number;
  apca: number;
  target: number;
  apcaTarget: number;
  level: "AAA" | "AA" | "AA18" | "UI" | "fail";
  passes: boolean;
  suggestions: ThemeSuggestion[];
}
export interface ThemeChange {
  id: string;
  at: string;
  kind: "repair" | "edit" | "assign" | "reset" | "revert";
  mode: string;
  role: string;
  before: string;
  after: string;
  origin: string;
  delta: number;
  pair: string;
  ratioBefore: number;
  ratioAfter: number;
  reverts: string;
  reverted: boolean;
  follows: ThemeFollow[];
}
export interface ThemeDocument {
  schema: number;
  id: string;
  name: string;
  createdAt: string;
  updatedAt: string;
  source: ThemeSource;
  primitives: ThemePrimitive[];
  assignments: Record<string, string>;
  /** Mode, then role, to token. */
  modes: Record<string, Record<string, ThemeToken>>;
  findings: ThemeFinding[];
  changes: ThemeChange[];
  export: { format: string; file: string; at: string; standard: string };
}
