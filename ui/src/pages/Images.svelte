<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { addToPalette, exportColors, useInContrast } from "../lib/actions";
  import type { ImageColor, ImageResult } from "../lib/types";
  import Icon from "../components/Icon.svelte";
  import { images } from "../lib/images.svelte";
  import ImageGuide from "../components/ImageGuide.svelte";

  const COMPACT = 5;

  let over = $state(false);
  let all = $state(app.tools.imageExpanded);
  let cursor = $state<{ x: number; y: number; hex: string } | null>(null);
  let opacity = $state(1);
  let pixelName = $state("");
  $effect(() => {
    const hex = cursor?.hex,
      language = app.language;
    let current = true;
    pixelName = "";
    if (hex)
      ipc
        .describe(hex)
        .then((info) => {
          if (current) pixelName = language === "en" ? info.english : info.name;
        })
        .catch((e) => app.fail(e));
    return () => {
      current = false;
    };
  });
  let canvas: HTMLCanvasElement | null = null;

  const result = $derived(images.result);
  // Most dominant first; equal shares keep the engine's order, so the choice never shuffles.
  const shown = $derived.by(() => {
    if (!result) return [];
    const ordered = result.colors.map((c, i) => ({ c, i })).sort((a, b) => b.c.percent - a.c.percent || a.i - b.i).map((x) => x.c);
    return all ? ordered : ordered.slice(0, COMPACT);
  });
  // Leaders draw out once for each new picture and for each Show all / Show top five; a page that is
  // only revisited shows them at rest.
  let play = $state(images.drawn ? 0 : 1);
  const name = (c: ImageColor) => (app.language === "en" ? c.english : c.name);

  async function take(run: () => Promise<ImageResult | null>) {
    const generation = ++images.generation;
    images.busy = true;
    const started = performance.now();
    try {
      const r = await run();
      if (generation !== images.generation) {
        if (r) URL.revokeObjectURL(r.preview);
        return;
      }
      if (r) {
        app.timed("image-to-colors", started);
        if (images.result) URL.revokeObjectURL(images.result.preview);
        images.result = r;
        all = false;
        cursor = null;
        images.drawn = true;
        play++;
        app.toast("استُخرجت ألوان الصورة");
      }
    } catch (e) {
      if (generation === images.generation) app.fail(e);
    }
    if (generation === images.generation) images.busy = false;
  }
  function example() {
    const image = document.createElement("canvas");
    image.width = 320;
    image.height = 160;
    const ctx = image.getContext("2d")!;
    for (const [i, color] of ["#193A49", "#377E83", "#A6D4C5", "#E9DAB8", "#C35D44"].entries()) {
      ctx.fillStyle = color;
      ctx.fillRect(i * 64, 0, 64, 160);
    }
    image.toBlob((blob) => {
      if (blob) fromFile(new File([blob], "Example.png", { type: "image/png" }));
    });
  }
  async function fromFile(file: File) {
    if (!(file.type ? /^image\/(png|jpeg|webp)$/.test(file.type) : /\.(png|jpe?g|webp)$/i.test(file.name))) {
      app.fail("اختر صورة واحدة بصيغة PNG أو JPG أو WEBP.");
      return;
    }
    if (file.size > 32 << 20) {
      app.fail("اختر صورة أصغر من 32 ميغابايت.");
      return;
    }
    const expected = images.generation + 1;
    await take(async () => {
      const buffer = await file.arrayBuffer();
      if (expected !== images.generation) return null;
      return ipc.analyzeImage(new Uint8Array(buffer), file.name, images.count);
    });
  }
  async function recluster() {
    if (!canvas || !result) return;
    const source = canvas,
      original = result;
    await take(async () => {
      const blob = await new Promise<Blob | null>((resolve) => source.toBlob(resolve));
      if (!blob) return null;
      const next = await ipc.analyzeImage(new Uint8Array(await blob.arrayBuffer()), original.name + ".png", images.count);
      return { ...next, width: original.width, height: original.height };
    });
  }
  async function compare(files: FileList | null) {
    if (!files?.length) return;
    const generation = ++images.generation;
    images.busy = true;
    images.comparisons = [];
    try {
      for (const file of Array.from(files).slice(0, 8)) {
        if (generation !== images.generation) return;
        if (file.size > 32 << 20) throw new Error(t("اختر صورة أصغر من 32 ميغابايت."));
        const analysis = await ipc.analyzeImage(new Uint8Array(await file.arrayBuffer()), file.name, images.count);
        URL.revokeObjectURL(analysis.preview);
        if (generation === images.generation) images.comparisons.push({ name: file.name, colors: analysis.colors.map((c) => c.hex) });
      }
    } catch (e) {
      if (generation === images.generation) app.fail(e);
    } finally {
      if (generation === images.generation) images.busy = false;
    }
  }
  function paste(e: ClipboardEvent) {
    if (e.target instanceof HTMLInputElement) return;
    const file = [...(e.clipboardData?.files ?? [])][0];
    e.preventDefault();
    if (file) fromFile(file);
    else take(() => ipc.pasteImage(images.count));
  }
  function drop(e: DragEvent) {
    e.preventDefault();
    over = false;
    const file = e.dataTransfer?.files[0];
    if (file) fromFile(file);
  }

  // The preview drawn once on an offscreen canvas, so a click reads the exact pixel under it.
  $effect(() => {
    canvas = null;
    if (!result) return;
    const img = new Image();
    img.onload = () => {
      canvas = document.createElement("canvas");
      canvas.width = result.previewWidth;
      canvas.height = result.previewHeight;
      canvas.getContext("2d", { willReadFrequently: true })!.drawImage(img, 0, 0);
    };
    img.src = result.preview;
    return () => {
      img.onload = null;
    };
  });
  function sample(x: number, y: number) {
    if (!canvas || !result) return;
    x = Math.max(0, Math.min(result.previewWidth - 1, Math.round(x)));
    y = Math.max(0, Math.min(result.previewHeight - 1, Math.round(y)));
    const [r, g, b, alpha] = canvas.getContext("2d")!.getImageData(x, y, 1, 1).data;
    if (!alpha) {
      cursor = null;
      app.toast("هذا البكسل شفاف.");
      return;
    }
    opacity = alpha / 255;
    cursor = {
      x,
      y,
      hex:
        "#" +
        [r, g, b]
          .map((v) => v.toString(16).padStart(2, "0"))
          .join("")
          .toUpperCase(),
    };
  }
  function keys(e: KeyboardEvent) {
    if (!result) return;
    const c = cursor ?? { x: result.previewWidth / 2, y: result.previewHeight / 2, hex: "" };
    const step = e.shiftKey ? 10 : 1;
    const moves: Record<string, [number, number]> = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] };
    if (moves[e.key]) { e.preventDefault(); sample(c.x + moves[e.key][0], c.y + moves[e.key][1]); }
    if (e.key === "Enter" && cursor) { app.copy(cursor.hex); app.edit([{ op: "remember", hex: cursor.hex }]); }
  }

  async function colorActions(c: ImageColor, anchor: DOMRect) {
    const i = await app.choose(
      name(c),
      ["نسخ اللون", "فتح في الملتقط", "إضافة إلى لوحة", "استخدام كلون للنص", "استخدام كلون للخلفية"],
      anchor,
    );
    if (i === 0) app.copy(c.hex);
    if (i === 1) {
      app.edit([{ op: "setColor", hex: c.hex }]);
      app.page = 0;
    }
    if (i === 2) addToPalette([c.hex]);
    if (i === 3) useInContrast(c.hex, "fg");
    if (i === 4) useInContrast(c.hex, "bg");
  }
  async function savePalette() {
    const n = await app.prompt("لوحة جديدة من صورة", result!.name, "اسم اللوحة");
    if (n && (await app.edit([{ op: "addPalette", name: n, colors: shown.map((c) => c.hex) }]))) {
      app.paletteId = app.ws!.palettes.at(-1)!.id;
      app.toast("حُفظت الباقة كلوحة جديدة");
    }
  }
  $effect(() => {
    app.tools.imageExpanded = all;
  });
</script>

<svelte:window onpaste={paste} />

<section
  class="glass drop"
  class:compact={!!result}
  class:over
  aria-label={t("تحليل الصورة")}
  ondragover={(e) => { e.preventDefault(); over = true; }}
  ondragleave={() => (over = false)}
  ondrop={drop}
>
  {#if !result}
    <div class="target">
      <span class="well" aria-hidden="true"><Icon name="photo" size={26} /></span>
      <h2>{t("أفلت صورة لاستخراج ألوانها")}</h2>
      <p class="muted">{t("اسحب صورة هنا أو الصقها باستخدام ")}<kbd>Ctrl+V</kbd></p>
      <div class="row center">
        <button class="pill pill-accent" disabled={images.busy} onclick={() => take(() => ipc.analyzeImageFile(images.count))}><Icon name="upload" size={16} />{t("اختيار صورة")}</button>
        <button class="pill" disabled={images.busy} onclick={() => take(() => ipc.pasteImage(images.count))}><Icon name="copy" size={16} />{t("لصق صورة")}</button>
        <button class="pill pill-quiet" disabled={images.busy} onclick={example}>{t("تجربة صورة نموذجية")}</button>
      </div>
      <p class="muted small"><span class="code">PNG · JPG · WEBP · 32 MB</span> · {t("الصورة تبقى على جهازك. تُستخرج الألوان محلياً.")}</p>
    </div>
  {:else}
    <div class="row">
      <button class="pill pill-accent" disabled={images.busy} onclick={() => take(() => ipc.analyzeImageFile(images.count))}><Icon name="upload" size={16} />{t("تغيير الصورة")}</button>
      <button class="pill" disabled={images.busy} onclick={() => take(() => ipc.pasteImage(images.count))}><Icon name="copy" size={16} />{t("لصق صورة")}</button>
    </div>
  {/if}
  <div class="row options">
    <label class="pill pill-quiet compare-btn"><Icon name="palette" size={16} />{t("مقارنة صور")} <input class="compare-input" type="file" accept="image/png,image/jpeg,image/webp" multiple onchange={(e) => compare(e.currentTarget.files)} /></label>
    <label class="count-ctrl"><span class="muted">{t("عدد الألوان")}</span> <input type="range" min="3" max="16" bind:value={images.count} onchange={recluster} /> <span class="code">{images.count}</span></label>
    {#if images.busy}
      <span class="busy" role="status">{t("جارٍ تحليل الصورة…")}</span>
      <button class="pill" onclick={() => { images.generation++; images.busy = false; ipc.cancelImage().catch((e) => app.fail(e)); }}>{t("إلغاء")}</button>
    {/if}
  </div>
</section>

{#if images.comparisons.length}
  <section class="glass comparisons" aria-label={t("مقارنة صور")}>
    {#each images.comparisons as comparison}
      <div class="compare-row">
        <strong dir="auto">{comparison.name}</strong>
        <div class="chips" dir="ltr">
          {#each comparison.colors as hex}<button class="chip swatch-button" style:background={hex} title={hex} aria-label="{t('نسخ اللون')} {hex}" onclick={() => app.copy(hex)}></button>{/each}
        </div>
      </div>
    {/each}
  </section>
{/if}
{#if result}
  <section class="glass result">
    <header class="head">
      <h2 dir="auto">{result.name}</h2>
      <div class="row">
        <button class="pill pill-accent" onclick={savePalette} title={t("حفظ الألوان المعروضة كلوحة في مكتبتك")}><Icon name="device-floppy" size={16} />{t("حفظ اللوحة")} ({shown.length})</button>
        <button class="round" onclick={() => exportColors(result!.name, shown.map((c) => [name(c), c.hex]))} title={t("تصدير الألوان المعروضة")} aria-label={t("تصدير الألوان المعروضة")}><Icon name="download" size={16} /></button>
        <button class="round" onclick={() => addToPalette(shown.map((c) => c.hex))} title={t("إضافة إلى لوحة")} aria-label={t("إضافة إلى لوحة")}><Icon name="plus" size={16} /></button>
      </div>
    </header>

    <ImageGuide
      src={result.preview}
      width={result.previewWidth}
      height={result.previewHeight}
      colors={shown}
      {play}
      {cursor}
      onopen={colorActions}
      onpixel={(fx, fy) => sample(fx * result!.previewWidth, fy * result!.previewHeight)}
      onkey={keys}
    />

    {#if result.colors.length > COMPACT}
      <div class="row">
        <button class="pill" onclick={() => { all = !all; play++; }}><Icon name={all ? "chevrons-up" : "chevrons-down"} size={16} />{all ? t("عرض أبرز {0}", COMPACT) : t("عرض الكل")}</button>
        <span class="muted small">{all ? t("تُعرض الألوان كلها ({0}).", result.colors.length) : t("عرض مختصر: أبرز {0} من {1} ألوان.", COMPACT, result.colors.length)}</span>
      </div>
    {/if}
    <p class="muted small">{t("دقة المعاينة")} <span class="code">{result.previewWidth} × {result.previewHeight}</span></p>
    {#if cursor}
      <div class="pixel row">
        <button class="pill" onclick={() => useInContrast(cursor!.hex,"fg")}>{t("فحص التباين")}</button>
        <span class="chip big" style:background={cursor.hex}></span>
        <span class="code">{cursor.x}, {cursor.y} · {cursor.hex} · {pixelName} · {Math.round(opacity * 100)}%</span>
        <button class="pill" onclick={() => app.copy(cursor!.hex)}>{t("نسخ اللون")}</button>
        <button class="pill" onclick={() => { app.edit([{ op: "setColor", hex: cursor!.hex }]); app.page = 0; }}>{t("فتح في الملتقط")}</button>
        <button class="pill" onclick={() => addToPalette([cursor!.hex])}>{t("إضافة إلى لوحة")}</button>
      </div>
    {/if}
  </section>
{/if}

<style>
  .compare-btn { position: relative; overflow: hidden; }
  .compare-input { position: absolute; width: 1px; height: 1px; opacity: 0; pointer-events: none; }
  .compare-btn:has(input:focus-visible) { outline: 2px solid var(--accent-stroke); outline-offset: -2px; }
  .count-ctrl { display: inline-flex; align-items: center; gap: 8px; }
  .target {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 8px;
    padding: 36px 16px 24px;
    border: 1.5px dashed var(--line);
    border-radius: 18px;
    transition: border-color var(--dur-hover) var(--ease-out), background-color var(--dur-hover) var(--ease-out);
  }
  .over .target {
    border-color: var(--accent-stroke);
    background: var(--tint);
  }
  .well {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    border-radius: 18px;
    background: var(--tint-strong);
    margin-bottom: 4px;
  }
  .target h2 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }
  .center {
    justify-content: center;
    margin-top: 8px;
  }
  .options {
    gap: 12px 16px;
  }
  .busy {
    color: var(--muted);
    font-size: var(--text-label);
  }
  .comparisons {
    padding: 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .compare-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }
  .compare-row strong {
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chips {
    display: flex;
    gap: 4px;
  }
  .swatch-button {
    all: unset;
    width: 24px;
    height: 24px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
    cursor: pointer;
  }
  .drop {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    transition: border-color var(--dur-hover) var(--ease-out), background-color var(--dur-hover) var(--ease-out);
  }
  .drop.compact {
    padding: 12px 16px;
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
  }
  .drop.compact.over {
    border-color: var(--accent-stroke);
  }
  .drop p {
    margin: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .small {
    font-size: var(--text-label);
  }
  .result {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .result p {
    margin: 0;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .head h2 {
    margin: 0;
    font-size: var(--text-title);
  }
  .chip {
    width: 18px;
    height: 18px;
    flex: none;
    border-radius: 5px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .chip.big {
    width: 28px;
    height: 28px;
    border-radius: 8px;
  }
</style>
