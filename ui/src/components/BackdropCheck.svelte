<script lang="ts">
  // Text on a picture or a gradient. The ground under each line of text is read in small cells and the
  // worst one decides (lib/backdrop.ts). When it fails, the ways out are the ones a designer has: a thin
  // overlay, another text color, or another place.
  import { untrack } from "svelte";
  import { app } from "../lib/app.svelte";
  import { cells, map, overlayCss, overlayFor, read, type Backdrop, type Box, type Overlay } from "../lib/backdrop";
  import { backdrop } from "../lib/backdrop.svelte";
  import { isLargeText, requiredRatio } from "../lib/contrast";
  import { gradientCss, pixels } from "../lib/gradient";
  import { t } from "../lib/i18n";
  import { images } from "../lib/images.svelte";
  import { PICTURES, readable } from "../lib/pictures";
  import Choice from "./Choice.svelte";
  import ColorField from "./ColorField.svelte";
  import Icon from "./Icon.svelte";
  import Select from "./Select.svelte";
  import TextUse from "./TextUse.svelte";
  import Verdict from "./Verdict.svelte";
  import WayRow from "./WayRow.svelte";

  const tools = app.tools;
  const PAD = 26;
  const HEIGHT = $derived(app.compact ? 240 : 340);
  let width = $state(0);
  let frame = $state<HTMLElement>();
  let words = $state<HTMLElement>();
  let marks = $state<HTMLCanvasElement>();
  let ground = $state.raw<Backdrop | null>(null);
  let boxes = $state.raw<Box[]>([]);
  let size = $state.raw<[number, number]>([0, 0]);

  const level = $derived(tools.contrastTarget === 7 ? "AAA" : "AA");
  const large = $derived(isLargeText(tools.textSize, tools.weight));
  const needs = $derived(requiredRatio("text", level, large));
  const opacity = $derived(tools.opacity / 100);
  const fg = $derived(app.contrastFg);
  const gradients = $derived([...(app.gradientDraft ? [app.gradientDraft] : []), ...app.ws!.gradients.filter((g) => g.id !== app.gradientDraft?.id)]);
  const gradient = $derived(backdrop.gradient ?? gradients[0] ?? null);
  const background = $derived(backdrop.kind === "gradient" ? (gradient ? gradientCss(gradient) : "none") : backdrop.picture ? `center / cover no-repeat url(${backdrop.picture.url})` : "none");
  const rtl = $derived(app.language === "ar");
  const left = $derived(PAD + (rtl ? 1 - backdrop.place[0] : backdrop.place[0]) * Math.max(0, width - PAD * 2 - size[0]));
  const top = $derived(PAD + backdrop.place[1] * Math.max(0, HEIGHT - PAD * 2 - size[1]));

  // The picture as it is on the screen: cover, at the frame's own size.
  $effect(() => {
    const w = Math.round(width);
    const { kind, picture } = backdrop;
    const g = kind === "gradient" ? gradient : null;
    if (!w || (kind === "picture" && !picture) || (kind === "gradient" && !g)) {
      ground = null;
      return;
    }
    if (g) {
      ground = { w, h: HEIGHT, data: pixels($state.snapshot(g) as typeof g, w, HEIGHT) };
      return;
    }
    let current = true;
    const image = new Image();
    image.src = picture!.url;
    image.decode().then(() => {
      if (!current) return;
      const canvas = Object.assign(document.createElement("canvas"), { width: w, height: HEIGHT });
      const x = canvas.getContext("2d", { willReadFrequently: true })!;
      const scale = Math.max(w / image.naturalWidth, HEIGHT / image.naturalHeight);
      const [iw, ih] = [image.naturalWidth * scale, image.naturalHeight * scale];
      x.drawImage(image, (w - iw) / 2, (HEIGHT - ih) / 2, iw, ih);
      ground = { w, h: HEIGHT, data: x.getImageData(0, 0, w, HEIGHT).data };
    }, () => { if (current) app.fail("تعذّر فتح هذه الصورة."); });
    return () => { current = false; };
  });
  // Where the lines of text are, measured from the text itself.
  $effect(() => {
    void [tools.textSize, tools.weight, app.language, app.ws?.comfortableText, width, left, top];
    if (!words || !frame) return;
    const measure = () => {
      if (!words || !frame) return;
      const home = frame.getBoundingClientRect();
      const range = document.createRange();
      const found: Box[] = [];
      for (const line of words.children) {
        range.selectNodeContents(line);
        for (const r of range.getClientRects()) if (r.width > 1) found.push({ x: r.left - home.left, y: r.top - home.top, w: r.width, h: r.height });
      }
      boxes = found;
      size = [words.offsetWidth, words.offsetHeight];
    };
    const next = requestAnimationFrame(measure);
    return () => cancelAnimationFrame(next);
  });

  const under = $derived(ground && boxes.length ? cells(ground, boxes) : []);
  const reading = $derived(read(under, fg, opacity, needs, backdrop.overlay));
  const pass = $derived(!!reading && reading.worst.ratio >= needs);

  /** The same lines of text somewhere else in the frame. */
  function moved(x: number, y: number): Box[] {
    const to = { left: PAD + (rtl ? 1 - x : x) * Math.max(0, width - PAD * 2 - size[0]), top: PAD + y * Math.max(0, HEIGHT - PAD * 2 - size[1]) };
    return boxes.map((b) => ({ ...b, x: b.x - left + to.left, y: b.y - top + to.top }));
  }
  interface Way { key: string; label: string; detail: string; bg: string; fg: string; ratio: number; apply: () => void }
  const PLACES: [number, number, string][] = [
    [0, 0, "أعلى اليمين"], [0.5, 0, "أعلى الوسط"], [1, 0, "أعلى اليسار"],
    [0, 0.5, "وسط اليمين"], [0.5, 0.5, "الوسط"], [1, 0.5, "وسط اليسار"],
    [0, 1, "أسفل اليمين"], [0.5, 1, "أسفل الوسط"], [1, 1, "أسفل اليسار"],
  ];
  const ways = $derived.by<Way[]>(() => {
    if (!ground || !reading || pass) return [];
    const out: Way[] = [];
    const overlay = (hex: string, label: string) => {
      const o = overlayFor(under, fg, opacity, needs, hex);
      if (!o || o.alpha > 0.92) return;
      const r = read(under, fg, opacity, needs, o)!;
      out.push({ key: "o" + hex, label: t(label), detail: `${hex} · ${Math.round(o.alpha * 100)}%`, bg: r.worst.hex, fg, ratio: r.worst.ratio, apply: () => (backdrop.overlay = o) });
    };
    overlay("#000000", "خلفية سوداء شفافة تحت النص");
    overlay("#FFFFFF", "خلفية بيضاء شفافة تحت النص");
    for (const [hex, label] of [["#FFFFFF", "نص أبيض"], ["#111111", "نص داكن"]] as const) {
      const r = read(under, hex, opacity, needs, backdrop.overlay)!;
      if (r.worst.ratio >= needs) out.push({ key: "t" + hex, label: t(label), detail: `${fg} → ${hex}`, bg: r.worst.hex, fg: hex, ratio: r.worst.ratio, apply: () => (app.contrastFg = hex) });
    }
    const best = PLACES.map(([x, y, label]) => ({ x, y, label, r: read(cells(ground!, moved(x, y)), fg, opacity, needs, backdrop.overlay) }))
      .filter((p) => p.r && p.r.worst.ratio >= needs)
      .sort((a, b) => b.r!.worst.ratio - a.r!.worst.ratio)[0];
    if (best) out.push({ key: "place", label: t("نقل النص: {0}", t(best.label)), detail: `${best.r!.worst.hex}`, bg: best.r!.worst.hex, fg, ratio: best.r!.worst.ratio, apply: () => (backdrop.place = [best.x, best.y]) });
    return out;
  });

  // Where this text would fail, over the whole picture.
  const STEP = 8;
  $effect(() => {
    if (!marks) return;
    marks.width = Math.ceil(width / STEP) || 1;
    marks.height = Math.ceil(HEIGHT / STEP);
    const x = marks.getContext("2d")!;
    if (!backdrop.marked || !ground) return;
    const m = map(ground, fg, opacity, needs, backdrop.overlay, STEP);
    const picture = x.createImageData(m.cols, m.rows);
    // Red and white dots, not a red tint: the marks must show on a red picture and to every eye.
    m.ok.forEach((ok, i) => { if (!ok) picture.data.set((i + Math.floor(i / m.cols)) % 2 ? [214, 38, 56, 190] : [255, 255, 255, 110], i * 4); });
    marks.width = m.cols;
    marks.height = m.rows;
    x.putImageData(picture, 0, 0);
  });

  async function take(file?: File | null) {
    if (!file) return;
    try {
      backdrop.show(file.name, await readable(file));
    } catch (e) { app.fail(e); }
  }
  $effect(() => {
    const file = backdrop.pending;
    if (!file) return;
    backdrop.pending = null;
    untrack(() => take(file));
  });
  async function fromAnalysis() {
    const r = images.result;
    if (!r) return;
    const image = new Image();
    image.src = r.preview;
    await image.decode();
    const canvas = Object.assign(document.createElement("canvas"), { width: image.naturalWidth, height: image.naturalHeight });
    canvas.getContext("2d")!.drawImage(image, 0, 0);
    canvas.toBlob((b) => b && backdrop.show(r.name, b), "image/png");
  }

  // The text moves by hand and with the arrow keys.
  let drag: { x: number; y: number; at: [number, number] } | null = null;
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  function move(e: PointerEvent) {
    if (!drag) return;
    const room: [number, number] = [Math.max(1, width - PAD * 2 - size[0]), Math.max(1, HEIGHT - PAD * 2 - size[1])];
    const dx = (e.clientX - drag.x) * (rtl ? -1 : 1);
    backdrop.place = [clamp(drag.at[0] + dx / room[0]), clamp(drag.at[1] + (e.clientY - drag.y) / room[1])];
  }
  function keys(e: KeyboardEvent) {
    const step = e.shiftKey ? 0.2 : 0.04;
    const by = { ArrowLeft: [rtl ? step : -step, 0], ArrowRight: [rtl ? -step : step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (!by) return;
    e.preventDefault();
    backdrop.place = [clamp(backdrop.place[0] + by[0]), clamp(backdrop.place[1] + by[1])];
  }
  const css = $derived(overlayCss(backdrop.overlay ?? { hex: "#000000", alpha: 0 }, backdrop.kind === "gradient" ? background : "url(picture.jpg) center / cover"));
  const setOverlay = (change: Partial<Overlay>) => (backdrop.overlay = { hex: "#000000", alpha: 0.4, ...backdrop.overlay, ...change });
</script>

{#snippet sample()}
  <section class="preview" bind:this={frame} bind:clientWidth={width} style:height="{HEIGHT}px" style:background aria-label={t("معاينة")}>
    {#if backdrop.overlay}<span class="over" style:background={backdrop.overlay.hex} style:opacity={backdrop.overlay.alpha}></span>{/if}
    <canvas class="marks" bind:this={marks} class:on={backdrop.marked} aria-hidden="true"></canvas>
    {#if ground}
      <!-- Its place goes by its size, so it shows once it has been measured. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="words" role="group" tabindex="0" aria-label={t("النص. حرّكه بالأسهم أو بالسحب.")} bind:this={words} style:left="{left}px" style:top="{top}px" style:max-width="{Math.max(0, width - PAD * 2)}px" style:color={fg} style:opacity style:visibility={size[0] ? null : "hidden"}
        onkeydown={keys}
        onpointerdown={(e) => { (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); drag = { x: e.clientX, y: e.clientY, at: backdrop.place }; }}
        onpointermove={move} onpointerup={() => (drag = null)} onpointercancel={() => (drag = null)}>
        <!-- One size throughout: the requirement depends on it, so a smaller line would need its own. -->
        <h2 style:font-size="{tools.textSize}px" style:font-weight={tools.weight}>{t("تصميم واضح للجميع")}<br />{t("هكذا يظهر النص على هذه الخلفية")}</h2>
      </div>
      {#if reading}<span class="worst" class:fail={!pass} style:left="{reading.worst.x}px" style:top="{reading.worst.y}px" aria-hidden="true"></span>{/if}
    {:else}
      <label class="empty"><Icon name="photo" size={30} /><b>{t(backdrop.kind === "gradient" ? "لا تدرج محفوظ بعد" : "اختر صورة لاختبار النص عليها")}</b>
        {#if backdrop.kind === "picture"}<span class="desk">{t("أو أفلتها هنا")}</span><input type="file" accept={PICTURES} onchange={(e) => take(e.currentTarget.files?.[0])} />{/if}
      </label>
    {/if}
  </section>
{/snippet}
{#snippet grounds()}
  <section class="glass card">
    {#if backdrop.kind === "picture"}
      <div class="line">
        <label class="pill file"><Icon name="upload" size={16} />{t(backdrop.picture ? "تغيير الصورة" : "اختيار صورة")}<input type="file" accept={PICTURES} onchange={(e) => { take(e.currentTarget.files?.[0]); e.currentTarget.value = ""; }} /></label>
        {#if images.result}<button class="pill" onclick={fromAnalysis}><Icon name="photo" size={16} />{t("الصورة المفتوحة في «ألوان من صورة»")}</button>{/if}
      </div>
    {:else if gradients.length}
      <div class="line">
        <span class="muted">{t("التدرج")}</span>
        <Select options={gradients.map((g) => g.name || t("تدرج جديد"))} raw value={Math.max(0, gradients.findIndex((g) => g.id === gradient?.id))} onchange={(i) => (backdrop.gradient = gradients[i])} label={t("التدرج")} width={200} />
      </div>
    {:else}
      <button class="pill" onclick={() => (app.page = 4)}>{t("فتح تدرج الألوان")}</button>
    {/if}
    <div class="line">
      <span class="muted">{t("لون النص")}</span>
      <ColorField id="contrast-fg" hex={fg} label="لون النص" behind={reading?.worst.hex ?? "#FFFFFF"} grow oninput={(h) => (app.contrastFg = h)} onchange={(h) => (app.contrastFg = h)} />
    </div>
    <label class="slider-row">
      <span class="muted">{t("الظهور")}</span>
      <input type="range" min="0" max="100" bind:value={tools.opacity} />
      <span class="code val">{tools.opacity}%</span>
    </label>
    <label class="check"><input class="tick" type="checkbox" bind:checked={backdrop.marked} />{t("إظهار الأماكن غير الواضحة")}</label>
  </section>
{/snippet}
{#snippet answer(r: NonNullable<typeof reading>)}
  <Verdict {pass} ratio={r.worst.ratio} {needs} detail={pass ? t("النص واضح فوق كل أجزاء الخلفية ({0})", level) : t("النص واضح فوق {0}% من الخلفية فقط", Math.floor(r.passing * 100))} />
  <p class="where"><span class="chip" style:background={r.worst.hex}></span><span class="muted">{t("لون الخلفية في هذا المكان")}</span> <button class="code" onclick={() => app.copy(r.worst.hex)}>{r.worst.hex}</button></p>
  {#if ways.length}
    <div class="ways">{#each ways as way (way.key)}<WayRow bg={way.bg} fg={way.fg} label={way.label} detail={way.detail} ratio={way.ratio} onclick={way.apply} />{/each}</div>
  {:else if !pass}<p class="muted">{t("لا تكفي خلفية شفافة ولا نقل النص. اختر لون نص أفتح أو أغمق.")}</p>{/if}
{/snippet}
{#snippet over()}
  <section class="glass card">
    <div class="line"><b>{t("خلفية شفافة تحت النص")}</b>
      {#if backdrop.overlay}<span class="end"><button class="pill" onclick={() => (backdrop.overlay = null)}><Icon name="x" size={15} />{t("إزالة الخلفية الشفافة")}</button></span>{/if}
    </div>
    {#if backdrop.overlay}
      <div class="line">
        <span class="muted">{t("اللون")}</span>
        <ColorField hex={backdrop.overlay.hex} label="لون الخلفية الشفافة" grow oninput={(hex) => setOverlay({ hex })} onchange={(hex) => setOverlay({ hex })} />
      </div>
      <label class="slider-row">
        <span class="muted">{t("الكثافة")}</span>
        <input type="range" min="0" max="100" value={Math.round(backdrop.overlay.alpha * 100)} oninput={(e) => setOverlay({ alpha: +e.currentTarget.value / 100 })} />
        <span class="code val">{Math.round(backdrop.overlay.alpha * 100)}%</span>
      </label>
      <pre class="code" dir="ltr">{css}</pre>
      <button class="pill copy" onclick={() => app.copy(css, true)}><Icon name="copy" size={16} />{t("نسخ CSS")}</button>
    {:else}
      <p class="muted">{t("لون شفاف بين الصورة والنص يجعل النص أوضح. نقترح أخف درجة تكفي.")}</p>
      <button class="pill copy" onclick={() => setOverlay({})}><Icon name="plus" size={16} />{t("إضافة خلفية شفافة")}</button>
    {/if}
  </section>
{/snippet}
{#snippet standard()}
  <Choice options={["AA (المعتاد)", "AAA (الأعلى)"]} value={level === "AAA" ? 1 : 0} onchange={(i) => (tools.contrastTarget = i === 1 ? 7 : 4.5)} label="المستوى" />
{/snippet}

{#if app.compact}
  {@render sample()}
  {#if reading}<section class="flat" aria-labelledby="least"><b id="least">{t("أقل مكان وضوحاً تحت النص")}</b>{@render answer(reading)}</section>{/if}
  {@render grounds()}
  <section class="glass card">
    {@render standard()}
    <TextUse />
  </section>
  {@render over()}
{:else}
  <div class="grid">
    <div class="col">
      {@render sample()}
      {@render grounds()}
    </div>
    <div class="col">
      <section class="glass card">
        <div class="line">
          <b>{t("أقل مكان وضوحاً تحت النص")}</b>
          <span class="end">{@render standard()}</span>
        </div>
        <TextUse />
        {#if reading}{@render answer(reading)}{/if}
      </section>
      {@render over()}
    </div>
  </div>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(340px, 100%), 1fr));
    gap: 18px;
    align-items: start;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 18px;
    min-width: 0;
  }
  .flat {
    display: grid;
    gap: 10px;
  }
  .flat b {
    padding-inline: 4px;
  }
  .preview {
    position: relative;
    overflow: hidden;
    border-radius: 24px;
    box-shadow: 0 0 0 1px var(--line);
    direction: ltr;
  }
  .over,
  .marks {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .marks {
    image-rendering: pixelated;
    visibility: hidden;
  }
  .marks.on {
    visibility: visible;
  }
  .words {
    position: absolute;
    width: max-content;
    direction: inherit;
    cursor: grab;
    touch-action: none;
    border-radius: 8px;
  }
  :global(:lang(ar)) .words {
    direction: rtl;
  }
  .words:active {
    cursor: grabbing;
  }
  .words h2 {
    margin: 0;
    line-height: 1.35;
  }
  .worst {
    position: absolute;
    width: 26px;
    height: 26px;
    margin: -13px 0 0 -13px;
    border-radius: 50%;
    border: 3px solid #fff;
    box-shadow: 0 0 0 2px #111, inset 0 0 0 2px #111;
    pointer-events: none;
  }
  .empty {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 8px;
    background: var(--tint);
    color: var(--ink);
    direction: inherit;
    text-align: center;
    cursor: pointer;
  }
  .empty span {
    font-size: var(--text-label);
    color: var(--muted);
  }
  .empty input,
  .file input {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
  }
  .file {
    position: relative;
    cursor: pointer;
  }
  :global(:root.keyboard) .file:has(input:focus-visible),
  :global(:root.keyboard) .empty:has(input:focus-visible) {
    outline: 2px solid var(--accent-stroke);
    outline-offset: -2px;
  }
  .card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    font-size: var(--text-label);
  }
  .card p {
    margin: 0;
  }
  .card b {
    font-size: var(--text-title);
    font-weight: 600;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .end {
    margin-inline-start: auto;
  }
  .slider-row {
    display: grid;
    grid-template-columns: 84px 1fr 44px;
    align-items: center;
    gap: 10px;
  }
  .val {
    text-align: end;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 9px;
    cursor: pointer;
  }
  .where {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .chip {
    width: 18px;
    height: 18px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .ways {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 8px;
  }
  pre {
    margin: 0;
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--tint);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    text-align: left;
  }
  .copy {
    align-self: flex-start;
  }
</style>
