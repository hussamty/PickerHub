<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { isHex, normalHex } from "../lib/actions";
  import type { Gradient, Stop } from "../lib/types";
  import { onDestroy, untrack } from "svelte";
  import Icon from "../components/Icon.svelte";
  import Choice from "../components/Choice.svelte";
  import Select from "../components/Select.svelte";

  const INTERPOLATIONS = ["sRGB", "OKLCH", "OKLab"] as const;
  const INTERP_VALUES = ["", "oklch", "oklab"] as const;
  const SHAPES = ["circle", "ellipse"] as const;
  const SHAPE_LABELS = ["دائرة", "شكل بيضوي"];
  const ORIGINS = ["center", "top", "bottom", "left", "right"] as const;
  const ORIGIN_LABELS = ["الوسط", "الأعلى", "الأسفل", "اليسار", "اليمين"];
  const ANGLES = [0, 45, 90, 135, 180] as const;

  const fresh = (): Gradient => ({ id: "", name: t("تدرجي"), type: "linear", angle: 90, stops: [{ hex: "#2856B4", pos: 0 }, { hex: "#87CEEB", pos: 100 }] });
  const initial = app.gradientDraft ?? app.ws!.gradients[0] ?? fresh();
  let draft = $state<Gradient>(structuredClone($state.snapshot(initial)));
  const initialBaseline = app.gradientBaseline ?? JSON.stringify(initial);
  let baseline = $state(initialBaseline);
  const dirty = $derived(JSON.stringify(draft) !== baseline);
  let last = JSON.stringify(initial);
  const previous = $state<string[]>(last !== initialBaseline ? [initialBaseline] : []);
  const following = $state<string[]>([]);
  function travelDraft(forward: boolean) {
    const source = forward ? following : previous;
    const next = source.pop();
    if (!next) return;
    (forward ? previous : following).push(last);
    last = next;
    draft = JSON.parse(next);
    active = Math.min(active, draft.stops.length - 1);
  }
  $effect(() => {
    app.draftUndo = previous.length ? () => travelDraft(false) : null;
    app.draftRedo = following.length ? () => travelDraft(true) : null;
    return () => { app.draftUndo = null; app.draftRedo = null; };
  });
  $effect(() => {
    const current = JSON.stringify(draft),
      saved = baseline;
    if (current !== last) {
      untrack(() => {
        previous.push(last);
        if (previous.length > 40) previous.shift();
        following.length = 0;
      });
      last = current;
    }
    app.gradientDraft = JSON.parse(current);
    app.gradientBaseline = saved;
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

  const sorted = $derived([...draft.stops].sort((a, b) => a.pos - b.pos));
  const interpolation = $derived(draft.interpolation ? " in " + draft.interpolation : "");
  const radial = $derived((draft.shape ?? "circle") + " at " + (draft.origin ?? "center"));
  const css = $derived(
    draft.type === "linear"
      ? `linear-gradient(${draft.angle}deg${interpolation}, ${sorted.map((s) => `${s.hex} ${s.pos}%`).join(", ")})`
      : `radial-gradient(${radial}${interpolation}, ${sorted.map((s) => `${s.hex} ${s.pos}%`).join(", ")})`,
  );
  const stop = $derived<Stop | undefined>(draft.stops[active]);

  function open(g: Gradient) {
    draft = structuredClone($state.snapshot(g));
    active = 0;
    baseline = JSON.stringify(draft);
    last = baseline;
    previous.length = 0;
    following.length = 0;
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
    const move = (ev: PointerEvent) => {
      const r = bar.getBoundingClientRect();
      draft.stops[i].pos = Math.max(0, Math.min(100, Math.round(((ev.clientX - r.left) / r.width) * 100)));
    };
    el.onpointermove = move;
    el.onpointerup = () => { el.onpointermove = null; el.onpointerup = null; };
  }
  async function save() {
    const name = draft.name.trim() || (await app.prompt("اسم التدرج", t("تدرجي")));
    if (!name) return;
    const id = draft.id || crypto.randomUUID().replaceAll("-", "");
    const gradient = { ...$state.snapshot(draft), id, name };
    if (!(await app.edit([{ op: "saveGradient", gradient }], "حُفظ التدرج"))) return false;
    open(gradient);
    return true;
  }
  async function remove(g: Gradient) {
    if (!(await app.confirm("حذف التدرج", "حذف التدرج؟", true))) return;
    if (!(await app.edit([{ op: "deleteGradient", id: g.id }]))) return;
    if (draft.id === g.id) open(fresh());
  }
  async function exportCss() {
    try { if (await ipc.exportText(`${draft.name.replace(/[\\/:*?"<>|]/g, "-") || "gradient"}.css`, `.gradient {\n  background: ${css};\n}\n`)) app.toast("حُفظ الملف"); }
    catch (e) { app.fail(e); }
  }
</script>

<div class="grid">
  <section class="glass card editor" aria-label={t("محرّر التدرجات")}>
    <div class="preview" style:background={css}></div>

    <div class="line">
      <input class="field name" dir="auto" bind:value={draft.name} maxlength="100" aria-label={t("اسم التدرج")} placeholder={t("اسم التدرج")} />
      <Choice options={["خطي", "دائري"]} value={draft.type === "linear" ? 0 : 1} onchange={(i) => (draft.type = i ? "radial" : "linear")} label="النوع" />
    </div>

    <div class="group">
      <div class="group-head">
        <span class="eyebrow">{t("نقاط التدرج")}</span>
        <span class="muted small">{t("انقر مرتين على الشريط لإضافة نقطة")}</span>
      </div>
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="bar" dir="ltr" bind:this={bar} style:background={`linear-gradient(90deg, ${sorted.map((s) => `${s.hex} ${s.pos}%`).join(", ")})`} ondblclick={(e) => { if (e.target === bar) addStop(e); }}>
        {#each draft.stops as s, i}
          <button class="knob" class:on={i === active} style:left="{s.pos}%" style:background={s.hex}
            aria-label={t("موضع النقطة") + " " + s.pos + "%"}
            aria-pressed={i === active}
            onfocus={() => (active = i)} onclick={() => (active = i)}
            onpointerdown={(e) => drag(e, i)}
            onkeydown={(e) => { if (e.key.startsWith("Arrow")) e.preventDefault(); const step = e.shiftKey ? 10 : 1; if (e.key === "ArrowLeft" || e.key === "ArrowDown") s.pos = Math.max(0, s.pos - step); if (e.key === "ArrowRight" || e.key === "ArrowUp") s.pos = Math.min(100, s.pos + step); }}
          ></button>
        {/each}
      </div>
      {#if stop}
        <div class="line stop">
          <label class="inline"><span class="muted">{t("لون النقطة")}</span>
            <span class="chip" style:background={stop.hex} aria-hidden="true"></span>
            <input class="field code hex" dir="ltr" value={stop.hex} maxlength="7" aria-label={t("لون النقطة")}
              onchange={(e) => { const v = (e.currentTarget as HTMLInputElement).value; if (isHex(v)) stop.hex = normalHex(v); else app.fail("أدخل ست خانات HEX."); }} />
          </label>
          <label class="inline"><span class="muted">{t("موضع النقطة")}</span>
            <input class="field code pos" dir="ltr" type="number" min="0" max="100" value={stop.pos} required oninput={(e) => { if (e.currentTarget.validity.valid) stop.pos = e.currentTarget.valueAsNumber; }} onblur={(e) => { e.currentTarget.value = String(stop.pos); }} aria-label={t("موضع النقطة")} />
          </label>
          <button class="pill" onclick={() => (stop.hex = app.ws!.color)}><span class="chip" style:background={app.ws!.color} aria-hidden="true"></span>{t("استخدام اللون المحدد")}</button>
        </div>
      {/if}
      <div class="line">
        <button class="pill" onclick={() => addStop()} disabled={draft.stops.length >= 32}><Icon name="plus" size={16} />{t("إضافة نقطة")}</button>
        <button class="pill" disabled={draft.stops.length <= 2} onclick={() => { draft.stops.splice(active, 1); active = Math.min(active, draft.stops.length - 1); }}><Icon name="minus" size={16} />{t("إزالة النقطة")}</button>
        <button class="pill pill-quiet" onclick={() => draft.stops.forEach((s) => (s.pos = 100 - s.pos))}><Icon name="arrows-exchange" size={16} />{t("عكس النقاط")}</button>
        <button class="pill pill-quiet" onclick={() => sorted.forEach((s, i) => (s.pos = Math.round((i * 100) / (sorted.length - 1))))}>{t("توزيع النقاط")}</button>
      </div>
    </div>

    <div class="group">
      <span class="eyebrow">{t("الشكل والمزج")}</span>
      <div class="line">
        <Select options={INTERPOLATIONS} raw value={Math.max(0, INTERP_VALUES.indexOf((draft.interpolation ?? "") as "" | "oklch" | "oklab"))} onchange={(i) => (draft.interpolation = INTERP_VALUES[i])} label="مزج الألوان" width={112} />
        {#if draft.type === "linear"}
          <input class="angle" dir="ltr" type="range" min="0" max="360" bind:value={draft.angle} aria-label={t("الزاوية")} />
          <span class="code angle-value">{draft.angle}°</span>
          <Choice options={ANGLES.map((a) => a + "°")} raw value={ANGLES.indexOf(draft.angle as (typeof ANGLES)[number])} onchange={(i) => (draft.angle = ANGLES[i])} label="الزاوية" />
        {:else}
          <Select options={SHAPE_LABELS} value={Math.max(0, SHAPES.indexOf((draft.shape ?? "circle") as "circle" | "ellipse"))} onchange={(i) => (draft.shape = SHAPES[i])} label="الشكل" width={128} />
          <Select options={ORIGIN_LABELS} value={Math.max(0, ORIGINS.indexOf((draft.origin ?? "center") as "center" | "top" | "bottom" | "left" | "right"))} onchange={(i) => (draft.origin = ORIGINS[i])} label="الموضع" width={112} />
        {/if}
      </div>
    </div>

    <code class="css code">{css}</code>
    <div class="line actions">
      <button class="pill pill-accent" onclick={save}><Icon name="device-floppy" size={16} />{t("حفظ التدرج")}</button>
      <button class="pill" onclick={() => app.copy(`background: ${css};`, true)}><Icon name="copy" size={16} />{t("نسخ CSS")}</button>
      <button class="pill" onclick={exportCss}><Icon name="download" size={16} />{t("تصدير CSS")}</button>
      <button class="pill pill-quiet" onclick={() => { draft.id = ""; draft.name += " (2)"; }}>{t("نسخ التدرج")}</button>
      <button class="round" disabled={!previous.length} onclick={() => travelDraft(false)} title={t("تراجع عن تعديل التدرج")} aria-label={t("تراجع عن تعديل التدرج")}><Icon name="arrow-back-up" size={16} class="flip-rtl" /></button>
      {#if dirty}<span class="unsaved" role="status">{t("تعديلات غير محفوظة")}</span>{/if}
    </div>
  </section>

  <section class="glass card">
    <header class="head">
      <h2>{t("مكتبة التدرجات")}</h2>
      <button class="round" onclick={() => replaceDraft(fresh())} title={t("تدرج جديد")} aria-label={t("تدرج جديد")}><Icon name="plus" size={16} /></button>
    </header>
    {#if app.ws!.gradients.length === 0}
      <p class="muted">{t("احفظ تدرجك للعودة إليه في أي وقت.")}</p>
    {/if}
    <ul>
      {#each app.ws!.gradients as g (g.id)}
        {@const sw = [...g.stops].sort((a, b) => a.pos - b.pos).map((s) => `${s.hex} ${s.pos}%`).join(", ")}
        <li class:on={g.id === draft.id}>
          <button class="item" onclick={() => replaceDraft(g)} aria-current={g.id === draft.id || undefined}>
            <span class="thumb" style:background={`${g.type}-gradient(${g.type === "linear" ? g.angle + "deg" : (g.shape ?? "circle") + " at " + (g.origin ?? "center")}${g.interpolation ? " in " + g.interpolation : ""}, ${sw})`}></span>
            <span dir="auto">{g.name}</span>
          </button>
          <button class="round small-round" onclick={() => remove(g)} title={t("حذف التدرج")} aria-label={t("حذف التدرج") + " " + g.name}><Icon name="trash" size={15} /></button>
        </li>
      {/each}
    </ul>
  </section>
</div>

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
  .preview {
    height: 148px;
    border-radius: 18px;
    border: 1px solid var(--line);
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
    border-radius: 12px;
    border: 1px solid var(--line);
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
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.5), 0 3px 8px rgb(0 0 0 / 0.35);
    cursor: ew-resize;
    --hand: grab;
    touch-action: none;
  }
  /* The selected stop wears the loupe: a yellow frame between two black lines. */
  .knob.on {
    border-color: var(--color-brand);
    box-shadow: 0 0 0 1px #111, 0 0 0 3px var(--canvas), 0 3px 8px rgb(0 0 0 / 0.35);
  }
  .hex {
    width: 120px;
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
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .small-round {
    width: 34px;
    height: 34px;
  }
  .small {
    font-size: var(--text-label);
  }
</style>
