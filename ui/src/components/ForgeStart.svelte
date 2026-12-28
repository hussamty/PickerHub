<script lang="ts">
  // Theme Forge's first screen: one obvious way in (an image), and the themes already made.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import type { ImageResult, ThemeDocument } from "../lib/types";
  import { choosePalette, openRoles, anchorOf } from "../lib/actions";
  import Dock from "./Dock.svelte";
  import ForgeSteps from "./ForgeSteps.svelte";
  import Icon from "./Icon.svelte";
  import ThemeCard from "./ThemeCard.svelte";
  import coast from "../assets/forge-coast.svg";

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

  let query = $state("");
  /** A theme from a palette's colors, without a picture. */
  async function byPalette(e: MouseEvent) {
    const id = await choosePalette("من لوحة", anchorOf(e), "", false);
    const p = app.ws!.palettes.find((x) => x.id === id);
    if (p) await openRoles(p);
  }
  const matches = $derived(themes.filter((d) => [d.name, d.source.label, ...d.primitives.map((p) => p.hex)]
    .some((s) => s.toLowerCase().includes(query.toLowerCase().trim()))).sort((a, b) => b.updatedAt.localeCompare(a.updatedAt)));
</script>

{#snippet sample()}
  <button class="example" disabled={busy} onclick={onexample}>
    <span class="print">
      <img src={coast} alt="" />
      <span class="strip" aria-hidden="true">
        {#each ["#122F45","#196579","#48AFA6","#FFDCAC","#FFB476","#F26344","#CE5553"] as hex}
          <i style:background={hex}></i>
        {/each}
      </span>
    </span>
    <span class="try"><Icon name="wand" size={16} />{t("تجربة مثال")}</span>
  </button>
{/snippet}
{#snippet reading()}
  <span class="progress" aria-hidden="true"></span>
  <span role="status">{t("جارٍ استخراج الألوان…")}</span>
  <button class="pill" onclick={oncancel}>{t("إلغاء")}</button>
{/snippet}
{#snippet notes()}
  <span class="muted small"><Icon name="lock" size={15} />{t("تُعالج الصورة على جهازك ولا تُحفظ في المكتبة.")}</span>
  {#if analysis && !busy}
    <button class="pill reuse" onclick={onanalysis}><Icon name="photo" size={16} /><span>{t("استخدام ألوان الصورة «{0}»", analysis.name)}</span></button>
  {/if}
{/snippet}

{#snippet saved()}
  <section class="saved" aria-labelledby="forge-saved-title">
    <header>
      <h2 id="forge-saved-title">{t("مظاهرك المحفوظة")} <span class="muted">{themes.length}</span></h2>
      {#if themes.length > 3}
        <input type="search" class="field" bind:value={query} placeholder={t("ابحث بالاسم أو HEX")} aria-label={t("ابحث بالاسم أو HEX")} />
      {/if}
    </header>
    <ul class="themes">
      {#each matches as d (d.id)}
        <li>
          <ThemeCard theme={d} disabled={busy} onclick={() => onopen(d.id)} />
        </li>
      {/each}
    </ul>
    {#if !matches.length}<p role="status">{t("لا يوجد مظهر بهذا الاسم.")}</p>{/if}
  </section>
{/snippet}

{#if app.compact}
  {#if !themes.length || busy}<ForgeSteps />{/if}
  {#if busy}<div class="actions wait">{@render reading()}</div>{/if}
  {#if themes.length}{@render saved()}{/if}
  <section class="glass intro" aria-labelledby="forge-start-title">
    {@render sample()}
    <h2 id="forge-start-title" tabindex="-1">{t("مظهر من صورة")}</h2>
    <p>{t("احصل منها على ألوان كاملة لواجهة فاتحة وأخرى داكنة، ثم تأكد من وضوحها وصدّرها.")}</p>
    {@render notes()}
  </section>
  <Dock
    before={{ icon: "palette", label: t("من لوحة"), run: byPalette, disabled: busy, menu: true }}
    main={{ icon: "photo", label: t("اختيار صورة"), run: onchoose, disabled: busy }}
  />
{:else}
<section class="glass start" aria-labelledby="forge-start-title">
  <div class="target">
    <div class="prompt">
      <h2 id="forge-start-title" tabindex="-1">{t("أفلت صورة هنا")}</h2>
      <p>{t("احصل منها على ألوان كاملة لواجهة فاتحة وأخرى داكنة، ثم تأكد من وضوحها وصدّرها.")}</p>
      <div class="actions">
        {#if busy}
          {@render reading()}
        {:else}
          <button class="pill pill-accent choose" onclick={onchoose}><Icon name="upload" size={17} />{t("اختيار صورة")}</button>
          <button class="pill" onclick={onpaste}><Icon name="copy" size={16} />{t("لصق صورة")}<kbd>{app.platform === "macos" ? "⌘V" : "Ctrl+V"}</kbd></button>
        {/if}
      </div>
      <span class="muted small">{t("PNG أو JPG أو WEBP، حتى 32 ميغابايت")}</span>
    </div>
    {@render sample()}
  </div>
  <footer>
    {@render notes()}
  </footer>
</section>

{#if themes.length}{@render saved()}{/if}
{/if}

<style>
  .start { container-type: inline-size; padding: 12px; }
  .target {
    display: grid;
    grid-template-columns: 1.2fr 1fr;
    gap: 20px;
    align-items: center;
    padding: 36px 5%;
    border-radius: 16px;
    border: 1.5px dashed var(--glass-control-line);
    background: var(--tint);
    position: relative;
    isolation: isolate;
  }
  .prompt { display: grid; gap: 10px; justify-items: start; }
  h2 { font-size: var(--text-heading); font-weight: 650; }
  .prompt h2 { font-size: var(--text-display); font-weight: 700; }
  p { color: var(--muted); max-width: 42ch; line-height: 1.65; }
  .small { font-size: var(--text-label); }
  .actions, footer, footer > span, header, .try { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .progress { width: 60px; height: 5px; border-radius: 5px; overflow: hidden; background: var(--tint-strong); }
  .progress::after { content: ""; display: block; width: 45%; height: 100%; background: var(--ink); animation: read 850ms alternate infinite var(--ease-out); }
  @keyframes read { to { margin-inline-start: 55%; } }
  .actions { margin-top: 12px; }
  .choose::before { content: ""; position: absolute; inset: 0; }

  .actions .choose { position: static; isolation: auto; }
  .actions .choose:active { transform: none; }
  .target:has(.choose:hover) { border-color: var(--ink); }
  footer, header { justify-content: space-between; }
  footer { padding: 14px 12px 2px; min-height: 38px; }
  .reuse span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .reuse { max-width: 100%; }
  .example {
    position: relative;
    justify-self: center;
    display: grid;
    justify-items: center;
    gap: 22px;
    width: min(82%, 286px);
    border-radius: 16px;
    cursor: pointer;
    font-size: var(--text-control);
    font-weight: 600;
  }
  .example:disabled { cursor: default; }
  .print, .example::before {
    border-radius: 14px;
    transform: rotate(5deg);
    background: #fff;
    padding: 7px;
    box-shadow: 0 12px 28px rgb(0 0 0 / 20%), 0 2px 4px rgb(0 0 0 / 12%);
    transition: transform var(--dur-enter) var(--ease-out);
  }
  .example::before { content: ""; position: absolute; inset: 0 2% 20%; transform: rotate(-8deg); background: #196579; border: 6px solid #fff; }
  .example:is(:hover,:focus-visible):enabled .print { transform: rotate(0) translateY(-4px); }
  .example:is(:hover,:focus-visible):enabled::before { transform: rotate(-12deg); }
  .print img { border-radius: 8px 8px 0 0; }
  .strip { display: flex; height: 14px; }
  .print .strip { height: 24px; border-radius: 0 0 8px 8px; overflow: hidden; }
  .strip i { flex: 1; }
  .saved { display: grid; gap: 14px; margin-block-start: 4px; }
  h2 span { font-size: var(--text-lead); margin-inline-start: 6px; }
  .field { max-width: 250px; min-height: 38px; }
  .themes { display: grid; gap: 16px; grid-template-columns: repeat(auto-fill, minmax(min(100%, 254px),1fr)); }
  .intro { display: grid; justify-items: center; gap: 10px; padding: 26px 20px 20px; text-align: center; }
  .intro h2 { font-size: var(--text-heading); }
  .intro .example { width: 148px; margin-bottom: 6px; gap: 14px; }
  .intro .small { display: inline-flex; align-items: center; gap: 6px; }
  .wait { margin: 0; }
  :global(:root.compact) .themes { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; }
  @container (max-width: 730px) {
    .target { grid-template-columns: 1.65fr 1fr; padding: 26px 20px; }
    .example { width: 92%; }
  }
  @container (max-width: 520px) {
    .target { grid-template-columns: 1fr; }
    .example { width: 180px; }
  }
</style>
