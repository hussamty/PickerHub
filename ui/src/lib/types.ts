// Shapes of what Rust sends. They mirror crates/store/src/model.rs and crates/shell/src/commands.rs.
import type { Board } from "./boards";
export interface Swatch { id: string; name: string; hex: string; favorite: boolean }
/** `theme` is the theme that holds its roles, once they have been opened; `roles` mirrors seven of them
 *  (crates/store/src/roles.rs). */
export interface Palette { id: string; name: string; colors: Swatch[]; collection: string; roles: Record<string, string>; theme?: string; themeMode?: "light" | "dark" }
/** `alpha` is a percentage, left out when the stop is solid. */
export interface Stop { hex: string; pos: number; alpha?: number }
/** A conic gradient is stored as `type: "linear"` with `conic`, so a library that has one still opens
 *  in PickerHub 2.0.1-beta.2, which shows it as a linear one (lib/gradient.ts, `kindOf`). */
export interface Gradient { /** The project it is in, by name; themes and gradients have it since 2.1. */ collection?: string; interpolation?:string; shape?:string; origin?:string; conic?: boolean; id: string; name: string; type: "linear" | "radial"; angle: number; stops: Stop[] }
/** A daily palette the user has seen. `colors` and `palette` (the collection's id) are new in 2.1; the two
 *  sets of roles are what earlier versions show. */
export interface Discovery { english?: string; id: string; name: string; createdAt: string; light: Record<string, string>; dark: Record<string, string>; colors?: string[]; palette?: string }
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
  /** How much each mood appeals, from -6 to 6, learned from what is saved and used. */
  dailyTaste?: Record<string, number>;
  /** Today's palette arrives in its envelope. */
  dailyEnvelope?: boolean;
  /** Seven new palettes a week from the project's releases. Not there until the user has answered. */
  weeklyPalettes?: "on" | "off";
  /** Moodboards (lib/boards.ts). Absent from a library that has none. */
  boards?: Board[];
  /** Theme Forge documents, newest first. Absent from a library that has none. */
  themes?: ThemeDocument[];
}
/** A small edit's reply: only the fields that changed, for a client already at revision `base`. */
export interface ChangeSet {
  revision: number;
  base: number;
  canUndo: boolean;
  canRedo: boolean;
  undoName: string | null;
  redoName: string | null;
  changes: {
    color?: string;
    history?: string[];
    favorite?: { palette: string; id: string; value: boolean };
    settings?: Partial<Workspace>;
    /** A Theme Forge edit: the theme as it now stands, or the id of the theme that was deleted. */
    theme?: ThemeDocument;
    themeDeleted?: string;
    /** The palettes whose roles the changed theme holds. */
    palettes?: { id: string; roles: Record<string, string>; theme: string | null; themeMode: "light" | "dark" | null }[];
  };
}
/** `undoName` and `redoName` name the edit undo and redo would act on (lib/steps-names.ts). */
export interface Snapshot { revision:number;workspace: Workspace; canUndo: boolean; canRedo: boolean; undoName: string | null; redoName: string | null }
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
/** A palette file as Rust read it (crates/store/src/import.rs), before anything is saved. */
export interface ImportPreview {
  palette: Palette;
  skipped: string[];
  skippedCount: number;
  translucent: number;
  converted: number;
  unique: number;
  duplicates: number;
}
export interface NameRow { hex: string; name: string; english: string; prevName?: string; prevEnglish?: string; ink: string; base: string; family: string; shade: string }
/** Ground, ink, lead, second, pop (src/palette_engine.rs). */
export type Five = [string, string, string, string, string];
export interface Words { ar: string; en: string }
export interface Edition { id: string; name: Words; note: Words; until?: string }
/** A palette of the collection (src/collection.rs). */
export interface CollectionPalette {
  id: string; name: Words; note: Words; colors: Five; moods: string[]; uses: string[]; edition: string; date: string; art: string;
  on: Five; family: string; weight: "light" | "mid" | "deep"; weekly?: boolean;
}
export interface CollectionSet { license: string; editions: Edition[]; palettes: CollectionPalette[]; moods: string[]; uses: string[]; taste: Record<string, number> }
export interface PaletteFill { part: string; hex: string; on: string; border: string | null }
/** The five colors at work in light or dark. `surface`, `muted`, `line`, `link` and the borders are derived. */
export interface PaletteScheme { dark: boolean; background: string; surface: string; text: string; muted: string; line: string; link: string; linkDerived: boolean; fills: [PaletteFill, PaletteFill, PaletteFill] }
export interface PaletteFacts { pairs: { a: number; b: number; ratio: number; use: "text" | "large" | "decoration" }[]; alike: { vision: "protan" | "deutan" | "tritan"; a: number; b: number }[] }
export interface PaletteView { colors: Five; on: Five; light: PaletteScheme; dark: PaletteScheme; facts: PaletteFacts }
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
  | { op: "setProject"; kind: string; id: string; project: string }
  | { op: "renameProject"; from: string; to: string }
  | { op: "deleteProject"; name: string; contents: boolean }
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
  | { op: "paletteTheme"; palette: string; id: string }
  | { op: "saveBoard"; board: Board }
  | { op: "deleteBoard"; id: string }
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
  | { op: "setThemeFont"; id: string; role: TextRole; script: FontScript; font: ThemeFont | null }
  | { op: "noteThemeExport"; id: string; format: string; file: string };
export const ROLES = ["background", "surface", "primary", "accent", "text", "muted", "border"] as const;
export const ROLE_LABELS: Record<string, string> = {
  background: "الخلفية", surface: "خلفية البطاقات", primary: "اللون الرئيسي", accent: "اللون المميّز", text: "النص", muted: "النص الثانوي", border: "الحدود",
};
export interface ImageColor { hex: string; name: string; english: string; family: string; percent: number; x?: number; y?: number; depth?: number }
export interface ImageResult { name: string; width: number; height: number; previewWidth: number; previewHeight: number; preview: string; colors: ImageColor[]; fingerprint?: string; /** The original picture, kept in Rust for a while: what "Find fonts in this image" reads. */ source?: string }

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
  /** The fonts chosen for headings and body text; absent when there are none. */
  typography?: ThemeTypography;
  /** The project it is in, by name. A theme that holds a palette's roles is in the palette's. */
  collection?: string;
}

// Font Finder's answers, as crates/fonts/src/service.rs gives them. The engine owns every judgement
// (who is likely, what a license allows); the interface only words it.
export type Rect = [x: number, y: number, width: number, height: number];
export type FontScript = "latin" | "arabic";
export type FontAction = "saveWithLicense" | "officialDownload" | "sourcePage";
export interface FontLicense {
  status: "verifiedOpen" | "commercial" | "restricted" | "unknown";
  identifier?: string;
  copyright?: string;
  evidenceId?: string;
  actions: FontAction[];
}
/** Where a match put the line in the crop. */
export interface FontSpot { scale: number; letters: number; words: number; x: number; y: number }
export interface FontVariant { faceId: string; style: string; weight: number; italic: boolean; axes: Record<string, number>; similarity: number }
export interface FontCandidate {
  faceId: string;
  family: string;
  style: string;
  weight: number;
  weightRange: [number, number];
  width: number;
  italic: boolean;
  axes: Record<string, number>;
  arabicForms: boolean;
  origin: "bundled" | "pack" | "imported" | "system";
  installed: boolean;
  version: string;
  scripts: FontScript[];
  monospaced: boolean;
  /** For ordering only: never shown as a number. */
  similarity: number;
  nearness: "nearlyIdentical" | "veryClose" | "similar" | "distant";
  size: number;
  tracking: number;
  /** Natural width and ink against the picture's, in percent. */
  wider: number;
  heavier: number;
  kin: string[];
  license: FontLicense;
  place: FontSpot;
  variants: FontVariant[];
}
export type FontReason =
  | "shortText" | "smallText" | "lowContrast" | "cutOff" | "closeMatches" | "sharedLetterforms" | "weakFit" | "noCoverage" | "noInk";
export interface FontRun {
  script: FontScript;
  text: string;
  /** The run's ink in the crop. */
  rect: Rect;
  angle: number;
  identity: "likely" | "ambiguous" | "unknown" | "insufficient";
  reasons: FontReason[];
  candidates: FontCandidate[];
  alternatives: FontCandidate[];
  able: number;
}
export interface FontAnswer {
  jobId: string;
  sourceId: string;
  regionId: string;
  inputRevision: number;
  script: FontScript | "mixed" | "unknown";
  transcription: { text: string; origin: "ocr" | "user"; confidence?: number; warnings: string[] };
  runs: FontRun[];
  combined?: string;
  crop: { width: number; height: number; scale: number };
}
export interface FontSource { id: string; name: string; width: number; height: number; preview: string }
export interface FontSourceInfo { id: string; kind: "pack" | "folder" | "file"; name: string; faces: number; missing: boolean }
export interface FontLibrary {
  families: number;
  faces: number;
  latin: number;
  arabic: number;
  bundled: number;
  system: number;
  sources: FontSourceInfo[];
}
export interface FontDrawing {
  faceId: string;
  axes: Record<string, number>;
  arabicForms: boolean;
  text: string;
  /** The spot, and the crop's width and height. */
  over?: [FontSpot, number, number];
  size: number;
}
/** Coverage bytes, one a pixel. */
export interface FontMask { width: number; height: number; baseline: number; data: Uint8Array }

/** A font a theme uses, as src/forge/typography.rs stores it. */
export interface ThemeFont {
  family: string;
  style: string;
  weight: number;
  italic: boolean;
  axes?: Record<string, number>;
  generic: string;
  sha256?: string;
  index?: number;
  license?: string;
  file?: string;
}
export type TextRole = "heading" | "body";
export type ThemeTypography = Partial<Record<TextRole, Partial<Record<FontScript, ThemeFont>>>>;
export interface FoundFont { faceId: string; family: string; style: string; axes: Record<string, number>; exact: boolean; scripts: FontScript[] }
