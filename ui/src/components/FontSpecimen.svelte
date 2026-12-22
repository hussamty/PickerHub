<script lang="ts">
  // Text drawn by the engine with one exact font file: no installed font, no fallback and no made-up
  // bold can stand in for it. The engine sends coverage; the color is the text color here.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { draw } from "../lib/fonts.svelte";
  import type { FontSpot } from "../lib/types";

  let {
    font,
    text,
    size = 26,
    over,
    width,
    label,
  }: {
    font: { faceId: string; axes: Record<string, number>; arabicForms?: boolean };
    text: string;
    /** CSS pixels an em, or, over a crop, for the crop's whole width (`width`). */
    size?: number;
    over?: { place: FontSpot; width: number; height: number };
    width?: number;
    label: string;
  } = $props();
  let canvas = $state<HTMLCanvasElement>();
  let failed = $state(false);
  let shown = $state({ width: 0, height: 0 });

  $effect(() => {
    const el = canvas;
    // Drawn again when the text color changes with the appearance.
    void app.theme;
    if (!el || !text || (over && !width)) return;
    const dpr = Math.min(devicePixelRatio || 1, 2);
    const scale = over ? ((width ?? 0) * dpr) / over.width : size * dpr;
    let current = true;
    draw({
      faceId: font.faceId,
      axes: { ...font.axes },
      arabicForms: !!font.arabicForms,
      text,
      ...(over && { over: [{ ...over.place }, over.width, over.height] as [FontSpot, number, number] }),
      size: Math.round(scale * 1000) / 1000,
    })
      .then((mask) => {
        if (!current) return;
        failed = false;
        el.width = mask.width;
        el.height = mask.height;
        shown = { width: mask.width / dpr, height: mask.height / dpr };
        const ctx = el.getContext("2d")!;
        const [r, g, b] = (getComputedStyle(el).color.match(/[\d.]+/g) ?? ["0", "0", "0"]).map(Number);
        const pixels = ctx.createImageData(mask.width, mask.height);
        for (let i = 0; i < mask.data.length; i++) {
          pixels.data[i * 4] = r;
          pixels.data[i * 4 + 1] = g;
          pixels.data[i * 4 + 2] = b;
          pixels.data[i * 4 + 3] = mask.data[i];
        }
        ctx.putImageData(pixels, 0, 0);
      })
      .catch(() => current && (failed = true));
    return () => {
      current = false;
    };
  });
</script>

{#if failed}
  <span class="muted failed">{t("هذا الخط لا يحوي كل حروف النص")}</span>
{/if}
<!-- The canvas shows text: to assistive technology it is a picture with that text as its name. -->
<span class="picture" role="img" aria-label={label} hidden={failed}><canvas bind:this={canvas} style:width="{shown.width}px" style:height="{shown.height}px"></canvas></span>

<style>
  canvas { display: block; max-width: none; flex: none; }
  .picture { display: block; flex: none; }
  .picture[hidden] { display: none; }
  .failed { font-size: var(--text-label); }
</style>
