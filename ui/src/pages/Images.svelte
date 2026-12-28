<script lang="ts">
  import { untrack } from "svelte";
  import { app } from "../lib/app.svelte";
  import { ipc, superseded } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { addToPalette, anchorOf, exportColors, newPalette, sendColors, useInContrast } from "../lib/actions";
  import type { ImageColor, ImageResult } from "../lib/types";
  import type { MenuItem } from "../lib/app.svelte";
  import Dock from "../components/Dock.svelte";
  import Icon from "../components/Icon.svelte";
  import { images } from "../lib/images.svelte";
  import { MAX_BYTES, PICTURES, isImage, readable } from "../lib/pictures";
  import { sharedColors } from "../lib/shared-colors";
  import { boards } from "../lib/boards.svelte";
  import { fonts } from "../lib/fonts.svelte";
  import { CAMERA_PAGE, FONT_PAGE } from "../lib/tools";
  import ImageGuide from "../components/ImageGuide.svelte";

  const COMPACT = 5;

  let all = $state(app.tools.imageExpanded);
  let cursor = $state<{ x: number; y: number; hex: string; /** The point in the original picture. */ real?: { x: number; y: number } } | null>(null);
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
      if (generation === images.generation && !superseded(e)) app.fail(e);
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
    const expected = images.generation + 1;
    await take(async () => {
      const picture = await readable(file);
      const buffer = await picture.arrayBuffer();
      if (expected !== images.generation) return null;
      return ipc.analyzeImage(new Uint8Array(buffer), file.name, images.count, "images");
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
      return { ...next, width: original.width, height: original.height, source: original.source };
    });
  }
  const MOST = 8;
  /** Reads several pictures one after the other. A file that can't be read, or one past the eighth, is
   *  named with the reason; the others go on. */
  async function compare(files: FileList | null) {
    if (!files?.length) return;
    const generation = ++images.generation;
    const list = [...files];
    images.busy = true;
    images.comparisons = [];
    images.leftOut = [];
    let read = 0;
    for (const file of list) {
      if (generation !== images.generation) return;
      const leave = (why: string) => images.leftOut.push({ name: file.name, why });
      if (!isImage(file)) leave("ليست صورة");
      else if (file.size > MAX_BYTES) leave("أكبر من 32 ميغابايت");
      else if (read >= MOST) leave("تُقارن ثماني صور معاً على الأكثر");
      else {
        read++;
        try {
          const analysis = await ipc.analyzeImage(new Uint8Array(await (await readable(file)).arrayBuffer()), file.name, images.count);
          URL.revokeObjectURL(analysis.preview);
          if (generation === images.generation) images.comparisons.push({ name: file.name, colors: analysis.colors.map((c) => ({ hex: c.hex, percent: c.percent })) });
        } catch (e) {
          if (superseded(e)) return;
          leave("تعذّرت قراءتها");
        }
      }
    }
    if (generation === images.generation) images.busy = false;
  }
  /** The picture itself, as it is shown here, goes on the moodboard. */
  async function toBoard() {
    if (!canvas || !result) return;
    const name = bare(result.name);
    canvas.toBlob(async (b) => {
      if (!b) return;
      await boards.addPictures([new File([b], `${name}.png`, { type: "image/png" })]);
      app.toast("أُضيف إلى {0}", undefined, [boards.current?.name ?? ""]);
    }, "image/png");
  }
  const bare = (file: string) => file.replace(/\.[a-z0-9]{2,5}$/i, "");
  const shared = $derived(sharedColors(images.comparisons));
  function paste(e: ClipboardEvent) {
    if (e.target instanceof HTMLInputElement) return;
    const file = [...(e.clipboardData?.files ?? [])][0];
    e.preventDefault();
    if (file) fromFile(file);
    else take(() => ipc.pasteImage(images.count, "images"));
  }
  // An image dropped anywhere in the window (components/DropImage.svelte) is read here.
  $effect(() => {
    const file = images.pending;
    if (!file) return;
    images.pending = null;
    untrack(() => fromFile(file));
  });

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
    exact(x, y);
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
  let asked = 0;
  /** The preview is at most 768 px, so each of its pixels stands for many. The original's own pixel takes
   *  its place as soon as it is read; when the original is gone, the preview's stays. */
  async function exact(x: number, y: number) {
    const from = result;
    const turn = ++asked;
    if (!from?.source || (from.width === from.previewWidth && from.height === from.previewHeight)) return;
    try {
      const p = await ipc.imagePixel(from.source, (x + 0.5) / from.previewWidth, (y + 0.5) / from.previewHeight);
      if (turn !== asked || !cursor || result !== from || !p.alpha) return;
      opacity = p.alpha;
      cursor = { ...cursor, hex: p.hex, real: { x: p.x, y: p.y } };
    } catch { /* The preview's color is on show already. */ }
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
      ["نسخ اللون", "فتح في منتقي الألوان", "إضافة إلى لوحة…", "استخدام كلون للنص", "استخدام كلون للخلفية"],
      anchor,
    );
    if (i === 0) app.copy(c.hex);
    if (i === 1) {
      app.edit([{ op: "setColor", hex: c.hex }]);
      app.page = 0;
    }
    if (i === 2) addToPalette([c.hex], anchor);
    if (i === 3) useInContrast(c.hex, "fg");
    if (i === 4) useInContrast(c.hex, "bg");
  }
  const open = () => take(() => ipc.analyzeImageFile(images.count, "images"));
  const pasted = () => take(() => ipc.pasteImage(images.count, "images"));
  let several = $state<HTMLInputElement>();
  /** What else can be done with the picture, in a narrow window. */
  async function more(e: MouseEvent) {
    const anchor = anchorOf(e);
    const all: [MenuItem, () => unknown, boolean?][] = [
      ["تصدير الألوان المعروضة", () => exportColors(bare(result!.name), shown.map((c) => [name(c), c.hex]), anchor)],
      ["إضافة الصورة إلى لوحة إلهام", toBoard],
      ["معرفة خطوط هذه الصورة", () => { fonts.pending = result!.source!; app.page = FONT_PAGE; }, !!result?.source && !app.phone],
      ["مقارنة عدة صور", () => several?.click()],
      ["لصق صورة", pasted, !app.phone],
    ];
    const list = all.filter(([, , has = true]) => has);
    const i = await app.choose("خيارات الصورة", list.map(([l]) => l), anchor);
    if (i != null) await list[i][1]();
  }
  /** What to do with the pixel that was pressed. */
  async function pixelMenu(e: MouseEvent) {
    const { hex } = cursor!;
    const i = await app.choose(pixelName || hex, ["فتح في منتقي الألوان", "استخدام كلون للنص", "استخدام كلون للخلفية"], anchorOf(e));
    if (i === 0) {
      app.edit([{ op: "setColor", hex }]);
      app.page = 0;
    }
    if (i === 1) useInContrast(hex, "fg");
    if (i === 2) useInContrast(hex, "bg");
  }
  const savePalette = () => newPalette(bare(result!.name), shown.map((c) => c.hex), "لوحة جديدة من صورة");
  const source = $derived({ name: result?.name.replace(/\.[a-z0-9]{2,5}$/i, "") ?? "", colors: shown.map((c) => ({ hex: c.hex, name: name(c), share: c.percent })) });
  $effect(() => {
    app.tools.imageExpanded = all;
  });
</script>

<svelte:window onpaste={paste} />

{#snippet waiting()}
  {#if images.busy}
    <div class="row">
      <span class="busy" role="status">{t("جارٍ قراءة الصورة…")}</span>
      <button class="pill" onclick={() => { images.generation++; images.busy = false; ipc.cancelImage().catch((e) => app.fail(e)); }}>{t("إلغاء")}</button>
    </div>
  {/if}
{/snippet}
{#snippet count()}
  <label class="count-ctrl"><span class="muted">{t("عدد الألوان")}</span> <input type="range" min="3" max="16" bind:value={images.count} onchange={recluster} /> <span class="code">{images.count}</span></label>
{/snippet}

{#if app.compact}
  <input class="compare-input" type="file" accept={PICTURES} multiple tabindex="-1" aria-hidden="true" bind:this={several} onchange={(e) => { compare(e.currentTarget.files); e.currentTarget.value = ""; }} />
  {#if !result}
    <section class="glass start">
      <span class="well" aria-hidden="true"><Icon name="photo" size={28} /></span>
      <h2>{t("استخراج الألوان من صورة")}</h2>
      <p class="muted">{t("اختر صورة، وتظهر أبرز ألوانها بأسمائها ورموزها.")}</p>
      <div class="row center">
        <button class="pill" disabled={images.busy} onclick={example}>{t("تجربة مثال")}</button>
        <button class="pill" disabled={images.busy} onclick={() => several?.click()}>{t("مقارنة عدة صور")}</button>
      </div>
    </section>
  {/if}
  {@render waiting()}
{:else}
<section class="glass drop" class:short={!!result} aria-label={t("استخراج ألوان الصورة")}>
  {#if !result}
    <div class="target">
      <span class="well" aria-hidden="true"><Icon name="photo" size={26} /></span>
      <h2>{t("أفلت صورة هنا")}</h2>
      <p class="muted">{t("PNG أو JPG أو WEBP، حتى 32 ميغابايت")}</p>
      <div class="row center">
        <button class="pill pill-accent" disabled={images.busy} onclick={open}><Icon name="upload" size={16} />{t("اختيار صورة")}</button>
        <button class="pill" disabled={images.busy} onclick={pasted}><Icon name="copy" size={16} />{t("لصق صورة")}<kbd>{app.platform === "macos" ? "⌘V" : "Ctrl+V"}</kbd></button>
        <button class="pill pill-quiet" disabled={images.busy} onclick={example}>{t("تجربة مثال")}</button>
      </div>
    </div>
  {:else}
    <div class="row">
      <button class="pill pill-accent" disabled={images.busy} onclick={open}><Icon name="upload" size={16} />{t("تغيير الصورة")}</button>
      <button class="pill" disabled={images.busy} onclick={pasted}><Icon name="copy" size={16} />{t("لصق صورة")}</button>
    </div>
  {/if}
  <div class="row options">
    <label class="pill pill-quiet compare-btn"><Icon name="palette" size={16} />{t("مقارنة عدة صور")} <input class="compare-input" type="file" accept={PICTURES} multiple onchange={(e) => compare(e.currentTarget.files)} /></label>
    {@render count()}
    {@render waiting()}
  </div>
</section>
{/if}

{#if images.comparisons.length || images.leftOut.length}
  <section class="glass comparisons" aria-label={t("مقارنة عدة صور")}>
    {#if images.comparisons.length > 1}
      <div class="compare-row together">
        <strong>{t("ألوان مشتركة")}</strong>
        {#if shared.length}
          <div class="chips">
            {#each shared as c (c.hex)}<button class="chip swatch-button" style:background={c.hex} title={`${c.hex} · ${t("في {0} صور", c.pictures.length)}`} aria-label={`${t("نسخ اللون")} ${c.hex}، ${t("في {0} صور", c.pictures.length)}`} onclick={() => app.copy(c.hex)}></button>{/each}
          </div>
          <div class="row-actions">
            <button class="pill" onclick={() => newPalette(t("ألوان مشتركة"), shared.map((c) => c.hex), "لوحة جديدة من صورة")}>{t("حفظ كلوحة")}</button>
            <button class="round" onclick={(e) => sendColors({ name: t("ألوان مشتركة"), colors: shared }, anchorOf(e))} aria-haspopup="menu" title={t("استخدام في…")} aria-label={t("استخدام في…") + ": " + t("ألوان مشتركة")}><Icon name="send" size={16} /></button>
          </div>
        {:else}<span class="muted">{t("لا لون يتكرر في صورتين.")}</span>{/if}
      </div>
    {/if}
    {#each images.comparisons as comparison, i (i + comparison.name)}
      <div class="compare-row">
        <strong dir="auto">{comparison.name}</strong>
        <div class="chips">
          {#each comparison.colors as c, k (k)}<button class="chip swatch-button" style:background={c.hex} title={c.hex} aria-label="{t('نسخ اللون')} {c.hex}" onclick={() => app.copy(c.hex)}></button>{/each}
        </div>
        <div class="row-actions">
          <button class="pill" onclick={() => newPalette(bare(comparison.name), comparison.colors.map((c) => c.hex), "لوحة جديدة من صورة")}>{t("حفظ كلوحة")}</button>
          <button class="round" onclick={(e) => sendColors({ name: bare(comparison.name), colors: comparison.colors.map((c) => ({ hex: c.hex, share: c.percent })) }, anchorOf(e))} aria-haspopup="menu" title={t("استخدام في…")} aria-label={t("استخدام في…") + ": " + comparison.name}><Icon name="send" size={16} /></button>
        </div>
      </div>
    {/each}
    {#if images.leftOut.length}
      <div class="left-out" role="status">
        <p><b>{t("صور لم تُقارن: {0}", images.leftOut.length)}</b></p>
        <ul>{#each images.leftOut as x, i (i + x.name)}<li><bdi>{x.name}</bdi> <span class="muted">{t(x.why)}</span></li>{/each}</ul>
      </div>
    {/if}
  </section>
{/if}
{#if result}
  <section class="glass result">
    <header class="head">
      <h2 dir="auto">{result.name}</h2>
      {#if app.compact}<button class="pill" disabled={images.busy} onclick={open}><Icon name="photo" size={16} />{t("تغيير الصورة")}</button>
      {:else}<div class="row">
        <button class="pill pill-accent" onclick={savePalette} title={t("حفظ الألوان المعروضة كلوحة")}><Icon name="device-floppy" size={16} />{t("حفظ اللوحة")} ({shown.length})</button>
        {#if result.source}<button class="pill" onclick={() => { fonts.pending = result!.source!; app.page = FONT_PAGE; }}><Icon name="typography" size={16} />{t("معرفة خطوط هذه الصورة")}</button>{/if}
        <button class="round" onclick={() => exportColors(result!.name, shown.map((c) => [name(c), c.hex]))} title={t("تصدير الألوان المعروضة")} aria-label={t("تصدير الألوان المعروضة")}><Icon name="download" size={16} /></button>
        <button class="pill" onclick={(e) => sendColors(source, anchorOf(e))} aria-haspopup="menu"><Icon name="send" size={16} />{t("استخدام في…")}</button>
        <button class="pill" onclick={toBoard}><Icon name="layout-board" size={16} />{t("إضافة الصورة إلى لوحة إلهام")}</button>
      </div>{/if}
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
        <span class="muted small">{all ? t("كل الألوان ({0})", result.colors.length) : t("أبرز {0} من {1}", COMPACT, result.colors.length)}</span>
      </div>
    {/if}
    {#if app.compact}
      {@render count()}
      <p class="muted small">{t("المس أي مكان في الصورة لتعرف لونه.")}</p>
    {:else}<p class="muted small">{t("مقاس الصورة المقروءة")} <span class="code">{result.previewWidth} × {result.previewHeight}</span></p>{/if}
    {#if cursor && !app.compact}
      <div class="pixel row">
        <button class="pill" onclick={() => useInContrast(cursor!.hex,"fg")}>{t("فحص التباين")}</button>
        <span class="chip big" style:background={cursor.hex}></span>
        <span class="code">{cursor.real?.x ?? cursor.x}, {cursor.real?.y ?? cursor.y} · {cursor.hex} · {pixelName} · {Math.round(opacity * 100)}%</span>
        <button class="pill" onclick={() => app.copy(cursor!.hex)}>{t("نسخ اللون")}</button>
        <button class="pill" onclick={() => { app.edit([{ op: "setColor", hex: cursor!.hex }]); app.page = 0; }}>{t("فتح في منتقي الألوان")}</button>
        <button class="pill" onclick={(e) => addToPalette([cursor!.hex], anchorOf(e))} aria-haspopup="menu">{t("إضافة إلى لوحة…")}</button>
      </div>
    {/if}
  </section>
{/if}

{#if app.compact}
  {#if result}
    {#snippet touched()}
      <div class="touched">
        <span class="chip big" style:background={cursor!.hex}></span>
        <span class="words"><b>{pixelName}</b><span class="code muted">{cursor!.hex}</span></span>
        <button class="round" onclick={() => app.copy(cursor!.hex)} title={t("نسخ اللون")} aria-label={t("نسخ اللون")}><Icon name="copy" size={17} /></button>
        <button class="round" onclick={(e) => addToPalette([cursor!.hex], anchorOf(e))} aria-haspopup="menu" title={t("إضافة إلى لوحة…")} aria-label={t("إضافة إلى لوحة…")}><Icon name="plus" size={17} /></button>
        <button class="round" onclick={pixelMenu} aria-haspopup="menu" title={t("خيارات اللون")} aria-label={t("خيارات اللون")}><Icon name="dots" size={17} /></button>
      </div>
    {/snippet}
    <Dock
      before={{ icon: "send", label: t("استخدام في…"), run: (e) => sendColors(source, anchorOf(e)), menu: true }}
      main={{ icon: "bookmark", label: `${t("حفظ اللوحة")} (${shown.length})`, run: savePalette }}
      after={{ icon: "dots", label: t("خيارات"), run: more, menu: true }}
      lead={cursor ? touched : undefined}
    />
  {:else}
    <Dock
      before={app.phone ? { icon: "camera", label: t("الكاميرا"), run: () => (app.page = CAMERA_PAGE) } : { icon: "copy", label: t("لصق"), run: pasted, disabled: images.busy }}
      main={{ icon: "photo", label: t("اختيار صورة"), run: open, disabled: images.busy }}
    />
  {/if}
{/if}

<style>
  .compare-btn { position: relative; overflow: hidden; }
  .compare-input { position: absolute; width: 1px; height: 1px; opacity: 0; pointer-events: none; }
  :global(:root.keyboard) .compare-btn:has(input:focus-visible) { outline: 2px solid var(--accent-stroke); outline-offset: -2px; }
  .count-ctrl { display: inline-flex; align-items: center; gap: 8px; }
  .start {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 8px;
    min-height: 320px;
    padding: 28px 20px;
    text-align: center;
  }
  .start h2 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }
  .start p {
    margin: 0;
    max-width: 30ch;
  }
  :global(:root.compact) .result {
    padding: 0;
    border: 0;
    background: none;
    box-shadow: none;
  }
  :global(:root.compact) .head {
    flex-wrap: nowrap;
  }
  :global(:root.compact) .count-ctrl {
    display: flex;
    gap: 12px;
  }
  :global(:root.compact) .count-ctrl input {
    flex: 1;
    min-width: 0;
  }
  .touched {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .touched .big {
    width: 38px;
    height: 38px;
    border-radius: 12px;
  }
  .touched .words {
    flex: 1;
    min-width: 0;
    display: grid;
    line-height: 1.7;
  }
  .touched b {
    font-weight: 600;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .touched .code {
    font-size: var(--text-caption);
    justify-self: start;
  }
  .target {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 8px;
    padding: 36px 16px 24px;
    border: 1.5px dashed var(--line);
    border-radius: 18px;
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
  .together {
    padding-bottom: 12px;
    border-bottom: 1px solid var(--line);
  }
  .row-actions {
    display: flex;
    gap: 8px;
    margin-inline-start: auto;
  }
  .left-out {
    font-size: var(--text-label);
  }
  .left-out li {
    margin-top: 4px;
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
  }
  .drop.short {
    padding: 12px 16px;
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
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
    min-width: 0;
    font-size: var(--text-title);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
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
