<script lang="ts">
  // The image's colors before they become a theme: each one can be left out, and the theme named.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import type { Draft } from "../lib/forge.svelte";
  import { MAX_NAME } from "../lib/forge";
  import Icon from "./Icon.svelte";

  let {
    draft,
    busy,
    ongenerate,
    onchoose,
    oncancel,
    ondiscard,
  }: { draft: Draft; busy: boolean; ongenerate: () => void; onchoose: () => void; oncancel: () => void; ondiscard: () => void } = $props();

  const kept = $derived(draft.kept.filter(Boolean).length);
  const colorName = (c: { name: string; english: string }) => (app.language === "en" ? c.english : c.name);
  const percent = (p: number) => (p >= 10 ? Math.round(p) : Math.round(p * 10) / 10);
  let making = $state(false);
  async function make() {
    if (making) return;
    making = true;
    try {
      await ongenerate();
    } finally {
      making = false;
    }
  }
</script>

<section class="glass draft" aria-labelledby="forge-draft-title">
  <header class="head">
    <div class="titles">
      <h2 id="forge-draft-title">{t("ألوان الصورة")}</h2>
      <p class="muted small">{t("أوقف أي لون لا تريده في السمة. الأكبر مساحة أولاً.")}</p>
    </div>
    <span class="muted small count" aria-live="polite">{t("ستُبنى السمة من {0} من {1} ألوان", kept, draft.result.colors.length)}</span>
  </header>
  <div class="body">
    <figure class="picture">
      <img src={draft.result.preview} alt={t("الصورة المختارة: {0}", draft.result.name)} />
      <figcaption class="muted small"><bdi>{draft.result.name}</bdi> · <span class="code">{draft.result.width} × {draft.result.height}</span></figcaption>
    </figure>
    <ul class="colors">
      {#each draft.result.colors as c, i (c.hex + i)}
        <li>
          <button class="color" class:off={!draft.kept[i]} aria-pressed={draft.kept[i]} onclick={() => (draft.kept[i] = !draft.kept[i])}>
            <span class="chip" style:background={c.hex}></span>
            <span class="label">
              <span class="name">{colorName(c)}</span>
              {#if !draft.kept[i]}<span class="left-out">{t("خارج السمة")}</span>{/if}
            </span>
            <span class="code hex">{c.hex}</span>
            <span class="muted code share">{percent(c.percent)}%</span>
            <span class="state" aria-hidden="true"><Icon name={draft.kept[i] ? "check" : "minus"} size={15} /></span>
            {#if draft.kept[i]}<span class="sr">{t("ضمن السمة")}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  </div>
  <label class="naming">
    <span class="eyebrow">{t("اسم السمة")}</span>
    <input class="field" dir="auto" maxlength={MAX_NAME} value={draft.name} oninput={(e) => (draft.name = e.currentTarget.value)} onkeydown={(e) => e.key === "Enter" && kept && make()} />
  </label>
  <div class="row">
    <button class="pill pill-accent" disabled={busy || making || !kept} onclick={make}><Icon name="wand" size={16} />{t("توليد السمة")}</button>
    <button class="pill" disabled={busy} onclick={onchoose}><Icon name="upload" size={16} />{t("صورة أخرى")}</button>
    <button class="pill pill-quiet" onclick={ondiscard}>{t("إلغاء")}</button>
    {#if busy}
      <span class="busy">
        <span class="progress" aria-hidden="true"><span></span></span>
        <span class="muted small" role="status">{t("جارٍ استخراج الألوان…")}</span>
      </span>
      <button class="pill" onclick={oncancel}>{t("إيقاف")}</button>
    {/if}
  </div>
  {#if !kept}<p class="warn small" role="alert"><Icon name="alert-triangle" size={14} />{t("اختر لوناً واحداً على الأقل لتوليد السمة.")}</p>{/if}
</section>

<style>
  .draft {
    padding: 20px;
    display: grid;
    gap: 16px;
    container-type: inline-size;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 8px 16px;
  }
  .titles {
    display: grid;
    gap: 2px;
  }
  h2 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }
  p {
    margin: 0;
  }
  .small {
    font-size: var(--text-label);
  }
  .body {
    display: grid;
    grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
    gap: 16px;
    align-items: start;
  }
  @container (max-width: 640px) {
    .body {
      grid-template-columns: 1fr;
    }
  }
  .picture {
    margin: 0;
    display: grid;
    gap: 6px;
  }
  .picture img {
    width: 100%;
    max-height: 300px;
    object-fit: contain;
    border-radius: var(--radius-card);
    background: var(--tint);
  }
  .colors {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  .color {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    grid-template-columns: 28px minmax(0, 1fr) auto 52px 20px;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    padding-block: 6px;
    padding-inline: 8px 12px;
    border-radius: var(--radius-control);
    border: 1px solid var(--line);
    background: var(--tint);
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out), opacity var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .color:hover {
      background: var(--tint-strong);
    }
  }
  /* A color left out says so in words, and its text keeps full contrast: only the swatch fades,
     behind a stroke across it. */
  .color.off {
    background: transparent;
    border-style: dashed;
    border-color: var(--glass-control-line);
  }
  .color.off .chip::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--canvas);
    opacity: 0.6;
  }
  .color.off .chip::after {
    content: "";
    position: absolute;
    inset: 13px -2px auto;
    height: 2px;
    border-radius: 2px;
    background: var(--ink);
    box-shadow: 0 0 0 1px var(--canvas);
    transform: rotate(-45deg);
  }
  .color.off .name {
    text-decoration: line-through;
    text-decoration-thickness: 1.5px;
  }
  .color.off .hex {
    color: var(--muted);
  }
  .chip {
    position: relative;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .label {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .left-out {
    flex: none;
    padding: 0 7px;
    border-radius: 999px;
    border: 1px solid var(--glass-control-line);
    font-size: var(--text-caption);
    font-weight: 500;
  }
  .share {
    text-align: end;
    font-size: var(--text-label);
  }
  .state {
    display: grid;
    place-items: center;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .naming {
    display: grid;
    gap: 6px;
    max-width: 420px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .warn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--danger);
  }
  .busy {
    display: inline-flex;
    align-items: center;
    gap: 10px;
  }
  /* Work in progress, not decoration: a segment runs along the track while the image is read.
     Reduced motion leaves it still, at the start. */
  .progress {
    position: relative;
    width: 96px;
    height: 4px;
    border-radius: 999px;
    background: var(--tint-strong);
    overflow: hidden;
  }
  .progress span {
    position: absolute;
    inset-block: 0;
    width: 40%;
    border-radius: inherit;
    background: var(--ink);
    animation: progress 1.2s var(--ease-out) infinite;
  }
  @keyframes progress {
    from {
      inset-inline-start: -40%;
    }
    to {
      inset-inline-start: 100%;
    }
  }
</style>
