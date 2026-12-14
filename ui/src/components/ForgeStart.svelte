<script lang="ts">
  // Theme Forge's first screen: one obvious way in (an image), and the themes already made.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { MODES, health } from "../lib/forge";
  import type { ImageResult, ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";

  let {
    themes,
    busy,
    analysis,
    onchoose,
    onpaste,
    onexample,
    onanalysis,
    oncancel,
    onopen,
  }: {
    themes: ThemeDocument[];
    busy: boolean;
    analysis: ImageResult | null;
    onchoose: () => void;
    onpaste: () => void;
    onexample: () => void;
    onanalysis: () => void;
    oncancel: () => void;
    onopen: (id: string) => void;
  } = $props();

  /** The colors a theme's card shows on its page in each mode: brand first, then the statuses. */
  const DOTS = ["primary", "accent", "success", "warning", "danger"];
  const day = (iso: string) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleDateString(app.language === "ar" ? "ar" : "en", { dateStyle: "medium" });
  };
</script>

<section class="glass start" aria-labelledby="forge-start-title">
  <div class="target">
    <span class="well" aria-hidden="true"><Icon name="wand" size={26} /></span>
    <h2 id="forge-start-title" tabindex="-1">{t("أفلت صورة ← ولّد سمة")}</h2>
    <p class="muted lead">{t("لقطة شاشة أو لوحة إلهام أو أي صورة: تُستخرج ألوانها، ثم تصبح نظام ألوان بوضعين فاتح وداكن.")}</p>
    <div class="row center">
      <button class="pill pill-accent" disabled={busy} onclick={onchoose}><Icon name="upload" size={16} />{t("اختيار صورة")}</button>
      <button class="pill" disabled={busy} onclick={onpaste}><Icon name="copy" size={16} />{t("لصق صورة")}<kbd>{app.platform === "macos" ? "⌘V" : "Ctrl+V"}</kbd></button>
      <button class="pill pill-quiet" disabled={busy} onclick={onexample}>{t("تجربة مثال")}</button>
    </div>
    {#if analysis && !busy}
      <button class="pill pill-quiet reuse" onclick={onanalysis}><Icon name="photo" size={16} /><span>{t("استخدام ألوان «{0}» من تحليل الصور", analysis.name)}</span></button>
    {/if}
    {#if busy}
      <div class="row center busy">
        <span class="progress" aria-hidden="true"><span></span></span>
        <span role="status">{t("جارٍ استخراج الألوان…")}</span>
        <button class="pill" onclick={oncancel}>{t("إلغاء")}</button>
      </div>
    {/if}
    <p class="muted small privacy"><Icon name="lock" size={14} />{t("تبقى الصورة على جهازك، ولا يُحفظ منها إلا اسمها ومقاسها وألوانها.")}</p>
  </div>
  <ol class="steps">
    <li><span class="n" aria-hidden="true">1</span><span class="step"><strong>{t("استخراج الألوان")}</strong><span class="muted">{t("من الصورة نفسها، على جهازك")}</span></span></li>
    <li><span class="n" aria-hidden="true">2</span><span class="step"><strong>{t("أدوار قابلة للتعديل")}</strong><span class="muted">{t("خلفية ونص وأساسي وحالات، ولكل منها سبب")}</span></span></li>
    <li><span class="n" aria-hidden="true">3</span><span class="step"><strong>{t("فحص وإصلاح ثم تصدير")}</strong><span class="muted">{t("WCAG وAPCA، ثم CSS أو Tokens أو Tailwind")}</span></span></li>
  </ol>
</section>

{#if themes.length}
  <section class="glass saved" aria-labelledby="forge-saved-title">
    <h2 id="forge-saved-title">{t("سماتك")}</h2>
    <ul class="themes">
      {#each themes as d (d.id)}
        {@const h = health(d)}
        <li>
          <button class="theme" onclick={() => onopen(d.id)}>
            <!-- Both modes at a glance: each page with its text and its brand and status colors. -->
            <span class="thumb" aria-hidden="true" data-specimen>
              {#each MODES as mode}
                {@const r = d.modes[mode]}
                <span class="half" style:background={r?.background?.hex} style:color={r?.text?.hex} style:border-color={r?.border?.hex}>
                  <span class="aa">Aa</span>
                  <span class="dots">{#each DOTS as role}<i style:background={r?.[role]?.hex}></i>{/each}</span>
                </span>
              {/each}
            </span>
            <span class="name" dir="auto">{d.name}</span>
            <span class="muted small meta"><bdi>{d.source.label}</bdi> · {day(d.updatedAt)}</span>
            <span class="small health" class:fail={h.failing > 0}>
              <Icon name={h.failing ? "alert-triangle" : "circle-check"} size={14} />
              {h.failing ? t("{0} من الأزواج أقل من المطلوب", h.failing) : t("كل الأزواج تحقق التباين")}
            </span>
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .start {
    padding: 20px;
    display: grid;
    gap: 16px;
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
  h2 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }
  .target h2 {
    font-size: var(--text-heading);
  }
  .lead {
    margin: 0;
    max-width: 52ch;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .center {
    justify-content: center;
    margin-top: 8px;
  }
  .reuse span {
    max-width: 40ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .busy [role="status"] {
    color: var(--muted);
    font-size: var(--text-label);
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
  .privacy {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin: 8px 0 0;
  }
  .small {
    font-size: var(--text-label);
  }
  .steps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 12px;
  }
  .steps li {
    display: flex;
    gap: 10px;
    align-items: flex-start;
  }
  .n {
    display: grid;
    place-items: center;
    flex: none;
    width: 26px;
    height: 26px;
    border-radius: 999px;
    background: var(--tint-strong);
    font-size: var(--text-label);
    font-weight: 600;
  }
  .step {
    display: grid;
    gap: 2px;
    font-size: var(--text-label);
  }
  .step strong {
    font-weight: 600;
    font-size: var(--text-body);
  }
  .saved {
    padding: 20px;
    display: grid;
    gap: 12px;
  }
  .themes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 12px;
  }
  .theme {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    gap: 6px;
    padding: 12px;
    border-radius: var(--radius-card);
    border: 1px solid var(--line);
    background: var(--tint);
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .theme:hover {
      background: var(--tint-strong);
    }
  }
  .thumb {
    display: grid;
    grid-template-columns: 1fr 1fr;
    height: 52px;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .half {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding-inline: 10px;
    border: 0 solid;
  }
  .half + .half {
    border-inline-start-width: 1px;
  }
  .aa {
    font-size: 17px;
    font-weight: 700;
    line-height: 1;
  }
  .dots {
    display: flex;
    gap: 3px;
  }
  .dots i {
    width: 10px;
    height: 10px;
    border-radius: 999px;
  }
  .name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .health {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
  }
  .health.fail {
    color: var(--danger);
  }
</style>
