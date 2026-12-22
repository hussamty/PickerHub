<script lang="ts">
  // "Capture text region": a still picture of this display, and a rectangle drawn on it. Rust holds
  // the same still and cuts the rectangle out of it, so what was framed is exactly what is read.
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  const english = location.hash.endsWith("-en");
  let backdrop: HTMLCanvasElement;
  type Box = { x: number; y: number; w: number; h: number };
  let box = $state<Box | null>(null);
  let start: { x: number; y: number } | null = null;
  let still = $state({ width: 1, height: 1 });
  let ready = $state(false);

  const clamp = (v: number, low: number, high: number) => Math.max(low, Math.min(high, v));
  const inside = (e: PointerEvent) => ({ x: clamp(e.clientX, 0, innerWidth), y: clamp(e.clientY, 0, innerHeight) });
  const cancel = () => invoke("region_done", { rect: null });
  function take() {
    if (!box || box.w < 3 || box.h < 3) return;
    void invoke("region_done", { rect: [box.x / innerWidth, box.y / innerHeight, box.w / innerWidth, box.h / innerHeight] });
  }
  function down(e: PointerEvent) {
    e.preventDefault();
    if (e.button === 2) return void cancel();
    if (e.button !== 0 || !ready) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    start = inside(e);
    box = null;
  }
  function move(e: PointerEvent) {
    if (!start) return;
    const p = inside(e);
    box = { x: Math.min(start.x, p.x), y: Math.min(start.y, p.y), w: Math.abs(p.x - start.x), h: Math.abs(p.y - start.y) };
  }
  function up() {
    if (!start) return;
    start = null;
    take();
  }
  // The same keys as the regions in Font Finder: arrows move, Shift resizes, Ctrl goes faster.
  function keys(e: KeyboardEvent) {
    const step = e.ctrlKey || e.metaKey ? 24 : 2;
    const arrow = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (e.key === "Escape") void cancel();
    else if (e.key === "Enter") take();
    else if (e.key === "Tab") void invoke("region_next", { back: e.shiftKey });
    else if (arrow && ready) {
      const b = box ?? { x: innerWidth * 0.3, y: innerHeight * 0.45, w: innerWidth * 0.4, h: innerHeight * 0.1 };
      box = e.shiftKey
        ? { ...b, w: clamp(b.w + arrow[0], 8, innerWidth - b.x), h: clamp(b.h + arrow[1], 8, innerHeight - b.y) }
        : { ...b, x: clamp(b.x + arrow[0], 0, innerWidth - b.w), y: clamp(b.y + arrow[1], 0, innerHeight - b.h) };
    } else return;
    e.preventDefault();
  }
  onMount(async () => {
    const bytes = await invoke<ArrayBuffer>("region_still");
    if (bytes.byteLength < 8) return void cancel();
    const size = new DataView(bytes);
    still = { width: size.getUint32(0, true), height: size.getUint32(4, true) };
    backdrop.width = still.width;
    backdrop.height = still.height;
    backdrop.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(bytes, 8), still.width, still.height), 0, 0);
    ready = true;
  });
</script>

<svelte:window onkeydown={keys} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="surface" onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={() => ((start = null), (box = null))} oncontextmenu={(e) => e.preventDefault()}>
  <canvas bind:this={backdrop} aria-hidden="true"></canvas>
  {#if box}
    <div class="box" style:left="{box.x}px" style:top="{box.y}px" style:width="{box.w}px" style:height="{box.h}px">
      <span class="size" dir="ltr">{Math.round((box.w / innerWidth) * still.width)} × {Math.round((box.h / innerHeight) * still.height)}</span>
    </div>
  {:else}
    <div class="shade"></div>
  {/if}
  {#if ready && !box}
    <p dir={english ? "ltr" : "rtl"} lang={english ? "en" : "ar"} role="status">
      <strong>{english ? "Drag around a line of text" : "اسحب حول سطر من النص"}</strong>
      <span>{english ? "or use the arrow keys, with Shift to resize, then Enter." : "أو استخدم الأسهم، ومعها Shift لتغيير الحجم، ثم Enter."}</span>
      <kbd>Esc</kbd><span>{english ? "cancels" : "للإلغاء"}</span>
    </p>
  {/if}
</div>

<style>
  .surface { position: fixed; inset: 0; cursor: crosshair; background: #000; overflow: hidden; touch-action: none; }
  /* The still covers the surface edge to edge, at the display's own pixels. */
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: fill; image-rendering: pixelated; }
  .shade { position: absolute; inset: 0; background: rgb(0 0 0 / 0.38); }
  .box { position: absolute; outline: 2px solid var(--color-brand); box-shadow: 0 0 0 3.5px #111, 0 0 0 200vmax rgb(0 0 0 / 0.38); }
  .size { position: absolute; top: calc(100% + 10px); left: 0; padding: 3px 8px; border-radius: 7px; background: #111; color: #fff; font: 500 12px/1.4 var(--font-mono); white-space: nowrap; }
  p {
    position: absolute;
    top: 32px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 4px 8px;
    max-width: calc(100vw - 48px);
    padding: 10px 18px;
    border-radius: 14px;
    background: #111;
    color: #fff;
    font-size: 14px;
    pointer-events: none;
  }
  strong { font-weight: 600; color: var(--color-brand); }
</style>
