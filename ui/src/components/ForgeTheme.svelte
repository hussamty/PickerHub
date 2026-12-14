<script lang="ts">
  // One theme: its name, the image's colors and its health in one header, then the live preview and
  // the inspector (roles, contrast, changes) side by side. The inspector stays in view while the
  // preview scrolls beside it, with its tabs always at its top. Every change goes to Rust as an
  // operation and comes back as the whole theme, so what is shown is always what is saved.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { forge, PANELS, refocus } from "../lib/forge.svelte";
  import { MODES, MODE_NAMES, health } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Choice from "./Choice.svelte";
  import Select from "./Select.svelte";
  import ForgePreview from "./ForgePreview.svelte";
  import ForgeRoles from "./ForgeRoles.svelte";
  import ForgeContrast from "./ForgeContrast.svelte";
  import ForgeChanges from "./ForgeChanges.svelte";
  import ForgeExport from "./ForgeExport.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  let exporting = $state(false);
  let body = $state<HTMLElement>();
  const themes = $derived(app.ws?.themes ?? []);
  const roles = $derived(theme.modes[forge.mode] ?? {});
  const failing = $derived(health(theme).failing);
  const panels = $derived(PANELS.map((p, i) => (i === 1 && failing ? t("{0} ({1})", t(p), failing) : t(p))));

  // Another panel starts at its top, not wherever the last one was scrolled to.
  $effect(() => {
    void forge.panel;
    if (body) body.scrollTop = 0;
  });

  async function rename() {
    const name = (await app.prompt("اسم السمة", theme.name, "اسم السمة"))?.trim();
    if (name && name !== theme.name) await app.edit([{ op: "renameTheme", id: theme.id, name }], "أُعيدت تسمية السمة");
  }
  async function remove() {
    if (!(await app.confirm("حذف السمة؟", "يمكنك استعادتها بزر التراجع.", true))) return;
    const id = theme.id;
    if (await app.edit([{ op: "deleteTheme", id }], "حُذفت السمة")) if (forge.themeId === id) toStart();
  }
  /** Back to the start screen, with focus on its first step rather than lost with this view. */
  function toStart() {
    forge.themeId = "";
    refocus("#forge-start-title");
  }
  async function toPalette(mode: string) {
    const count = app.ws?.palettes.length ?? 0;
    if (await app.edit([{ op: "themeToPalette", id: theme.id, mode }])) {
      const made = app.ws?.palettes.at(-1);
      if (made && (app.ws?.palettes.length ?? 0) > count) app.paletteId = made.id;
      app.toast("حُفظ الوضع {0} لوحةً في مكتبتك", undefined, [t(MODE_NAMES[mode])]);
    }
  }
  async function more(e: MouseEvent) {
    const anchor = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const i = await app.choose(
      theme.name,
      ["حفظ الوضع الفاتح كلوحة", "حفظ الوضع الداكن كلوحة", "إعادة تسمية السمة", { label: "حذف السمة", danger: true }],
      anchor,
    );
    if (i === 0) toPalette("light");
    if (i === 1) toPalette("dark");
    if (i === 2) rename();
    if (i === 3) remove();
  }
  /** A mode's health opens its contrast: that mode in the preview, and the matrix. */
  function showMode(mode: string) {
    forge.mode = mode === "dark" ? "dark" : "light";
    forge.panel = 1;
  }
</script>

<section class="glass theme-bar" aria-label={t("السمة")}>
  <div class="top">
    <div class="identity">
      <div class="name-row">
        <h2 id="forge-theme-title" tabindex="-1" dir="auto">{theme.name}</h2>
        <button class="round small" onclick={rename} title={t("إعادة تسمية السمة")} aria-label={t("إعادة تسمية السمة")}><Icon name="pencil" size={15} /></button>
      </div>
      <p class="muted small source">
        {#if theme.source.label}<bdi>{theme.source.label}</bdi><span class="sep" aria-hidden="true">·</span>{/if}
        {#if theme.source.width}<span class="code">{theme.source.width} × {theme.source.height}</span><span class="sep" aria-hidden="true">·</span>{/if}
        <span>{t("ألوان الصورة: {0}", theme.primitives.length)}</span>
      </p>
    </div>
    <div class="health" role="group" aria-label={t("التباين في كل وضع")}>
      {#each MODES as mode}
        {@const h = health(theme, mode)}
        <button class="badge" class:fail={h.failing > 0} onclick={() => showMode(mode)} title={t("عرض التباين في الوضع {0}", t(MODE_NAMES[mode]))}>
          <Icon name={h.failing ? "alert-triangle" : "circle-check"} size={15} />
          <span>{t(MODE_NAMES[mode])}</span>
          <span class="code">{h.total - h.failing}/{h.total}</span>
          <span class="sr">{h.failing ? t("{0} من الأزواج أقل من المطلوب", h.failing) : t("كل الأزواج تحقق التباين")}</span>
        </button>
      {/each}
    </div>
    <div class="actions">
      {#if themes.length > 1}
        <Select options={themes.map((d) => d.name)} raw value={themes.findIndex((d) => d.id === theme.id)} onchange={(i) => (forge.themeId = themes[i].id)} label="السمات" width={170} />
      {/if}
      <button class="pill" onclick={toStart}><Icon name="plus" size={16} />{t("سمة جديدة")}</button>
      <button class="pill pill-accent" onclick={() => (exporting = true)}><Icon name="download" size={16} />{t("تصدير")}</button>
      <button class="round" onclick={more} title={t("خيارات السمة")} aria-label={t("خيارات السمة")}><Icon name="dots" size={17} /></button>
    </div>
  </div>
  <div class="bottom">
    <div class="palette" role="group" aria-labelledby="forge-palette-title" aria-describedby="forge-palette-note">
      <h3 id="forge-palette-title" class="eyebrow">{t("ألوان صورتك")}</h3>
      <ul class="primitives">
        {#each theme.primitives as p (p.id)}
          <li>
            <button class="primitive" onclick={() => app.copy(p.hex)} title="{p.hex} · {Math.round(p.percent)}%" aria-label={t("نسخ {0}، {1}٪ من الصورة", p.hex, Math.round(p.percent))}>
              <span class="chip" style:background={p.hex}></span>
              <span class="code">{p.hex}</span>
            </button>
          </li>
        {/each}
      </ul>
      <p class="muted small note" id="forge-palette-note">{t("ألوانك كما هي، لا يغيّرها شيء. الأدوار تُبنى منها.")}</p>
    </div>
  </div>
</section>

<div class="frame"><div class="workspace">
  <div class="stage">
    <div class="stage-head glass-surface glass-thick glass-live">
      <Choice options={["فاتح", "داكن"]} value={forge.mode === "dark" ? 1 : 0} onchange={(i) => (forge.mode = MODES[i])} label="الوضع" />
      <span class="muted small">{t("معاينة حية على واجهة نموذجية")}</span>
    </div>
    <ForgePreview {roles} mode={forge.mode} spot={forge.spot} />
  </div>
  <aside class="glass inspector" aria-label={t("فاحص السمة")}>
    <div class="inspector-head">
      <Choice options={panels} raw value={forge.panel} onchange={(i) => (forge.panel = i)} label="فاحص السمة" />
    </div>
    <div class="inspector-body scroll" bind:this={body}>
      {#if forge.panel === 0}
        <ForgeRoles {theme} />
      {:else if forge.panel === 1}
        <ForgeContrast {theme} />
      {:else}
        <ForgeChanges {theme} />
      {/if}
    </div>
  </aside>
</div></div>

{#if exporting}<ForgeExport {theme} onclose={() => (exporting = false)} />{/if}

<style>
  .theme-bar {
    padding-block: 14px;
    padding-inline: 20px 16px;
    display: grid;
    gap: 12px;
  }
  .top,
  .bottom {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 20px;
  }
  .bottom {
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  .identity {
    flex: 1 1 220px;
    min-width: 0;
    display: grid;
    gap: 2px;
  }
  .name-row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  h2 {
    margin: 0;
    font-size: var(--text-heading);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .round.small {
    width: var(--control-height-small);
    height: var(--control-height-small);
  }
  p {
    margin: 0;
  }
  .small {
    font-size: var(--text-label);
  }
  .source {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sep {
    margin-inline: 6px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .palette {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
  }
  /* Said where the colors are: nothing in the theme ever changes them. */
  .note {
    margin: 0;
    margin-inline-start: auto;
  }
  .primitives {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .primitive {
    all: unset;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    padding-block: 0;
    padding-inline: 4px 10px;
    border-radius: 999px;
    border: 1px solid var(--line);
    font-size: var(--text-caption);
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .primitive:hover {
      background: var(--tint);
    }
  }
  .chip {
    width: 22px;
    height: 22px;
    border-radius: 999px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .health {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .badge {
    all: unset;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 32px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid var(--glass-control-line);
    font-size: var(--text-label);
    font-weight: 500;
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .badge:hover {
      background: var(--tint);
    }
  }
  /* A mode below target says so three ways: the alert icon, the words read out, and a thicker
     border in the danger color. */
  .badge.fail {
    border: 2px solid var(--danger);
    padding-inline: 11px;
  }
  .badge.fail :global(.icon) {
    color: var(--danger);
  }
  .frame {
    container-type: inline-size;
  }
  .workspace {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(340px, 420px);
    gap: 18px;
    align-items: start;
  }
  .stage {
    display: grid;
    gap: 10px;
    min-width: 0;
  }
  /* The mode stays in reach while the preview scrolls beneath it. */
  .stage-head {
    position: sticky;
    top: 12px;
    z-index: 2;
    justify-self: start;
    max-width: 100%;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding-block: 4px;
    padding-inline: 4px 16px;
    border: 1px solid var(--glass-rim);
    border-radius: 999px;
  }
  /* The inspector stays beside the preview: it fits the window, its tabs stay at its top, and its
     panel scrolls on its own. It fits between the title bar (64 pixels), its own 12 pixels of air
     and the page's 40-pixel bottom padding, so the end of the page never pushes it up under the
     title bar. */
  .inspector {
    position: sticky;
    top: 12px;
    max-height: calc(100vh - 64px - 12px - 40px);
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
  }
  .inspector-head {
    flex: none;
    padding: 14px 14px 12px;
    border-bottom: 1px solid var(--line);
  }
  .inspector-body {
    flex: 1;
    min-height: 0;
    padding: 14px;
    display: grid;
    align-content: start;
    gap: 14px;
  }
  @container (max-width: 820px) {
    .workspace {
      grid-template-columns: 1fr;
    }
    .inspector {
      position: relative;
      top: auto;
      max-height: none;
      overflow: visible;
    }
    .inspector-body {
      overflow: visible;
    }
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
