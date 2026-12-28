// A newer version of the app: looked for when the user asks, then fetched and installed. One state for both apps and for
// as long as the app is open, so a download goes on while the settings are closed and is there when they open again.
import { app } from "./app.svelte";
import { ipc, type Update } from "./ipc";
import type { AppError } from "./types";

class Updates {
  /** Whether this build can update itself (update.rs, in src-tauri and in mobile); null until it has said so. */
  supported = $state<boolean | null>(null);
  doing = $state<"" | "checking" | "fetching" | "installing">("");
  checked = $state(false);
  offer = $state.raw<Update | null>(null);
  /** How much of the offer is here, from 0 to 1. */
  done = $state(0);
  /** Why the last press came to nothing: it stands by the button until the next one. */
  problem = $state("");
  private known = false;

  look() {
    if (this.known) return;
    this.known = true;
    ipc.updateSupported().then((v) => (this.supported = v)).catch(() => {});
  }

  async check() {
    this.doing = "checking";
    this.checked = false;
    this.problem = "";
    try {
      this.offer = await ipc.updateCheck();
      this.checked = true;
    } catch (e) {
      this.problem = app.reason(e);
    }
    this.doing = "";
  }

  /** On a phone Android asks before it installs; a computer is asked for here, as it restarts the app. */
  async install() {
    if (!app.phone && !(await app.confirm("تثبيت التحديث", "يُعاد تشغيل PickerHub بعد التثبيت، وتبقى مكتبتك كما هي", false, "تثبيت وإعادة تشغيل"))) return;
    this.done = 0;
    this.problem = "";
    this.doing = "fetching";
    try {
      await ipc.updateInstall(({ done, total }) => {
        this.done = done / total;
        if (done >= total) this.doing = "installing";
      });
    } catch (e) {
      // A library that could not be saved is the app's own alarm; the rest concerns only the update.
      if ((e as AppError)?.code === "io") app.fail(e);
      else this.problem = app.reason(e);
    }
    this.doing = "";
  }
}

export const updates = new Updates();
