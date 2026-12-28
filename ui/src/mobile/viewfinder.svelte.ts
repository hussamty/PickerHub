// The live camera: what it points at, the colors taken from it, and palettes in the QR codes it sees. It is
// open only while its page is on show. The pictures it makes never leave the page; only a patch of one is
// averaged here, and a small grey copy goes to the QR reader in Rust.
import { invoke } from "@tauri-apps/api/core";
import { app } from "../lib/app.svelte";
import { ipc, send } from "../lib/ipc";
import type { NameRow } from "../lib/types";
import { balance, balanced, grey, hexOf, inFrame, patch, settle, type Rgb } from "./camera";

/** The side of the patch that is read, in the frame's own pixels. */
const PATCH = 13;
/** The longer side of the copy a code is looked for in. */
const CODE_SIDE = 960;
export const MAX_TAKEN = 24;
type Source = HTMLVideoElement | HTMLCanvasElement;
const sizeOf = (s: Source) => (s instanceof HTMLVideoElement ? { w: s.videoWidth, h: s.videoHeight } : { w: s.width, h: s.height });
const sheet = (w: number, h: number) => Object.assign(document.createElement("canvas"), { width: w, height: h }).getContext("2d", { willReadFrequently: true })!;

class Camera {
  status = $state<"off" | "asking" | "live" | "refused" | "none">("off");
  /** Where it reads, from 0 to 1 across the view and down it. */
  spot = $state<[number, number]>([0.5, 0.4]);
  /** What the camera sees there, before the light is allowed for. */
  #seen = $state.raw<Rgb | null>(null);
  /** Set from a sheet of white paper; null shows the color as the camera sees it. */
  gains = $state.raw<Rgb | null>(null);
  readonly hex = $derived(this.#seen ? hexOf(balanced(this.#seen, this.gains)) : "");
  row = $state.raw<NameRow | null>(null);
  taken = $state<string[]>([]);
  /** A palette in a QR code in view. */
  code = $state.raw<{ name: string; colors: string[] } | null>(null);
  #put = "";
  canLight = $state(false);
  light = $state(false);
  view = { w: 1, h: 1 };
  /** Whether the phone lets this app use the camera, and whether it would still show its question. */
  permission = () => invoke<{ allowed: boolean; ask: boolean }>("phone_camera").catch(() => ({ allowed: false, ask: true }));
  /** The frames: the video, or a canvas in tests, which have no camera. */
  source: Source | null = null;
  #track: MediaStreamTrack | null = null;
  #timers: ReturnType<typeof setInterval>[] = [];
  #turn = 0;
  #small = sheet(PATCH, PATCH);
  #searching = false;

  async start(video: HTMLVideoElement) {
    const turn = ++this.#turn;
    if (!this.source) {
      this.status = "asking";
      try {
        const stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment", width: { ideal: 1280 }, height: { ideal: 720 } }, audio: false });
        // The page was left while the question was on screen, or the answer came before the page was back.
        if (turn !== this.#turn || document.hidden) {
          stream.getTracks().forEach((t) => t.stop());
          if (turn === this.#turn) this.status = "off";
          return;
        }
        this.#track = stream.getVideoTracks()[0];
        video.srcObject = stream;
        await video.play();
        this.canLight = "torch" in (this.#track.getCapabilities?.() ?? {});
        this.source = video;
      } catch (e) {
        if (turn === this.#turn) this.status = (e as Error)?.name === "NotAllowedError" ? "refused" : "none";
        return;
      }
    }
    this.status = "live";
    this.#timers = [setInterval(() => this.#read(), 90), setInterval(() => this.#search(), 480)];
  }
  /** Another app came to the front, the screen went dark, or this app is back. Android's own question about the
      camera covers the page as well, and must neither close the camera nor be asked again by itself. */
  async follow(video: HTMLVideoElement) {
    if (this.status === "asking") return;
    if (document.hidden) return this.stop();
    if (this.status !== "refused" || (await this.permission()).allowed) await this.start(video);
  }
  /** Asked for by the user after a refusal: the question if Android still shows it, else the phone's settings. */
  async allow(video: HTMLVideoElement) {
    const { allowed, ask } = await this.permission();
    if (allowed || ask) return this.start(video);
    await invoke("phone_settings").catch((e) => app.fail(e));
  }
  stop() {
    this.#turn++;
    this.#timers.forEach(clearInterval);
    this.#timers = [];
    this.#track?.stop();
    if (this.#track) this.source = null;
    this.#track = null;
    this.light = false;
    this.status = "off";
  }
  #read() {
    const s = this.source;
    if (!s) return;
    const size = sizeOf(s);
    if (!size.w) return;
    const [x, y] = inFrame(...this.spot, this.view, size);
    this.#small.drawImage(s, Math.round(x - PATCH / 2), Math.round(y - PATCH / 2), PATCH, PATCH, 0, 0, PATCH, PATCH);
    this.#seen = settle(this.#seen, patch(this.#small.getImageData(0, 0, PATCH, PATCH).data));
    const hex = this.hex;
    if (this.row?.hex !== hex) ipc.names([hex]).then(([row]) => { if (this.hex === row.hex || !this.row) this.row = row; }, () => {});
  }
  async #search() {
    const s = this.source;
    if (!s || this.#searching) return;
    const size = sizeOf(s), scale = Math.min(1, CODE_SIDE / Math.max(size.w, size.h));
    const [w, h] = [Math.round(size.w * scale), Math.round(size.h * scale)];
    if (!w || !h) return;
    this.#searching = true;
    try {
      const x = sheet(w, h);
      x.drawImage(s, 0, 0, w, h);
      const found = await send<{ name: string; colors: string[] } | null>("camera_code", grey(x.getImageData(0, 0, w, h).data), { headers: { "x-width": String(w) } });
      // One that was saved or put aside doesn't come up again while it stays in view.
      if (found && this.key(found) !== this.#put) this.code = found;
    } catch { /* The next frame is half a second away. */ }
    this.#searching = false;
  }
  key = (c: { name: string; colors: string[] }) => c.name + c.colors.join();
  /** Puts the code on show aside. */
  putAside() {
    if (this.code) this.#put = this.key(this.code);
    this.code = null;
  }
  take() {
    const hex = this.hex;
    if (!hex) return;
    navigator.vibrate?.(14);
    app.edit([{ op: "setColor", hex }]);
    if (this.taken.at(-1) !== hex) this.taken = [...this.taken, hex].slice(-MAX_TAKEN);
  }
  /** Sets the light from what it points at now, or goes back to the camera's own. */
  white() {
    if (this.gains) {
      this.gains = null;
      return app.toast("أُلغي ضبط الإضاءة.");
    }
    const gains = this.#seen && balance(this.#seen);
    if (!gains) return app.toast("وجّه الدائرة إلى ورقة بيضاء، ثم اضغط «ضبط الإضاءة» مرة أخرى.");
    this.gains = gains;
    app.toast("ضُبطت الإضاءة، فالألوان الآن أقرب إلى حقيقتها.");
  }
  async torch() {
    try {
      await this.#track?.applyConstraints({ advanced: [{ torch: !this.light } as MediaTrackConstraintSet] });
      this.light = !this.light;
    } catch (e) { app.fail(e); }
  }
  /** The whole frame as a picture file. */
  async shot(): Promise<File | null> {
    const s = this.source;
    if (!s) return null;
    const { w, h } = sizeOf(s), x = sheet(w, h);
    x.drawImage(s, 0, 0, w, h);
    const blob = await new Promise<Blob | null>((done) => x.canvas.toBlob(done, "image/jpeg", 0.92));
    return blob && new File([blob], "camera.jpg", { type: "image/jpeg" });
  }
}
export const camera = new Camera();
