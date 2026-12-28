<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { fileName, ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import type { Gradient, Stop } from "../lib/types";
  import { KINDS, alphaOf, barCss, gradientCss, gradientSvg, kindOf, pixels, setKind, stopColor } from "../lib/gradient";
  import { pageSteps } from "../lib/page-steps.svelte";
  import { projects } from "../lib/projects.svelte";
  import { onDestroy, untrack } from "svelte";
  import { anchorOf } from "../lib/actions";
  import type { MenuItem } from "../lib/app.svelte";
  import Dock from "../components/Dock.svelte";
  import Icon from "../components/Icon.svelte";
  import Choice from "../components/Choice.svelte";
  import ColorField from "../components/ColorField.svelte";
  import Select from "../components/Select.svelte";

  const INTERPOLATIONS = ["sRGB", "OKLCH", "OKLab"] as const;
  const INTERP_VALUES = ["", "oklch", "oklab"] as const;
  const SHAPES = ["circle", "ellipse"] as const;
  const SHAPE_LABELS = ["دائرة", "شكل بيضوي"];
  const ORIGINS = ["center", "top", "bottom", "left", "right"] as const;
  const ORIGIN_LABELS = ["الوسط", "الأعلى", "الأسفل", "اليسار", "اليمين"];
  const ANGLES = [0, 45, 90, 135, 180] as const;
  const PICTURES = [
    { label: "صورة PNG", hint: "1920 × 1080", w: 1920, h: 1080 },
    { label: "صورة PNG مربعة", hint: "1080 × 1080", w: 1080, h: 1080 },
    { label: "صورة PNG للهاتف", hint: "1080 × 1920", w: 1080, h: 1920 },
  ];

  const fresh = (): Gradient => ({ id: "", name: t("تدرجي"), type: "linear", angle: 90, stops: [{ hex: "#2856B4", pos: 0 }, { hex: "#87CEEB", pos: 100 }] });
  const initial = app.gradientDraft ?? app.ws!.gradients[0] ?? fresh();
  let draft = $state<Gradient>(structuredClone($state.snapshot(initial)));
  let baseline = $state(app.gradientBaseline ?? JSON.stringify(initial));
  const dirty = $derived(JSON.stringify(draft) !== baseline);
  // An unsaved draft reopens with one step back: to the gradient as it was saved.
  const steps = pageSteps<Gradient>(
    () => draft,
    (was) => {
      draft = was;
      active = Math.min(active, was.stops.length - 1);
    },
    untrack(() => JSON.parse(baseline)),
  );
  $effect(() => {
    app.gradientDraft = JSON.parse(JSON.stringify(draft));
    app.gradientBaseline = baseline;
    const timer = setTimeout(() => app.saveSession(), 250);
    return () => clearTimeout(timer);
  });
  onDestroy(() => app.saveSession());
  let historyRevision = app.historyRevision;
  $effect(() => {
    const revision = app.historyRevision;
    if (revision !== historyRevision)
      untrack(() => {
        historyRevision = revision;
        if (!dirty) open(app.ws!.gradients.find((g) => g.id === draft.id) ?? app.ws!.gradients[0] ?? fresh());
      });
  });
  async function replaceDraft(next: Gradient) {
    if (dirty) {
      const action = await app.choose("تعديلات غير محفوظة", ["حفظ التدرج", "تجاهل التعديل", "إلغاء"]);
      if (action === 0 && !(await save())) return;
      if (action !== 0 && action !== 1) return;
    }
    open(next);
  }
  let active = $state(0);
  let bar: HTMLElement;

  const kind = $derived(kindOf(draft));
  const css = $derived(gradientCss(draft));
  const stop = $derived<Stop | undefined>(draft.stops[active]);

  function open(g: Gradient) {
    draft = structuredClone($state.snapshot(g));
    active = 0;
    baseline = JSON.stringify(draft);
    steps.reset(baseline);
  }
  function addStop(e?: MouseEvent) {
    if (draft.stops.length >= 32) return;
    let pos = 50;
    if (e) { const r = bar.getBoundingClientRect(); pos = Math.round(((e.clientX - r.left) / r.width) * 100); }
    draft.stops.push({ hex: app.ws!.color, pos: Math.max(0, Math.min(100, pos)) });
    active = draft.stops.length - 1;
  }
  function drag(e: PointerEvent, i: number) {
    active = i;
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    el.onpointermove = (ev) => {
      const r = bar.getBoundingClientRect();
      draft.stops[i].pos = Math.max(0, Math.min(100, Math.round(((ev.clientX - r.left) / r.width) * 100)));
    };
    el.onpointerup = el.onpointercancel = () => (el.onpointermove = el.onpointerup = el.onpointercancel = null);
  }
  function dropStop() {
    draft.stops.splice(active, 1);
    active = Math.min(active, draft.stops.length - 1);
  }
  const reverse = () => draft.stops.forEach((s) => (s.pos = 100 - s.pos));
  const spread = () => [...draft.stops].sort((a, b) => a.pos - b.pos).forEach((s, i, all) => (s.pos = Math.round((i * 100) / (all.length - 1))));
  function setAlpha(s: Stop, value: number) {
    if (value >= 100) delete s.alpha;
    else s.alpha = Math.max(0, Math.round(value));
  }
  async function save() {
    // A narrow window has no field for the name on the page: a new gradient is named as it is saved.
    const name = draft.name.trim() && (draft.id || !app.compact) ? draft.name.trim() : await app.prompt("اسم التدرج", draft.name || t("تدرجي"));
    if (!name) return;
    const id = draft.id || crypto.randomUUID().replaceAll("-", "");
    const gradient = { ...$state.snapshot(draft), id, name };
    if (!(await app.edit([{ op: "saveGradient", gradient }], "حُفظ التدرج"))) return false;
    open(gradient);
    return true;
  }
  const saved = $derived(app.ws!.gradients.find((g) => g.id === draft.id));
  /** Another project for a saved gradient: known here at once, and no edit of the gradient itself. */
  async function project(anchor: DOMRect) {
    const g = saved!;
    await projects.choose("gradient", g.id, g.name, g.collection ?? "", anchor);
    const was = JSON.parse(baseline) as Gradient;
    for (const x of [draft, was]) {
      delete x.collection;
      if (saved?.collection) x.collection = saved.collection;
    }
    baseline = JSON.stringify(was);
  }
  async function remove(g: Gradient) {
    if (!(await app.edit([{ op: "deleteGradient", id: g.id }], "حُذف التدرج {0}", { args: [g.name] }))) return;
    if (draft.id === g.id) open(fresh());
  }
  const copyCss = () => app.copy(`background: ${css};`, true);
  function duplicate() {
    draft.id = "";
    draft.name += " (2)";
  }
  /** What else can be done with the gradient, in a narrow window. */
  async function more(e: MouseEvent) {
    const anchor = anchorOf(e);
    const all: [MenuItem, () => unknown, boolean?][] = [
      ["نسخ CSS", copyCss],
      ["تغيير اسم التدرج", async () => {
        const name = await app.prompt("تغيير اسم التدرج", draft.name, "اسم التدرج");
        if (name) draft.name = name;
      }],
      ["تكرار التدرج", duplicate],
      [{ label: "إضافة إلى مشروع…", hint: saved?.collection }, () => project(anchor), !!saved],
      ["تدرج جديد", () => replaceDraft(fresh())],
      ["حذف التدرج", () => remove(saved!), !!saved],
    ];
    const list = all.filter(([, , has = true]) => has);
    const i = await app.choose("خيارات التدرج", list.map(([l]) => l), anchor);
    if (i != null) await list[i][1]();
  }
  /** The gradient as a file: CSS, an SVG where one can hold it, or a picture at a common size. */
  async function exportAs(e: MouseEvent) {
    const file = fileName(draft.name);
    const svg = kind !== "conic";
    const choice = await app.choose("تصدير التدرج", [{ label: "ملف CSS", hint: ".css" }, ...(svg ? [{ label: "رسم SVG", hint: ".svg" }] : []), ...PICTURES.map(({ label, hint }) => ({ label, hint }))], (e.currentTarget as HTMLElement).getBoundingClientRect());
    if (choice == null) return;
    try {
      let saved: string | null;
      if (choice === 0) saved = await ipc.exportText(`${file}.css`, `.gradient {\n  background: ${css};\n}\n`);
      else if (svg && choice === 1) saved = await ipc.exportText(`${file}.svg`, gradientSvg($state.snapshot(draft))!);
      else {
        const { w, h } = PICTURES[choice - (svg ? 2 : 1)];
        const canvas = Object.assign(document.createElement("canvas"), { width: w, height: h });
        canvas.getContext("2d")!.putImageData(new ImageData(pixels($state.snapshot(draft), w, h), w, h), 0, 0);
        const png = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/png"));
        if (!png) throw new Error("canvas");
        saved = await ipc.exportPng(draft.name, png);
      }
      if (saved) app.toast("حُفظ الملف");
    } catch (error) { app.fail(error); }
  }
</script>

{#snippet stops()}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="bar" dir="ltr" bind:this={bar} ondblclick={(e) => { if (!(e.target as HTMLElement).closest(".knob")) addStop(e); }}>
    <span class="blend" style:--blend={barCss(draft)}></span>
    {#each draft.stops as s, i}
      <button class="knob" class:on={i === active} style:left="{s.pos}%" style:--stop={stopColor(s)}
        aria-label={t("مكان اللون") + " " + s.pos + "%"}
        aria-pressed={i === active}
        onfocus={() => (active = i)} onclick={() => (active = i)}
        onpointerdown={(e) => drag(e, i)}
        onkeydown={(e) => { if (e.key.startsWith("Arrow")) e.preventDefault(); const step = e.shiftKey ? 10 : 1; if (e.key === "ArrowLeft" || e.key === "ArrowDown") s.pos = Math.max(0, s.pos - step); if (e.key === "ArrowRight" || e.key === "ArrowUp") s.pos = Math.min(100, s.pos + step); }}
      ></button>
    {/each}
  </div>
{/snippet}
{#snippet changes()}
  <button class="pill" onclick={() => addStop()} disabled={draft.stops.length >= 32}><Icon name="plus" size={16} />{t("لون جديد")}</button>
  <button class="pill" disabled={draft.stops.length <= 2} onclick={dropStop}><Icon name="minus" size={16} />{t("إزالة اللون")}</button>
  <button class="pill pill-quiet" onclick={reverse}><Icon name="arrows-exchange" size={16} />{t("عكس الترتيب")}</button>
  <button class="pill pill-quiet" onclick={spread}>{t("توزيع بالتساوي")}</button>
{/snippet}
{#snippet mixing()}
  <Select options={INTERPOLATIONS} raw value={Math.max(0, INTERP_VALUES.indexOf((draft.interpolation ?? "") as "" | "oklch" | "oklab"))} onchange={(i) => (draft.interpolation = INTERP_VALUES[i])} label="طريقة المزج" width={112} />
{/snippet}
{#snippet shape()}
  <Select options={SHAPE_LABELS} value={Math.max(0, SHAPES.indexOf((draft.shape ?? "circle") as "circle" | "ellipse"))} onchange={(i) => (draft.shape = SHAPES[i])} label="الشكل" width={128} />
{/snippet}
{#snippet origin()}
  <Select options={ORIGIN_LABELS} value={Math.max(0, ORIGINS.indexOf((draft.origin ?? "center") as "center" | "top" | "bottom" | "left" | "right"))} onchange={(i) => (draft.origin = ORIGINS[i])} label="الموضع" width={112} />
{/snippet}
{#snippet kept()}
  <section class="glass card">
    <header class="head">
      <h2>{t("تدرجاتي المحفوظة")}</h2>
      <button class="round" onclick={() => replaceDraft(fresh())} title={t("تدرج جديد")} aria-label={t("تدرج جديد")}><Icon name="plus" size={16} /></button>
    </header>
    {#if app.ws!.gradients.length === 0}
      <p class="muted">{t("احفظ تدرجك للعودة إليه في أي وقت.")}</p>
    {/if}
    <ul>
      {#each app.ws!.gradients as g (g.id)}
        <li class:on={g.id === draft.id}>
          <button class="item" onclick={() => replaceDraft(g)} aria-current={g.id === draft.id || undefined}>
            <span class="thumb"><span style:background={gradientCss(g)}></span></span>
            <span dir="auto">{g.name}</span>
          </button>
          <button class="round small-round" onclick={() => remove(g)} title={t("حذف التدرج")} aria-label={t("حذف التدرج") + " " + g.name}><Icon name="trash" size={15} /></button>
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

{#if app.compact}
  <!-- The gradient and its colors stay in sight while everything under them changes it. -->
  <div class="stick">
    <div class="preview"><span style:background={css}></span></div>
    {@render stops()}
  </div>
  <p class="what"><b dir="auto">{draft.name || t("تدرجي")}</b>{#if dirty}<span class="muted" role="status">{t("تعديلات غير محفوظة")}</span>{/if}</p>
  {#if stop}
    <section class="glass card">
      <div class="line">
        <ColorField hex={stop.hex} label="اللون المختار" grow oninput={(h) => (stop.hex = h)} onchange={(h) => (stop.hex = h)} />
        <button class="round" onclick={() => (stop.hex = app.ws!.color)} title={t("استخدام اللون الحالي")} aria-label={t("استخدام اللون الحالي")}><span class="chip" style:background={app.ws!.color}></span></button>
      </div>
      <label class="slide"><span class="muted">{t("مكان اللون")}</span><input dir="ltr" type="range" min="0" max="100" value={stop.pos} oninput={(e) => (stop.pos = e.currentTarget.valueAsNumber)} /><span class="code">{stop.pos}%</span></label>
      <label class="slide"><span class="muted">{t("الظهور")}</span><input dir="ltr" type="range" min="0" max="100" value={alphaOf(stop)} oninput={(e) => setAlpha(stop, e.currentTarget.valueAsNumber)} aria-label={t("ظهور اللون")} /><span class="code">{alphaOf(stop)}%</span></label>
      <div class="pairs">{@render changes()}</div>
    </section>
  {/if}
  <section class="glass card">
    <Choice wide options={["خطي", "دائري", "مخروطي"]} value={KINDS.indexOf(kind)} onchange={(i) => setKind(draft, KINDS[i])} label="النوع" />
    {#if kind !== "radial"}<label class="slide"><span class="muted">{t("الزاوية")}</span><input dir="ltr" type="range" min="0" max="360" bind:value={draft.angle} /><span class="code">{draft.angle}°</span></label>{/if}
    <details>
      <summary>{t("خيارات متقدمة")}<Icon name="chevron-down" size={18} /></summary>
      <div class="deep">
        <div class="ask"><span class="muted">{t("طريقة المزج")}</span>{@render mixing()}</div>
        {#if kind === "radial"}<div class="ask"><span class="muted">{t("الشكل")}</span>{@render shape()}</div>{/if}
        {#if kind !== "linear"}<div class="ask"><span class="muted">{t("الموضع")}</span>{@render origin()}</div>{/if}
        <code class="css code">{css}</code>
      </div>
    </details>
  </section>
  {@render kept()}
  <Dock
    before={{ icon: "download", label: t("تصدير"), run: exportAs, menu: true }}
    main={{ icon: "device-floppy", label: t("حفظ التدرج"), run: save, disabled: !dirty && !!saved }}
    after={{ icon: "dots", label: t("خيارات"), run: more, menu: true }}
  />
{:else}
  <div class="grid">
    <section class="glass card editor" aria-label={t("تدرج الألوان")}>
      <div class="preview"><span style:background={css}></span></div>

      <div class="line">
        <input class="field name" dir="auto" bind:value={draft.name} maxlength="100" aria-label={t("اسم التدرج")} placeholder={t("اسم التدرج")} />
        <Choice options={["خطي", "دائري", "مخروطي"]} value={KINDS.indexOf(kind)} onchange={(i) => setKind(draft, KINDS[i])} label="النوع" />
      </div>

      <div class="group">
        <div class="group-head">
          <span class="eyebrow">{t("ألوان التدرج")}</span>
          <span class="muted small">{t("اضغط مرتين على الشريط لإضافة لون")}</span>
        </div>
        {@render stops()}
        {#if stop}
          <div class="line stop">
            <ColorField hex={stop.hex} label="اللون المختار" oninput={(h) => (stop.hex = h)} onchange={(h) => (stop.hex = h)} />
            <label class="inline"><span class="muted">{t("مكان اللون")}</span>
              <input class="field code pos" dir="ltr" type="number" min="0" max="100" value={stop.pos} required oninput={(e) => { if (e.currentTarget.validity.valid) stop.pos = e.currentTarget.valueAsNumber; }} onblur={(e) => { e.currentTarget.value = String(stop.pos); }} aria-label={t("مكان اللون")} />
            </label>
            <label class="inline"><span class="muted">{t("الظهور")}</span>
              <input class="alpha" dir="ltr" type="range" min="0" max="100" value={alphaOf(stop)} oninput={(e) => setAlpha(stop, e.currentTarget.valueAsNumber)} aria-label={t("ظهور اللون")} />
              <span class="code percent">{alphaOf(stop)}%</span>
            </label>
            <button class="pill" onclick={() => (stop.hex = app.ws!.color)}><span class="chip" style:background={app.ws!.color} aria-hidden="true"></span>{t("استخدام اللون الحالي")}</button>
          </div>
        {/if}
        <div class="line">
          {@render changes()}
        </div>
      </div>

      <div class="group">
        <span class="eyebrow">{t("الشكل والمزج")}</span>
        <div class="line">
          {@render mixing()}
          {#if kind !== "radial"}
            <input class="angle" dir="ltr" type="range" min="0" max="360" bind:value={draft.angle} aria-label={t("الزاوية")} />
            <span class="code angle-value">{draft.angle}°</span>
            <Choice options={ANGLES.map((a) => a + "°")} raw value={ANGLES.indexOf(draft.angle as (typeof ANGLES)[number])} onchange={(i) => (draft.angle = ANGLES[i])} label="الزاوية" />
          {/if}
          {#if kind === "radial"}
            {@render shape()}
          {/if}
          {#if kind !== "linear"}
            {@render origin()}
          {/if}
        </div>
      </div>

      <code class="css code">{css}</code>
      <div class="line actions">
        <button class="pill pill-accent" onclick={save}><Icon name="device-floppy" size={16} />{t("حفظ التدرج")}</button>
        <button class="pill" onclick={copyCss}><Icon name="copy" size={16} />{t("نسخ CSS")}</button>
        <button class="pill" onclick={exportAs} aria-haspopup="menu"><Icon name="download" size={16} />{t("تصدير")}</button>
        <button class="pill pill-quiet" onclick={duplicate}>{t("تكرار التدرج")}</button>
        {#if saved}<button class="pill pill-quiet" onclick={(e) => project(anchorOf(e))} aria-haspopup="menu"><Icon name="folder" size={16} />{saved.collection || t("إضافة إلى مشروع…")}</button>{/if}
        {#if dirty}<span class="unsaved" role="status">{t("تعديلات غير محفوظة")}</span>{/if}
      </div>
    </section>

    {@render kept()}
  </div>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(260px, 1fr);
    gap: 18px;
    align-items: start;
  }
  @media (max-width: 1060px) {
    .grid {
      grid-template-columns: 1fr;
    }
  }
  .card {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .stick {
    display: grid;
    gap: 12px;
    margin-bottom: -8px;
    padding-bottom: 14px;
    background: var(--canvas);
  }
  .stick .preview {
    height: 128px;
  }
  @media (min-height: 620px) {
    .stick {
      position: sticky;
      top: 0;
      z-index: 5;
    }
  }
  .what {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    margin: 0 4px -4px;
  }
  .what b {
    min-width: 0;
    line-height: 1.7;
    font-weight: 600;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .what .muted {
    flex: none;
    font-size: var(--text-label);
  }
  :global(:root.compact) .card {
    padding: 16px;
    gap: 14px;
  }
  .slide {
    display: grid;
    grid-template-columns: 86px minmax(0, 1fr) 46px;
    align-items: center;
    gap: 10px;
    font-size: var(--text-label);
  }
  .slide .code {
    text-align: end;
  }
  .pairs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .pairs :global(.pill) {
    padding-inline: 8px;
  }
  summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: -6px 0;
    font-weight: 500;
    list-style: none;
    cursor: pointer;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary > :global(:last-child) {
    transition: rotate var(--dur-hover) var(--ease-out);
  }
  details[open] summary > :global(:last-child) {
    rotate: 180deg;
  }
  .deep {
    display: grid;
    gap: 12px;
    padding-top: 12px;
  }
  .ask {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: var(--text-label);
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .group-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    flex-wrap: wrap;
  }
  .name {
    flex: 1;
    min-width: 200px;
  }
  .inline {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .chip {
    width: 16px;
    height: 16px;
    flex: none;
    border-radius: 999px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .angle-value {
    min-width: 4ch;
  }
  .unsaved {
    font-size: var(--text-label);
    color: var(--muted);
    margin-inline-start: auto;
  }
  .actions {
    padding-top: 4px;
  }
  /* What is see-through shows a checkerboard, as in every picture editor. */
  .preview,
  .thumb {
    background: repeating-conic-gradient(#d8d8d4 0 25%, #fff 0 50%) 0 0 / 14px 14px;
  }
  .preview {
    height: 148px;
    border-radius: 18px;
    border: 1px solid var(--line);
    overflow: hidden;
  }
  .preview span,
  .thumb span {
    display: block;
    height: 100%;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .angle {
    flex: 1;
    min-width: 120px;
  }
  .bar {
    position: relative;
    height: 36px;
    margin-block: 4px;
    /* Half a knob of room each side: a stop at 0% or 100% stays inside the panel. */
    margin-inline: 9px;
  }
  .blend {
    position: absolute;
    inset: 0;
    background: var(--blend), repeating-conic-gradient(#d8d8d4 0 25%, #fff 0 50%) 0 0 / 14px 14px;
    border-radius: 12px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .knob {
    all: unset;
    position: absolute;
    top: 50%;
    width: 18px;
    height: 46px;
    translate: -50% -50%;
    border-radius: 9px;
    border: 3px solid #fff;
    background: linear-gradient(var(--stop), var(--stop)), repeating-conic-gradient(#d8d8d4 0 25%, #fff 0 50%) 0 0 / 10px 10px;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.5), 0 3px 8px rgb(0 0 0 / 0.35);
    cursor: ew-resize;
    --hand: grab;
    touch-action: none;
  }
  /* Wider than it looks, for a finger. */
  :global(:root.touch) .knob::before {
    content: "";
    position: absolute;
    inset: -3px -14px;
  }
  /* The selected stop wears the loupe: a yellow frame between two black lines. */
  .knob.on {
    border-color: var(--color-brand);
    box-shadow: 0 0 0 1px #111, 0 0 0 3px var(--canvas), 0 3px 8px rgb(0 0 0 / 0.35);
  }
  .alpha {
    width: 110px;
  }
  .percent {
    min-width: 5ch;
    font-size: var(--text-label);
  }
  .pos {
    width: 86px;
  }
  .css {
    display: block;
    padding: 12px;
    border-radius: 12px;
    background: var(--tint);
    font-size: var(--text-label);
    overflow-wrap: anywhere;
    user-select: text;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .head h2 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 6px;
    border-radius: 12px;
  }
  li.on {
    background: var(--tint-strong);
  }
  .item {
    all: unset;
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    border-radius: 12px;
    cursor: pointer;
  }
  .item:hover {
    background: var(--tint);
  }
  .thumb {
    width: 44px;
    height: 28px;
    flex: none;
    border-radius: 8px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .small-round {
    width: 34px;
    height: 34px;
  }
  .small {
    font-size: var(--text-label);
  }
</style>
