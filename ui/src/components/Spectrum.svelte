<script lang="ts">
  // Saturation and brightness in a square, hue on a rail below it. `oninput` follows every step of a
  // drag; `onchange` comes once, when it ends. The hue is kept while the color passes through grey.
  import { t } from "../lib/i18n";
  import { hexToHsv, hsvToHex } from "../lib/color-tools";
  import { untrack, type Snippet } from "svelte";

  let { hex, oninput, onchange, height = 120, beside }: { hex: string; oninput: (hex: string) => void; onchange: (hex: string) => void; height?: number; /** Shown at the end of the hue rail. */ beside?: Snippet } = $props();
  let hsv = $state<[number, number, number]>(untrack(() => hexToHsv(hex)));
  let dragging = $state(false);
  const shown = $derived(hsvToHex(...hsv));
  // A color set from outside moves the handles; the color they themselves produced does not.
  $effect(() => {
    const next = hex;
    untrack(() => {
      if (dragging || next.toUpperCase() === hsvToHex(...hsv)) return;
      const [h, s, v] = hexToHsv(next);
      hsv = [s === 0 || v === 0 ? hsv[0] : h, v === 0 ? hsv[1] : s, v];
    });
  });
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  function at(e: PointerEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    hsv = [hsv[0], clamp((e.clientX - r.left) / r.width), 1 - clamp((e.clientY - r.top) / r.height)];
    oninput(hsvToHex(...hsv));
  }
  function settle() {
    if (!dragging) return;
    dragging = false;
    onchange(hsvToHex(...hsv));
  }
  function keys(e: KeyboardEvent) {
    const step = e.shiftKey ? 0.1 : 0.01;
    const move = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, step], ArrowDown: [0, -step] }[e.key];
    if (!move) return;
    e.preventDefault();
    hsv = [hsv[0], clamp(hsv[1] + move[0]), clamp(hsv[2] + move[1])];
    oninput(hsvToHex(...hsv));
    onchange(hsvToHex(...hsv));
  }
</script>

<div
  class="spectrum"
  dir="ltr"
  role="slider"
  tabindex="0"
  aria-label={t("قوة اللون وسطوعه")}
  aria-valuetext={shown}
  aria-valuenow={Math.round(hsv[1] * 100)}
  style:height="{height}px"
  style:--hue="hsl({hsv[0]} 100% 50%)"
  onpointerdown={(e) => { dragging = true; e.currentTarget.setPointerCapture(e.pointerId); at(e); }}
  onpointermove={(e) => dragging && at(e)}
  onpointerup={settle}
  onpointercancel={settle}
  onkeydown={keys}
>
  <span class="handle" style:left="{hsv[1] * 100}%" style:top="{(1 - hsv[2]) * 100}%" style:background={shown}></span>
</div>
<div class="rail">
  <input class="hue" dir="ltr" type="range" min="0" max="359" step="1" value={Math.round(hsv[0])} aria-label={t("درجة اللون")}
    oninput={(e) => { dragging = true; hsv = [+e.currentTarget.value, hsv[1], hsv[2]]; oninput(hsvToHex(...hsv)); }} onchange={settle} />
  {@render beside?.()}
</div>

<style>
  .spectrum {
    position: relative;
    flex: none;
    border-radius: 14px;
    background:
      linear-gradient(to top, #000, transparent),
      linear-gradient(to right, #fff, var(--hue));
    cursor: crosshair;
    --hand: precision;
    touch-action: none;
  }
  .handle {
    position: absolute;
    width: 14px;
    height: 14px;
    border-radius: 999px;
    border: 2px solid #fff;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.5), 0 2px 6px rgb(0 0 0 / 0.4);
    translate: -50% -50%;
    pointer-events: none;
  }
  :global(:root.touch) .handle {
    width: 22px;
    height: 22px;
    border-width: 3px;
  }
  .rail {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .hue {
    appearance: none;
    flex: 1;
    min-width: 0;
    height: 4px;
    border-radius: 999px;
    background: linear-gradient(to right, hsl(0 100% 50%), hsl(60 100% 50%), hsl(120 100% 50%), hsl(180 100% 50%), hsl(240 100% 50%), hsl(300 100% 50%), hsl(360 100% 50%));
    margin: 10px 0 4px;
  }
  .hue::-webkit-slider-thumb {
    appearance: none;
    width: 20px;
    height: 20px;
    border-radius: 999px;
    background: var(--color-brand);
    border: 2px solid var(--canvas);
    box-shadow: 0 2px 8px rgb(0 0 0 / 0.35);
  }
</style>
