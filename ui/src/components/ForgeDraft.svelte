<script lang="ts">
  // The image's colors before they become a theme: each one can be left out, and the theme named.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import type { Draft } from "../lib/forge.svelte";
  import { MAX_NAME, shareText } from "../lib/forge";
  import { fonts } from "../lib/fonts.svelte";
  import { FONT_PAGE } from "../lib/tools";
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
  let making = $state(false);
  async function make() {
    if (making || busy || !kept) return;
    making = true;
    try {
      await ongenerate();
    } finally {
      making = false;
    }
  }
</script>

<section class="glass draft" aria-labelledby="forge-draft-title">
  <div class="body">
    <figure>
      <div class="picture">
        <img src={draft.result.preview} alt={t("الصورة المختارة: {0}", draft.result.name)} />
        <div class="strip" aria-hidden="true">
          {#each draft.result.colors as c, i}
            <i style:background={c.hex} style:flex-grow={draft.kept[i] ? c.percent : 0}></i>
          {/each}
        </div>
      </div>
      <button class="pill" disabled={busy || making} onclick={onchoose}><Icon name="arrows-exchange" size={16} />{t("صورة أخرى")}</button>
      {#if draft.result.source}<button class="pill pill-quiet" disabled={busy || making} onclick={() => { fonts.pending = draft.result.source!; app.page = FONT_PAGE; }}><Icon name="typography" size={16} />{t("العثور على خطوط هذه الصورة")}</button>{/if}
      <figcaption class="muted"><bdi>{draft.result.name}</bdi><span class="code">{draft.result.width} × {draft.result.height}</span></figcaption>
    </figure>
    <div class="selection">
      <header>
        <h2 id="forge-draft-title" tabindex="-1">{t("ألوان الصورة")}</h2>
        <button class="pill pill-quiet" disabled={kept === draft.kept.length || making} onclick={() => draft.kept.fill(true)}>{t("اختيار الكل")}</button>
      </header>
      <p class="muted">{t("أوقف أي لون لا تريده في السمة. الأكبر مساحة أولاً.")}</p>
      <ul>
        {#each draft.result.colors as c, i (c.hex + i)}
          <li>
            <button class="color" class:off={!draft.kept[i]} disabled={making} aria-pressed={draft.kept[i]} onclick={() => (draft.kept[i] = !draft.kept[i])}>
              <span class="chip" style:background={c.hex}></span>
              <span class="label">
                <strong title={colorName(c)}>{colorName(c)}</strong>
                <span class="muted code">{c.hex}</span>
              </span>
              <span class="state" aria-hidden="true"><Icon name={draft.kept[i] ? "check" : "minus"} size={14} /></span>
              <span class="share">{#if draft.kept[i]}<span class="code">{shareText(c.percent)}%</span>{:else}{t("خارج السمة")}{/if}</span>
            </button>
          </li>
        {/each}
      </ul>
      {#if !kept}
        <p class="warn" role="alert"><Icon name="alert-triangle" size={15} />{t("اختر لوناً واحداً على الأقل لتوليد السمة.")}</p>
      {:else}
        <p aria-live="polite">{t("ستُبنى السمة من {0} من {1} ألوان", kept, draft.result.colors.length)}</p>
      {/if}
    </div>
  </div>
  <footer>
    <label>
      <span>{t("اسم السمة")}</span>
      <input class="field" dir="auto" maxlength={MAX_NAME} disabled={making} placeholder={t("سمة جديدة")} value={draft.name}
        oninput={(e) => (draft.name = e.currentTarget.value)} onkeydown={(e) => e.key === "Enter" && !e.isComposing && make()} />
    </label>
    {#if busy}
      <span role="status">{t("جارٍ استخراج الألوان…")}</span>
      <button class="pill" onclick={oncancel}>{t("إيقاف")}</button>
    {:else}
      <button class="pill pill-quiet" disabled={making} onclick={ondiscard}>{t("إلغاء")}</button>
      <button class="pill pill-accent" disabled={making || !kept} onclick={make}><Icon name="wand" size={16} />{t("توليد السمة")}</button>
    {/if}
  </footer>
</section>

<style>
  .draft { padding: 24px; container-type: inline-size; }
  .body { display: grid; grid-template-columns: minmax(0, 4fr) minmax(0, 6fr); gap: 32px; }
  h2 { font-size: var(--text-heading); font-weight: 650; }
  figure, .selection, .label, label { display: grid; align-content: start; min-width: 0; }
  figure { gap: 12px; }
  .picture { border-radius: 16px; overflow: hidden; background: var(--tint); }
  img { width: 100%; height: clamp(212px, 30cqw, 348px); object-fit: contain; }
  .strip { display: flex; height: 40px; }
  .strip i { flex-basis: 0; transition: flex-grow var(--dur-enter) var(--ease-out); }
  header, figcaption, footer, .warn { display: flex; gap: 10px; align-items: center; justify-content: space-between; }
  figcaption, p, .label .code { font-size: var(--text-label); }
  figcaption .code { flex: none; }
  bdi, strong { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  figure .pill { justify-self: start; order: 1; }
  ul { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: 10px; margin-block: 16px; }
  .color {
    width: 100%;
    min-height: 72px;
    border-radius: var(--radius-control);
    display: grid;
    grid-template-columns: 50px minmax(0,1fr) auto;
    grid-template-rows: auto auto;
    align-items: center;
    gap: 2px 12px;
    padding-block: 9px;
    padding-inline: 9px 12px;
    text-align: start;
    border: 1px solid var(--line);
    background: var(--tint);
    cursor: pointer;
    transition: background-color var(--dur-hover), border-color var(--dur-hover);
  }
  .color:hover { background: var(--tint-strong); border-color: var(--glass-control-line); }
  .label, .chip { grid-row: 1 / 3; }
  .label { gap: 3px; }
  strong { font-weight: 600; }
  .chip { height: 50px; border-radius: 10px; box-shadow: inset 0 0 0 1px var(--line); }
  .state { display: grid; place-items: center; background: var(--ink); color: var(--canvas); width: 22px; height: 22px; border-radius: 50%; justify-self: end; }
  .share { font-size: var(--text-caption); justify-self: end; }
  .off { border-style: dashed; background: transparent; }
  .off .chip { opacity: 0.4; }
  .off strong { text-decoration: line-through; }
  .off .state { color: var(--ink); background: var(--tint-strong); }
  .warn { color: var(--danger); justify-content: start; }
  footer { border-top: 1px solid var(--line); padding-top: 20px; margin-top: 20px; flex-wrap: wrap; justify-content: end; }
  label { display: flex; flex: 1 1 280px; align-items: center; gap: 12px; white-space: nowrap; margin-inline-end: auto; max-width: 480px; font-weight: 550; }
  input { min-width: 0; }
  @container (max-width: 870px) {
    .body { grid-template-columns: minmax(0,1fr) minmax(442px,1.8fr); gap: 18px; }
    .color { gap: 2px 8px; grid-template-columns: 38px minmax(0,1fr) auto; }
    .chip { height: 44px; }
    figcaption { flex-wrap: wrap; }
  }
  @container (max-width: 685px) {
    .body { grid-template-columns: minmax(0,1fr); }
    figure { grid-template-columns: minmax(0,1fr) auto; align-items: center; }
    .picture { grid-column: 1 / -1; }
    ul { grid-template-columns: repeat(auto-fit,minmax(min(100%, 204px),1fr)); }
  }
  @media (max-height: 725px) {
    .draft { padding: 14px 18px; }
    .color { min-height: 58px; padding-block: 5px; }
    .chip { height: 42px; }
    .label { gap: 0; }
    ul { margin-block: 8px; row-gap: 6px; }
    img { height: 204px; }
    figure { gap: 8px; }
    footer { margin-top: 12px; padding-top: 12px; }
  }
</style>
