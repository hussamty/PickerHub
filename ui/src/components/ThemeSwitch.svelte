<script lang="ts">
  // Light and dark as one physical switch: a knob slides in a recessed track, and its pixel moon
  // bursts apart and gathers again as a sun. Clicking plays the change; dragging the knob scrubs it,
  // and the theme turns at the midpoint. Track and knob are drawn by CSS in the theme's own tokens;
  // only the pixels are painted.
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";

  const W = 64, H = 36, Inset = 4, Knob = H - Inset * 2, Travel = W - Inset * 2 - Knob, Cell = 2;
  const Moon = ["...###...", "..###....", ".###...#.", ".###.....", ".###.....", ".####....", "..######.", "...####..", "........."];
  const Sun = ["....#....", ".#.....#.", "...###...", "..#####..", "#.#####.#", "..#####..", "...###...", ".#.....#.", "....#...."];

  // The same seeded plan as 1.x: each pixel's start in the moon, end in the sun, and outward throw.
  function cells(art: string[]) {
    const out: [number, number][] = [];
    art.forEach((row, y) => [...row].forEach((c, x) => c === "#" && out.push([x, y])));
    return out;
  }
  function seeded(seed: number) {
    let s = seed >>> 0;
    return () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296;
  }
  const moon = cells(Moon), sun = cells(Sun), rnd = seeded(7);
  const pixels = Array.from({ length: Math.max(moon.length, sun.length) }, (_, i) => {
    const a = rnd() * Math.PI * 2, reach = 2 + rnd() * 3;
    return { from: moon[i % moon.length], to: sun[(i * 5) % sun.length], fling: [Math.cos(a) * reach, Math.sin(a) * reach] };
  });

  let canvas: HTMLCanvasElement;
  let t01 = $state(app.theme === "light" ? 1 : 0);
  let dragging = false, moved = false, pressX = 0, pressT = 0, raf = 0;
  // The theme edit sent at the midpoint, until Rust has answered it.
  let saving = 0;

  const lerp = (a: number, b: number, k: number) => Math.round(a + (b - a) * k);

  function draw() {
    const ctx = canvas?.getContext("2d");
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Knob * dpr) {
      canvas.width = Knob * dpr;
      canvas.height = Knob * dpr;
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, Knob, Knob);
    // White pixels on the dark knob, brand black on the light one.
    const k = t01;
    ctx.fillStyle = `rgb(${lerp(244, 17, k)} ${lerp(244, 17, k)} ${lerp(238, 17, k)})`;
    const eased = k * k * (3 - 2 * k), burst = Math.sin(Math.PI * k);
    const o = (Knob - Moon.length * Cell) / 2;
    for (const p of pixels) {
      const px = p.from[0] + (p.to[0] - p.from[0]) * eased, py = p.from[1] + (p.to[1] - p.from[1]) * eased;
      const x = o + px * Cell + p.fling[0] * burst, y = o + py * Cell + p.fling[1] * burst;
      ctx.fillRect(Math.round(x * 2) / 2, Math.round(y * 2) / 2, Cell, Cell);
    }
  }

  function set(v: number) {
    const before = t01 >= 0.5;
    t01 = v;
    draw();
    if ((t01 >= 0.5) !== before) {
      saving++;
      void app.setting("theme", t01 >= 0.5 ? "light" : "dark").finally(() => saving--);
    }
  }
  function glide(target: number) {
    cancelAnimationFrame(raf);
    raf = 0;
    if (!app.motion) {
      set(target);
      return;
    }
    const from = t01, start = performance.now(), span = 140 + 220 * Math.abs(target - from);
    const step = (now: number) => {
      const p = Math.min(1, (now - start) / span);
      set(from + (target - from) * (1 - Math.pow(1 - p, 3)));
      raf = p < 1 ? requestAnimationFrame(step) : 0;
    };
    raf = requestAnimationFrame(step);
  }
  function toggle() {
    if (app.ws?.followSystemTheme) app.setting("followSystemTheme", false);
    glide(t01 >= 0.5 ? 0 : 1);
  }

  // Follow the saved theme when it changes elsewhere (Settings, the system theme, the launcher).
  $effect(() => {
    const want = app.theme === "light" ? 1 : 0;
    if (!dragging && !raf && !saving && Math.round(t01) !== want) {
      t01 = want;
      draw();
    }
  });
  onMount(draw);

  function down(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    cancelAnimationFrame(raf);
    raf = 0;
    dragging = true;
    moved = false;
    pressX = e.clientX;
    pressT = t01;
  }
  function move(e: PointerEvent) {
    if (!dragging) return;
    // The knob travels toward the end of the line: rightward in English, leftward in Arabic.
    const dx = (e.clientX - pressX) * (app.language === "ar" ? -1 : 1);
    if (Math.abs(dx) > 3) moved = true;
    if (moved) set(Math.min(1, Math.max(0, pressT + dx / Travel)));
  }
  function up() {
    if (!dragging) return;
    dragging = false;
    if (moved) {
      if (app.ws?.followSystemTheme) app.setting("followSystemTheme", false);
      glide(t01 >= 0.5 ? 1 : 0);
    } else toggle();
  }
</script>

<button
  class="switch"
  role="switch"
  aria-checked={t01 >= 0.5}
  aria-label={t("تبديل المظهر بين الفاتح والداكن")}
  title={t("تبديل المظهر بين الفاتح والداكن")}
  style:--k={t01}
  style:--travel="{Travel}px"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onkeydown={(e) => {
    if (e.key === " " || e.key === "Enter") {
      e.preventDefault();
      toggle();
    }
  }}
>
  <span class="thumb" aria-hidden="true">
    <canvas bind:this={canvas} style:width="{Knob}px" style:height="{Knob}px"></canvas>
  </span>
</button>

<style>
  .switch {
    all: unset;
    position: relative;
    display: block;
    flex: none;
    box-sizing: border-box;
    width: 64px;
    height: 36px;
    border-radius: 999px;
    border: 1px solid var(--glass-control-line);
    background: var(--glass-sheen), var(--glass-control-fill);
    box-shadow: var(--glass-control-shadow);
    cursor: pointer;
    touch-action: none;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .switch:hover {
      background-color: var(--glass-control-hover);
    }
  }
  .switch:active {
    box-shadow: var(--glass-pressed-shadow);
  }
  /* The thumb is a raised tile that turns from charcoal to paper white as it travels. */
  .thumb {
    --toward-end: 1;
    position: absolute;
    top: 3px;
    inset-inline-start: 3px;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 999px;
    background: color-mix(in srgb, #ffffff calc(var(--k) * 100%), #2e2e2b);
    box-shadow:
      0 1px 3px rgb(0 0 0 / 0.3),
      inset 0 1px 0 rgb(255 255 255 / calc(0.14 + var(--k) * 0.5));
    transform: translate3d(calc(var(--k) * var(--travel) * var(--toward-end)), 0, 0);
  }
  :global([dir="rtl"]) .thumb {
    --toward-end: -1;
  }
  canvas {
    display: block;
  }
</style>
