<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t, colorName } from "../lib/i18n";
  import { addToPalette, anchorOf, exportColors, sendColors, useInContrast } from "../lib/actions";
  import type { Frame } from "../lib/types";
  import { onDestroy } from "svelte";
  import { hex as toHex, oklch, perceptual as lchColor, inSrgbGamut, formatsForHex, inkForHex } from "../lib/color-tools";
  import { readTyped, type Note } from "../lib/typed";
  import Dock from "../components/Dock.svelte";
  import Icon from "../components/Icon.svelte";
  import Select from "../components/Select.svelte";
  import Choice from "../components/Choice.svelte";
  import Spectrum from "../components/Spectrum.svelte";
  import ColorNotes from "../components/ColorNotes.svelte";

  const KINDS = ["متجاورة", "متقابلة", "ثلاثية", "متقابلة منقسمة", "درجات لون واحد", "عالية التباين", "مربعة", "رباعية"];
  const MAIN = ["HEX", "RGB", "HSL", "OKLCH"] as const;
  const MORE = ["RGBA", "HSV", "HSB", "CMYK"] as const;

  let kind = $state(app.tools.harmony);
  let frame = $state<Frame | null>(null);
  let hexText = $state(app.ws!.color);
  let more = $state(app.tools.formats);
  // The spectrum and OKLCH sliders preview locally at 0 ms while dragging and commit once on settle.
  let previewHex = $state<string | null>(null);
  let previewLch = $state<[number, number, number] | null>(null);
  let dragging = $state(false);
  // What was changed or suspected about the typed color, until the color becomes another one.
  let notes = $state<Note[]>([]);
  let noted = "";
  $effect(() => {
    if (app.ws!.color !== noted) notes = [];
  });

  let generation = 0;
  async function load(hex: string) {
    try {
      const revision = ++generation;
      const f = await ipc.frame(hex, kind);
      if (revision !== generation) return;
      frame = f;
      if (!dragging) {
        previewHex = null;
        previewLch = null;
        if (document.activeElement?.id !== "hex-field") hexText = f.hex;
      }
    } catch (e) {
      app.fail(e);
    }
  }
  $effect(() => { load(app.ws!.color); void kind; });

  onDestroy(() => {
    generation++;
  });
  let commitRevision = 0;
  async function commit(hex: string) {
    if (hex.toUpperCase() !== app.ws!.color.toUpperCase()) await app.edit([{ op: "setColor", hex }]);
  }

  // While a slider or the spectrum moves, the specimen, the values and the name follow every step.
  // The swatch and the values are computed here; the name and the harmony come from the core, one
  // request at a time with the newest color winning, so a fast drag never queues up stale replies.
  let liveWanted: string | null = null;
  let liveBusy = false;
  async function liveFrame(hex: string) {
    liveWanted = hex;
    if (liveBusy) return;
    liveBusy = true;
    try {
      while (liveWanted) {
        const next = liveWanted;
        liveWanted = null;
        const f = await ipc.frame(next, kind).catch(() => null);
        // Applied only while the preview is still on screen; settle() loads the committed color.
        if (f && previewHex) frame = f;
      }
    } finally {
      liveBusy = false;
    }
  }
  function showLive(hex: string) {
    previewHex = hex;
    if (document.activeElement?.id !== "hex-field") hexText = hex;
    void liveFrame(hex);
  }
  async function settle(target: string) {
    dragging = false;
    generation++;
    const revision = ++commitRevision;
    previewHex = target;
    previewLch = null;
    await commit(target);
    await load(target);
    if (revision === commitRevision) previewHex = null;
  }
  let perceptual = $state(app.tools.perceptual);
  const shownHex = $derived(previewHex ?? frame?.hex ?? "#000000");
  const shownInk = $derived(previewHex ? inkForHex(previewHex) : (frame?.ink ?? "#FFFFFF"));
  const shownFormats = $derived(previewHex ? formatsForHex(previewHex) : (frame?.formats ?? formatsForHex("#000000")));
  const lch = $derived(previewLch ?? oklch(shownHex));
  let clipped = $state(false);
  const chromaLimit = $derived.by(() => {
    if (!perceptual) return 0;
    let low = 0,
      high = 0.5;
    for (let i = 0; i < 12; i++) {
      const mid = (low + high) / 2;
      if (inSrgbGamut(lchColor(lch[0], mid, lch[2]))) low = mid;
      else high = mid;
    }
    return low;
  });
  function adjust(i: number, value: number, settleNow = false) {
    const next: [number, number, number] = [...lch] as [number, number, number];
    next[i] = value;
    const c = lchColor(next[0], next[1], next[2]);
    clipped = !inSrgbGamut(c);
    const clampedHex = toHex(c);
    previewLch = next;
    showLive(clampedHex);
    if (settleNow) {
      dragging = false;
      previewLch = null;
      previewHex = null;
      commit(clampedHex);
    }
  }
  function applyHex() {
    const typed = readTyped(hexText, app.contrastBg);
    if (typed) use(typed.hex, typed.notes);
    else app.fail("قيمة لون غير صالحة");
  }
  /** Takes a typed color, or the other reading a note offered. */
  function use(hex: string, about: Note[] = []) {
    hexText = hex;
    previewHex = null;
    previewLch = null;
    noted = hex;
    notes = about;
    commit(hex);
  }
  async function actions(e: MouseEvent) {
    const hex = shownHex,
      anchor = anchorOf(e);
    const i = await app.choose("خيارات اللون", ["نسخ رمز اللون", "استخدام كلون للنص", "استخدام كلون للخلفية", "إضافة إلى لوحة…", "تصدير اللون"], anchor);
    if (i === 0) app.copy(hex);
    if (i === 1) useInContrast(hex, "fg");
    if (i === 2) useInContrast(hex, "bg");
    if (i === 3) addToPalette([hex], anchor);
    if (i === 4 && frame) exportColors(colorName(frame), [[colorName(frame), hex]]);
  }
  const allFormats = $derived([...MAIN, ...MORE].map((k) => `${k}: ${shownFormats[k]}`).join("\n"));
  $effect(() => {
    app.tools.harmony = kind;
    app.tools.formats = more;
    app.tools.perceptual = perceptual;
  });
</script>

<!-- In a narrow window the color's own name is a button, not a heading, so these stand right under the page's. -->
{#snippet title(name: string)}<svelte:element this={app.compact ? "h2" : "h3"} class="title">{t(name)}</svelte:element>{/snippet}
{#snippet method()}
  <Choice options={["HSV", "OKLCH"]} raw value={perceptual ? 1 : 0} onchange={(i) => (perceptual = i === 1)} label="طريقة الضبط" />
{/snippet}
{#snippet typing()}
  <form class="hexrow" onsubmit={(e) => { e.preventDefault(); applyHex(); }}>
    <input id="hex-field" class="field code" dir="ltr" bind:value={hexText} maxlength="160" spellcheck="false" autocomplete="off" aria-label={t("رمز اللون")} />
    <button class="round" type="submit" title={t("تطبيق اللون")} aria-label={t("تطبيق اللون")}><Icon name="check" size={17} /></button>
  </form>
{/snippet}
{#snippet tuning()}
  {#if perceptual}
    <div class="lch-grid" dir="ltr">
      {#each ["L","C","H"] as axis,i}
        <label class="lch-row">
          <span class="code axis">{axis}</span>
          <input type="range" min="0" max={[1,.4,360][i]} step={[.005,.001,1][i]} value={lch[i]}
            oninput={e => { dragging = true; adjust(i, +e.currentTarget.value, false); }}
            onchange={e => adjust(i, +e.currentTarget.value, true)} />
          <span class="code val-num">{lch[i].toFixed(i===2?0:3)}</span>
        </label>
      {/each}
    </div>
    <div class="lch-meta">
      <small class="code muted">sRGB · C ≤ {chromaLimit.toFixed(3)}</small>
      {#if clipped}<small class="gamut-note">{t("استُخدم أقرب لون تعرضه الشاشات")}</small>{/if}
    </div>
  {:else}
    <Spectrum hex={shownHex} height={app.compact ? 168 : 120} oninput={(hex) => { dragging = true; showLive(hex); }} onchange={settle} />
  {/if}
{/snippet}
{#snippet codes()}
  <section class="glass card">
    <header class="head">
      {@render title("رموز اللون")}
      <button class="round" onclick={() => app.copy(allFormats, true)} title={t("نسخ كل الرموز")} aria-label={t("نسخ كل الرموز")}><Icon name="copy" size={16} /></button>
    </header>
    <div class="formats">
      {#each more ? [...MAIN, ...MORE] : MAIN as key}
        <button class="format" onclick={() => app.copy(shownFormats[key], true)} title={t("نسخ ") + key}>
          <span class="key code">{key === "CMYK" ? "CMYK ≈" : key}</span>
          <span class="code val">{shownFormats[key]}</span>
          <Icon name="copy" size={15} class="muted" />
        </button>
      {/each}
    </div>
    <button class="pill wide between" onclick={() => (more = !more)} aria-expanded={more}>
      {t("رموز أخرى")}
      <Icon name={more ? "chevrons-up" : "chevrons-down"} size={16} />
    </button>
    {#if more}<p class="muted small">{t("رموز CMYK تقريبية، فراجعها قبل الطباعة")}</p>{/if}
  </section>
{/snippet}
{#snippet matching()}
  <section class="glass card">
    <header class="head">
      {@render title("ألوان متناسقة")}
      <div class="tools">
        <Select options={KINDS} value={kind} onchange={(i) => (kind = i)} label="ألوان متناسقة" width={150} />
        <button class="round" onclick={(e) => sendColors({ name: t(KINDS[kind]), colors: frame!.harmony }, anchorOf(e))} title={t("استخدام هذه الألوان في…")} aria-label={t("استخدام هذه الألوان في…")} aria-haspopup="menu"><Icon name="send" size={16} /></button>
      </div>
    </header>
    <div class="strip" dir="ltr">
      {#each frame!.harmony as h}
        <button style:background={h.hex} style:color={h.ink} onclick={() => commit(h.hex)} class="code on-swatch" aria-label="{t('تطبيق اللون')} {h.hex}">{h.hex}</button>
      {/each}
    </div>
  </section>
{/snippet}
{#snippet recent()}
  {#if app.ws!.history.length}
    <section class="recent">
      <span class="muted small">{t("الألوان الأخيرة")}</span>
      <button class="pill" onclick={() => (app.page = 5)}>{t("عرض السجل")}</button>
      <div class="dots">
        {#each app.ws!.history.slice(0, 6) as hex}
          <button class="dot" style:background={hex} title={hex} aria-label="{t('تطبيق اللون')} {hex}" onclick={() => commit(hex)}></button>
        {/each}
      </div>
    </section>
  {/if}
{/snippet}

{#if frame && app.compact}
  <!-- The color stays in sight while it is being tuned; a press on it copies its code. -->
  <button class="specimen now" class:dragging style:background={shownHex} style:color={shownInk} onclick={() => app.copy(shownHex)} aria-label="{t('نسخ اللون')}: {colorName(frame)} {shownHex}">
    <span class="called"><strong>{colorName(frame)}</strong><small>{t(frame.base)}{t("، ")}{t(frame.shade)}</small></span>
    <span class="code hex">{shownHex}<Icon name="copy" size={16} /></span>
  </button>
  <section class="glass card">
    {@render tuning()}
    {@render typing()}
    <ColorNotes {notes} onpick={use} />
    <div class="head"><span class="muted small">{t("طريقة الضبط")}</span>{@render method()}</div>
  </section>
  {@render recent()}
  {@render codes()}
  {@render matching()}
  <Dock
    before={{ icon: "send", label: t("استخدام في…"), run: (e) => sendColors({ name: colorName(frame!), colors: [{ hex: shownHex, name: colorName(frame!) }] }, anchorOf(e)), menu: true }}
    main={{ icon: "plus", label: t("إضافة إلى اللوحة"), detail: app.palette?.name, run: () => addToPalette([shownHex]) }}
    other={{ label: t("إضافة إلى لوحة أخرى"), run: (e) => addToPalette([shownHex], anchorOf(e)) }}
  />
{:else if frame}
  <div class="grid">
    <div class="col">
      <section class="specimen" class:dragging style:background={shownHex} style:color={shownInk}>
        <div class="face">
          <div class="names">
            {#if app.language === "ar"}<small class="code english">{frame.english.toLowerCase()}</small>{/if}
            <h2>{colorName(frame)}</h2>
            <small>{t(frame.base)}{t("، ")}{t(frame.shade)}</small>
          </div>
          <div class="quick">
            <button class="round on-color" onclick={() => app.copy(shownHex)} title={t("نسخ اللون")} aria-label={t("نسخ اللون")}><Icon name="copy" size={17} /></button>
            <button class="round on-color" onclick={() => exportColors(colorName(frame), [[colorName(frame), shownHex]])} title={t("تصدير اللون")} aria-label={t("تصدير اللون")}><Icon name="download" size={17} /></button>
            <button class="round on-color" onclick={actions} title={t("خيارات اللون")} aria-label={t("خيارات اللون")}><Icon name="dots" size={17} /></button>
          </div>
          <strong class="code hex">{shownHex}</strong>
        </div>
      </section>

      <section class="glass card">
        <div class="head">
          <label class="eyebrow" for="hex-field">{t("رمز اللون")} <span class="muted">{t("بأي صيغة: HEX أو RGB أو HSL أو CMYK")}</span></label>
          {@render method()}
        </div>
        {@render typing()}
        <ColorNotes {notes} onpick={use} />
        {@render tuning()}
        <div class="add">
          <button class="pill pill-accent" onclick={() => addToPalette([shownHex])}>
            <Icon name="plus" size={16} /><span>{t("إضافة إلى")}</span><span class="dest" dir="auto">{app.palette?.name}</span>
          </button>
          <button class="pill pill-accent other" onclick={(e) => addToPalette([shownHex], anchorOf(e))} title={t("إضافة إلى لوحة أخرى")} aria-label={t("إضافة إلى لوحة أخرى")} aria-haspopup="menu"><Icon name="chevron-down" size={16} /></button>
        </div>
      </section>
    </div>

    <div class="col">
      {@render codes()}

      {@render matching()}

      {@render recent()}
    </div>
  </div>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: 18px;
    align-items: start;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .card {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .specimen {
    border-radius: 24px;
    padding: 22px;
    min-height: 136px;
    border: 1px solid var(--line);
    transition:
      background-color var(--dur-enter) var(--ease-out),
      color var(--dur-enter) var(--ease-out);
  }
  .specimen.dragging {
    transition: none;
  }
  .now {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 92px;
    padding: 14px 18px;
    text-align: start;
    cursor: pointer;
  }
  .now .hex {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    font-weight: 600;
  }
  .called {
    display: grid;
    min-width: 0;
    line-height: 1.7;
  }
  .called strong {
    font-size: var(--text-title);
    font-weight: 600;
  }
  @media (min-height: 620px) {
    .now {
      position: sticky;
      top: 6px;
      z-index: 5;
    }
  }
  :global(:root.compact) .card {
    padding: 16px;
  }
  .lch-grid {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 6px 2px;
  }
  .lch-row {
    display: grid;
    grid-template-columns: 22px 1fr 56px;
    align-items: center;
    gap: 10px;
  }
  .lch-row .axis {
    font-weight: 600;
    color: var(--muted);
  }
  .lch-row .val-num {
    text-align: end;
    font-size: var(--text-label);
  }
  .lch-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .gamut-note {
    color: var(--accent-text);
    font-size: var(--text-caption);
  }
  .face {
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-rows: 1fr auto;
    gap: 6px 12px;
    height: 100%;
  }
  .names {
    display: flex;
    flex-direction: column;
  }
  .names h2 {
    margin: 0;
    font-size: var(--text-feature);
    font-weight: 600;
    line-height: 1.4;
  }
  .english {
    opacity: 0.8;
    align-self: flex-start;
  }
  .quick {
    display: flex;
    gap: 8px;
    align-self: start;
  }
  .on-color {
    background: color-mix(in srgb, currentColor 14%, transparent);
    border-color: color-mix(in srgb, currentColor 22%, transparent);
    color: inherit;
  }
  .hex {
    grid-column: 2;
    align-self: end;
    font-size: var(--text-heading);
  }
  .eyebrow .muted {
    font-weight: 400;
    letter-spacing: 0;
    margin-inline-start: 6px;
  }
  /* One button in two parts: the palette in use, and the list of the others. */
  .add {
    margin-top: 4px;
    display: flex;
    gap: 2px;
  }
  .add .pill:first-child {
    flex: 1;
    min-width: 0;
    border-start-end-radius: 6px;
    border-end-end-radius: 6px;
  }
  .add .other {
    padding-inline: 12px;
    border-start-start-radius: 6px;
    border-end-start-radius: 6px;
  }
  .add .dest {
    max-width: 22ch;
    /* An Arabic name keeps the dots under its last letter in the English interface too. */
    line-height: 1.66;
    overflow: hidden;
    text-overflow: ellipsis;
    text-decoration: underline;
    text-underline-offset: 5px;
    text-decoration-thickness: 1px;
  }
  .hexrow {
    display: flex;
    gap: 8px;
  }
  .wide {
    width: 100%;
  }
  .between {
    justify-content: space-between;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .title {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }
  .tools {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .formats {
    display: flex;
    flex-direction: column;
  }
  .format {
    all: unset;
    display: grid;
    grid-template-columns: 64px 1fr auto;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    cursor: pointer;
    direction: ltr;
  }
  .format:hover {
    background: var(--tint);
  }
  .format {
    --focus-offset: -2px;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  .key {
    font-size: var(--text-caption);
    color: var(--muted);
  }
  .val {
    font-size: var(--text-control);
  }
  .strip {
    display: flex;
    height: 64px;
    border-radius: 16px;
    overflow: hidden;
  }
  .strip button {
    all: unset;
    flex: 1;
    display: grid;
    place-items: center;
    font-size: var(--text-caption);
    font-weight: 600;
    cursor: pointer;
    transition: flex var(--dur-menu) var(--ease-out);
  }
  .strip button:hover {
    flex: 1.3;
  }
  /* Five codes in a row stay whole on a small phone; with the phone's largest text they take a second one. */
  :global(:root.compact) .strip {
    flex-wrap: wrap;
    height: auto;
  }
  :global(:root.compact) .strip button {
    flex: 1 0 auto;
    min-height: 64px;
    font-size: min(var(--text-caption), 3.4vw);
  }
  .recent {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
    padding-inline: 4px;
  }
  .dots {
    display: flex;
    gap: 8px;
  }
  .dot {
    all: unset;
    width: 34px;
    height: 34px;
    border-radius: 999px;
    box-shadow: inset 0 0 0 1px var(--line);
    cursor: pointer;
    transition: transform var(--dur-hover) var(--ease-out);
  }
  .dot:hover {
    transform: scale(1.08);
  }
  .small {
    font-size: var(--text-label);
    margin: 0;
  }
</style>
