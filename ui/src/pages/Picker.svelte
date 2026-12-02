<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t, colorName } from "../lib/i18n";
  import { addToPalette, exportColors, useInContrast } from "../lib/actions";
  import type { Frame } from "../lib/types";
  import { onDestroy } from "svelte";
  import {
    parseColor,
    hex as toHex,
    composite,
    oklch,
    perceptual as lchColor,
    inSrgbGamut,
    hsvToHex,
    formatsForHex,
    inkForHex,
  } from "../lib/color-tools";
  import Icon from "../components/Icon.svelte";
  import Select from "../components/Select.svelte";
  import Choice from "../components/Choice.svelte";

  const KINDS = ["متجاورة", "متكاملة", "ثلاثية", "متكاملة منقسمة", "أحادية اللون", "عالية التباين"];
  const MAIN = ["HEX", "RGB", "HSL", "OKLCH"] as const;
  const MORE = ["RGBA", "HSV", "HSB", "CMYK"] as const;

  let kind = $state(app.tools.harmony);
  let frame = $state<Frame | null>(null);
  let hexText = $state(app.ws!.color);
  let more = $state(app.tools.formats);
  // The spectrum and OKLCH sliders preview locally at 0 ms while dragging and commit once on settle.
  let hsv = $state<[number, number, number]>([0, 0, 0]);
  let previewHex = $state<string | null>(null);
  let previewLch = $state<[number, number, number] | null>(null);
  let dragging = $state(false);
  let harmonicRaf = 0;

  let generation = 0;
  async function load(hex: string, fromSpectrum = false) {
    try {
      const revision = ++generation;
      const f = await ipc.frame(hex, kind);
      if (revision !== generation) return;
      frame = f;
      if (!dragging) {
        previewHex = null;
        previewLch = null;
        if (!fromSpectrum) hsv = [...f.hsv];
        if (document.activeElement?.id !== "hex-field") hexText = f.hex;
      }
    } catch (e) {
      app.fail(e);
    }
  }
  $effect(() => { load(app.ws!.color); void kind; });

  onDestroy(() => {
    cancelAnimationFrame(harmonicRaf);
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
  function spectrum(e: PointerEvent, el: HTMLElement) {
    const r = el.getBoundingClientRect();
    const s = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
    const v = 1 - Math.min(1, Math.max(0, (e.clientY - r.top) / r.height));
    hsv = [hsv[0], s, v];
    showLive(hsvToHex(hsv[0], s, v));
  }
  function hue(value: number) {
    hsv = [value, hsv[1], hsv[2]];
    showLive(hsvToHex(value, hsv[1], hsv[2]));
  }
  async function settle() {
    dragging = false;
    generation++;
    const revision = ++commitRevision;
    try {
      const target = previewHex ?? hsvToHex(...hsv);
      previewLch = null;
      await commit(target);
      await load(target, true);
      if (revision === commitRevision) previewHex = null;
    } catch (e) {
      app.fail(e);
    }
  }
  function spectrumKeys(e: KeyboardEvent) {
    const step = e.shiftKey ? 0.1 : 0.01;
    let [h, s, v] = hsv;
    if (e.key === "ArrowLeft") s -= step;
    else if (e.key === "ArrowRight") s += step;
    else if (e.key === "ArrowUp") v += step;
    else if (e.key === "ArrowDown") v -= step;
    else return;
    e.preventDefault();
    hsv = [h, Math.min(1, Math.max(0, s)), Math.min(1, Math.max(0, v))];
    previewHex = hsvToHex(...hsv);
    settle();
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
    try {
      const color = parseColor(hexText);
      const next = color.alpha < 1 ? composite(color.hex, app.contrastBg, color.alpha) : color.hex;
      hexText = next;
      previewHex = null;
      previewLch = null;
      commit(next);
    } catch {
      app.fail("قيمة لون غير صالحة");
    }
  }
  async function actions(e: MouseEvent) {
    const hex = shownHex;
    const i = await app.choose(
      "إجراءات اللون",
      ["نسخ رمز اللون", "استخدام كلون للنص", "استخدام كلون للخلفية", "إضافة إلى لوحة", "تصدير اللون"],
      (e.currentTarget as HTMLElement).getBoundingClientRect(),
    );
    if (i === 0) app.copy(hex);
    if (i === 1) useInContrast(hex, "fg");
    if (i === 2) useInContrast(hex, "bg");
    if (i === 3) addToPalette([hex]);
    if (i === 4 && frame) exportColors(colorName(frame), [[colorName(frame), hex]]);
  }
  const allFormats = $derived([...MAIN, ...MORE].map((k) => `${k}: ${shownFormats[k]}`).join("\n"));
  $effect(() => {
    app.tools.harmony = kind;
    app.tools.formats = more;
    app.tools.perceptual = perceptual;
  });
</script>

{#if frame}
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
            <button class="round on-color" onclick={actions} title={t("إجراءات اللون")} aria-label={t("إجراءات اللون")}><Icon name="dots" size={17} /></button>
          </div>
          <strong class="code hex">{shownHex}</strong>
        </div>
      </section>

      <section class="glass card">
        <div class="head">
          <label class="eyebrow" for="hex-field">{t("قيمة اللون")} <span class="code">HEX · RGB · HSL · OKLCH</span></label>
          <Choice options={["HSV", "OKLCH"]} raw value={perceptual ? 1 : 0} onchange={(i) => (perceptual = i === 1)} label="مساحة الضبط" />
        </div>
        <form class="hexrow" onsubmit={(e) => { e.preventDefault(); applyHex(); }}>
          <input id="hex-field" class="field code" dir="ltr" bind:value={hexText} maxlength="160" spellcheck="false" aria-label={t("قيمة HEX")} />
          <button class="round" type="submit" title={t("اعتماد HEX")} aria-label={t("اعتماد HEX")}><Icon name="check" size={17} /></button>
        </form>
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
            {#if clipped}<small class="gamut-note">{t("ضُبط اللون ضمن نطاق sRGB")}</small>{/if}
          </div>
        {:else}
        <div
          class="spectrum"
          dir="ltr"
          role="slider"
          tabindex="0"
          aria-label={t("تشبع اللون وسطوعه")}
          aria-valuetext={shownHex}
          aria-valuenow={Math.round(hsv[1] * 100)}
          style:--hue="hsl({hsv[0]} 100% 50%)"
          onpointerdown={(e) => { dragging = true; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId); spectrum(e, e.currentTarget as HTMLElement); }}
          onpointermove={(e) => dragging && spectrum(e, e.currentTarget as HTMLElement)}
          onpointerup={settle}
          onpointercancel={settle}
          onkeydown={spectrumKeys}
        >
          <span class="handle" style:left="{hsv[1] * 100}%" style:top="{(1 - hsv[2]) * 100}%" style:background={shownHex}></span>
        </div>
        <input class="hue" dir="ltr" type="range" min="0" max="359" step="1" value={Math.round(hsv[0])} aria-label={t("درجة اللون")}
          oninput={(e) => { dragging = true; hue(+(e.currentTarget as HTMLInputElement).value); }} onchange={settle} />
        {/if}
        <button class="pill pill-accent wide add" onclick={() => addToPalette([shownHex])}>
          <Icon name="plus" size={16} /><span>{t("إضافة إلى لوحة")}</span><span class="dest" dir="auto">{app.palette?.name}</span>
        </button>
      </section>
    </div>

    <div class="col">
      <section class="glass card">
        <header class="head">
          <h3>{t("صيغ اللون")}</h3>
          <button class="round" onclick={() => app.copy(allFormats, true)} title={t("نسخ جميع الصيغ")} aria-label={t("نسخ جميع الصيغ")}><Icon name="copy" size={16} /></button>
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
          {t("المزيد من الصيغ")}
          <Icon name={more ? "chevrons-up" : "chevrons-down"} size={16} />
        </button>
        {#if more}<p class="muted small">{t("sRGB · CMYK تقريبي للطباعة")}</p>{/if}
      </section>

      <section class="glass card">
        <header class="head">
          <h3>{t("تناغم الألوان")}</h3>
          <div class="tools">
            <Select options={KINDS} value={kind} onchange={(i) => (kind = i)} label="تناغم الألوان" width={150} />
            <button class="round" onclick={() => addToPalette(frame!.harmony.map((h) => h.hex))} title={t("إضافة المجموعة إلى لوحة")} aria-label={t("إضافة المجموعة إلى لوحة")}><Icon name="plus" size={16} /></button>
          </div>
        </header>
        <div class="strip" dir="ltr">
          {#each frame.harmony as h}
            <button style:background={h.hex} style:color={h.ink} onclick={() => commit(h.hex)} class="code on-swatch" aria-label="{t('اعتماد اللون')} {h.hex}">{h.hex}</button>
          {/each}
        </div>
      </section>

      {#if app.ws!.history.length}
        <section class="recent">
          <span class="muted small">{t("الألوان الأخيرة")}</span>
          <button class="pill" onclick={() => (app.page = 5)}>{t("عرض السجل")}</button>
          <div class="dots">
            {#each app.ws!.history.slice(0, 6) as hex}
              <button class="dot" style:background={hex} title={hex} aria-label="{t('اعتماد اللون')} {hex}" onclick={() => commit(hex)}></button>
            {/each}
          </div>
        </section>
      {/if}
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
  .eyebrow .code {
    font-size: var(--text-caption);
    opacity: 0.8;
    margin-inline-start: 4px;
  }
  .add {
    margin-top: 4px;
  }
  .add .dest {
    font-weight: 500;
    opacity: 0.72;
    max-width: 16ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .add .dest::before {
    content: "·";
    margin-inline-end: 8px;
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
  .spectrum {
    position: relative;
    height: 120px;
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
  .hue {
    appearance: none;
    width: 100%;
    height: 4px;
    border-radius: 999px;
    background: linear-gradient(to right, #ff0 0%, #f00 2%, #ff0 17%, #0f0 33%, #0ff 50%, #00f 67%, #f0f 83%, #f00 100%);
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
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .head h3 {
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
