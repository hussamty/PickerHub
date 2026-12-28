<script lang="ts">
  // The picture and a candidate, at one scale and on one baseline: one above the other, or laid over
  // each other. The engine places the drawing where the match put it; nothing here moves it.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { fonts, type Region } from "../lib/fonts.svelte";
  import type { FontCandidate, FontRun } from "../lib/types";
  import Choice from "./Choice.svelte";
  import FontSpecimen from "./FontSpecimen.svelte";

  let { region, run, candidate }: { region: Region; run: FontRun; candidate: FontCandidate } = $props();
  let mode = $state(0);
  let mix = $state(50);
  let room = $state(0);
  let crop = $state.raw<{ url: string; width: number; height: number } | null>(null);

  // The picture the answer was given for: while the region is being moved, its old answer and its old
  // picture stay together.
  $effect(() => {
    void region.answer;
    let current = true;
    fonts
      .crop(region)
      .then((c) => current && (crop = c))
      .catch((e) => current && app.fail(e));
    return () => {
      current = false;
    };
  });
  /** As wide as there is room for, without blowing a small crop up or filling the page with a tall one. */
  const width = $derived(crop ? Math.floor(Math.min(room, crop.width * 4, (170 * crop.width) / crop.height)) : 0);
  const height = $derived(crop ? (width * crop.height) / crop.width : 0);
  const over = $derived(crop && { place: candidate.place, width: crop.width, height: crop.height });
  const label = $derived(t("النص مرسوماً بخط {0} {1}", candidate.family, candidate.style));
</script>

<div class="compare" bind:clientWidth={room}>
  {#if crop && over && width}
    {#if mode === 0}
      <div class="pair" dir="ltr">
        <img src={crop.url} alt={t("النص في الصورة")} style:width="{width}px" style:height="{height}px" />
        <div class="drawn" style:width="{width}px" style:height="{height}px"><FontSpecimen font={candidate} text={run.text} {over} {width} {label} /></div>
      </div>
    {:else}
      <div class="stack" dir="ltr" style:width="{width}px" style:height="{height}px">
        <img src={crop.url} alt={t("النص في الصورة")} style:opacity={1 - mix / 100} />
        <div class="above" style:opacity={mix / 100}><FontSpecimen font={candidate} text={run.text} {over} {width} {label} /></div>
      </div>
    {/if}
  {:else}
    <div class="wait"></div>
  {/if}
  <div class="controls">
    <Choice options={["جنباً إلى جنب", "فوق بعضهما"]} value={mode} onchange={(i) => (mode = i)} label="طريقة المقارنة" />
    {#if mode === 1}
      <label class="mix"><span>{t("الصورة")}</span><input type="range" min="0" max="100" bind:value={mix} aria-label={t("الانتقال بين الصورة والخط")} /><span>{t("الخط")}</span></label>
    {/if}
  </div>
</div>

<style>
  .compare { display: grid; gap: 12px; min-width: 0; }
  .pair { display: grid; justify-items: center; gap: 2px; }
  img { display: block; border-radius: 8px 8px 0 0; max-width: none; }
  .drawn { overflow: hidden; border-radius: 0 0 8px 8px; background: var(--raised); color: var(--ink); }
  .stack { position: relative; justify-self: center; overflow: hidden; border-radius: 8px; background: var(--raised); }
  .stack img { width: 100%; height: 100%; border-radius: 0; }
  /* A color no picture's own text is likely to have, so what sticks out is the font. */
  .above { position: absolute; inset: 0; color: #e4004e; }
  .wait { height: 120px; border-radius: 8px; background: var(--tint); }
  .controls { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; min-height: 40px; }
  .mix { display: flex; align-items: center; gap: 8px; font-size: var(--text-label); }
  input { width: 150px; accent-color: var(--color-brand); }
</style>
