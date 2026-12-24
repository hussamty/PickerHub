// Where a phone differs from a desktop in what the pages ask for, so the pages themselves need not know.
// Files are picked by the web view's own picker and handed to Rust before the command that reads them; a file
// that was written is shared with another app, which on a phone is what saving means.
import { invoke } from "@tauri-apps/api/core";
import { app } from "../lib/app.svelte";
import { ipc, send, wire } from "../lib/ipc";
import { PICTURES } from "../lib/pictures";

/** The file the user picks, or null when they go back. Tests put one in its place. */
let pick = (accept: string) =>
  new Promise<File | null>((done) => {
    const input = Object.assign(document.createElement("input"), { type: "file", accept });
    input.addEventListener("change", () => done(input.files?.[0] ?? null));
    input.addEventListener("cancel", () => done(null));
    input.click();
  });
export const pickWith = (other: typeof pick) => (pick = other);

type Call = (...args: never[]) => Promise<unknown>;
const calls = ipc as unknown as Record<string, Call>;
function reads(name: keyof typeof ipc, accept: string) {
  const run = calls[name];
  calls[name] = async (...args) => {
    const file = await pick(accept);
    if (!file) return null;
    await send("phone_offer", await file.arrayBuffer(), { headers: { "x-name": encodeURIComponent(file.name) } });
    return run(...args);
  };
}
function writes(name: keyof typeof ipc) {
  const run = calls[name];
  calls[name] = async (...args) => {
    const saved = (await run(...args)) as string | { file: string } | null;
    if (saved) await invoke("phone_share", { name: typeof saved === "string" ? saved : saved.file });
    // Nothing more is said: the share sheet is on screen, and whether the file went anywhere is not known.
    return null;
  };
}

export function bridge() {
  app.phone = true;
  wire.text = true;
  document.documentElement.classList.add("phone", "touch");
  reads("importPalette", ".json,.css,.scss,.less,.csv,.txt,.gpl,.svg,.ase,.aco,application/json,text/*,application/octet-stream,image/*");
  reads("projectOpen", ".zip,application/zip,application/octet-stream");
  reads("backupRestore", ".json,.zip,application/json,application/zip,application/octet-stream");
  reads("analyzeImageFile", PICTURES);
  for (const name of ["exportPalette", "exportColors", "exportText", "exportPng", "projectExport", "backupExport"] as const) writes(name);
}
