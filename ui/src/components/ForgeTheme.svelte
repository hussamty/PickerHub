<script lang="ts" module>
  let loading: Promise<typeof import("./ForgeStudio.svelte")> | undefined;
  /** One load for the whole session, however often the preview opens. */
  const loadStudio = () => (loading ??= import("./ForgeStudio.svelte"));
</script>

<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { forge, PANELS, refocus, reveal } from "../lib/forge.svelte";
  import { MODES, MODE_NAMES, fromPalette, health, ofSource, shareText } from "../lib/forge";
  import { projects } from "../lib/projects.svelte";
  import type { ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Choice from "./Choice.svelte";
  import Select from "./Select.svelte";
  import ForgeRoles from "./ForgeRoles.svelte";
  import ForgeContrast from "./ForgeContrast.svelte";
  import ForgeChanges from "./ForgeChanges.svelte";
  import ForgeFonts from "./ForgeFonts.svelte";
  import ForgeExport from "./ForgeExport.svelte";

  let { theme, onopen }: { theme: ThemeDocument; onopen: (id: string) => void } = $props();
  /** The interactive preview is the largest part of Theme Forge and nothing else needs it, so its
   *  code stays out of the app's start and loads once: fetched while the editor is open, ready by the
   *  time the preview is. */
  const studio = loadStudio();
  let exporting = $state(false);
  let body = $state<HTMLElement>();
  const themes = $derived(app.ws?.themes ?? []);
  let preview = $state(false);
  /** The palette whose roles these are. */
  const owner = $derived(app.ws?.palettes.find((p) => p.theme === theme.id));
  const failing = $derived(health(theme).failing);
  // A theme's fonts are chosen in Font Finder, which a phone doesn't have.
  const panels = $derived(PANELS.slice(0, app.phone ? 3 : 4).map((p, i) => (i === 1 && failing ? t("{0} ({1})", t(p), failing) : t(p))));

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
    const id = theme.id;
    if (await app.edit([{ op: "deleteTheme", id }], "حُذفت السمة {0}", { args: [theme.name] })) if (forge.themeId === id) toStart();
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
      ["حفظ الوضع الفاتح كلوحة", "حفظ الوضع الداكن كلوحة", { label: "المشروع…", hint: theme.collection }, "إعادة تسمية السمة", { label: "حذف السمة", danger: true }],
      anchor,
    );
    if (i === 0) toPalette("light");
    if (i === 1) toPalette("dark");
    if (i === 2) projects.choose("theme", theme.id, theme.name, theme.collection ?? "", anchor);
    if (i === 3) rename();
    if (i === 4) remove();
  }
  /** A role picked in the preview opens in the editor, in the mode it was seen in. */
  function editRole(role: string, mode: string) {
    preview = false;
    forge.panel = 0;
    forge.mode = mode === "dark" ? "dark" : "light";
    forge.role = role;
    refocus(`.roles [data-role="${role}"]`);
  }
  /** Open the contrast matrix at the first issue for this mode. */
  function showMode(mode: string) {
    forge.mode = mode === "dark" ? "dark" : "light";
    forge.pair = theme.findings.find((f) => f.mode === mode && !f.passes)?.pair ?? theme.findings.find((f) => f.mode === mode)?.pair ?? "";
    forge.details = true;
    forge.failingOnly = false;
    forge.panel = 1;
    preview = false;
    refocus(".matrix .cell[aria-expanded=true]");
    reveal();
  }
</script>

<section class="theme-bar" aria-label={t("السمة")}>
  <div class="top">
    <button class="round" onclick={toStart} title={t("سماتك")} aria-label={t("سماتك")}><Icon name="chevron-left" class="flip-rtl" /></button>
    <div class="identity">
      <h2 id="forge-theme-title" tabindex="-1" dir="auto" title={theme.name}>{theme.name}</h2>
      {#if owner}<button class="pill" onclick={() => { app.paletteId = owner.id; app.page = 1; }} title={t("هذه أدوار اللوحة {0}", owner.name)}><Icon name="palette" size={15} />{owner.name}</button>{/if}
      <button class="round small" onclick={rename} title={t("إعادة تسمية السمة")} aria-label={t("إعادة تسمية السمة")}><Icon name="pencil" size={15} /></button>
    </div>
    {#if themes.length > 1}
      <div class="switcher">
        <Select options={themes.map((d) => d.name)} raw value={themes.findIndex((d) => d.id === theme.id)} onchange={(i) => onopen(themes[i].id)} label="السمات" />
      </div>
    {/if}
    <button class="pill fresh" onclick={toStart}><Icon name="plus" size={16} />{t("سمة جديدة")}</button>
    <div class="view-switch">
      <Choice options={["تحرير", "معاينة تفاعلية"]} value={preview ? 1 : 0} onchange={(i) => (preview = i === 1)} label="طريقة العرض" />
    </div>
    <button class="pill pill-accent" onclick={() => (exporting = true)}><Icon name="download" size={16} />{t("تصدير")}</button>
    <button class="round more" onclick={more} title={t("خيارات السمة")} aria-label={t("خيارات السمة")}><Icon name="dots" size={17} /></button>
  </div>
  {#if !preview}
    <div class="palette">
      <div class="provenance">
        <h3 id="forge-palette-title">{ofSource(theme, t("ألوان صورتك"))}</h3>
        <p class="muted"><bdi>{theme.source.label}</bdi>{#if theme.source.width}{" "}<span class="code">{theme.source.width} × {theme.source.height}</span>{/if}</p>
      </div>
      <div class="primitives" role="group" aria-labelledby="forge-palette-title">
        {#each theme.primitives as p (p.id)}
          <button class="primitive on-swatch" onclick={() => app.copy(p.hex)} title={fromPalette(theme) ? p.hex : `${p.hex} · ${shareText(p.percent)}%`} aria-label={fromPalette(theme) ? t("نسخ {0}", p.hex) : t("نسخ {0}، {1}٪ من الصورة", p.hex, shareText(p.percent))}>
            <span class="chip" style:background={p.hex}></span>
            <span class="code">{p.hex}</span>
          </button>
        {/each}
      </div>
    </div>
  {/if}
</section>

<div class="workspace">
  {#if preview}
    {#await studio then { default: ForgeStudio }}
      <ForgeStudio {theme} onrole={editRole} oncontrast={showMode} />
    {/await}
  {:else}
    <section class="glass inspector" aria-label={t("فاحص السمة")}>
      <div class="inspector-head">
        <Choice options={panels} raw value={forge.panel} onchange={(i) => (forge.panel = i)} label="فاحص السمة" />
        {#if forge.panel !== 1}
          <div class="health" role="group" aria-label={t("التباين في كل وضع")}>
            {#each MODES as mode}
              {@const h = health(theme, mode)}
              <button class="badge" class:fail={h.failing > 0} onclick={() => showMode(mode)} title={t("عرض التباين في الوضع {0}", t(MODE_NAMES[mode]))}>
                <Icon name={h.failing ? "alert-triangle" : "circle-check"} size={15} />
                <span>{t(MODE_NAMES[mode])}</span>
                <span class="code">{h.total - h.failing}/{h.total}</span>
                <span class="sr-only">{h.failing ? t("{0} من الأزواج أقل من المطلوب", h.failing) : t("كل الأزواج تحقق التباين")}</span>
              </button>
            {/each}
          </div>
        {/if}
        <div class="stage-head">
          <Choice options={["فاتح", "داكن"]} value={forge.mode === "dark" ? 1 : 0} onchange={(i) => (forge.mode = MODES[i])} label="الوضع" />
        </div>
      </div>
      <div class="inspector-body" class:scroll={forge.panel !== 0} bind:this={body}>
        {#if forge.panel === 0}
          <ForgeRoles {theme} />
        {:else if forge.panel === 1}
          <ForgeContrast {theme} />
        {:else if forge.panel === 2}
          <ForgeChanges {theme} />
        {:else}
          <ForgeFonts {theme} />
        {/if}
      </div>
    </section>
  {/if}
</div>

{#if exporting}<ForgeExport {theme} onclose={() => (exporting = false)} />{/if}

<style>
  .theme-bar { display: grid; gap: 18px; container-type: inline-size; }
  .top, .identity, .palette, .health, .badge, .inspector-head { display: flex; align-items: center; gap: 10px; }
  .top, .inspector-head { flex-wrap: wrap; }
  .identity { flex: 1 1 130px; min-width: 0; }
  .round { flex: none; }
  .round.small { width: 32px; height: 32px; }
  h2, .provenance p { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  h2 { font-weight: 650; font-size: var(--text-feature); }
  .switcher, .switcher :global(.select) { width: 144px; }
  .theme-bar { position: relative; z-index: 1; }
  .palette { gap: 20px; }
  .provenance { flex: 0 1 190px; min-width: 100px; }
  .provenance p { font-size: var(--text-caption); }
  h3 { font-weight: 600; }
  .primitives { flex: 1 1 0; display: flex; gap: 4px; }
  .primitive { cursor: pointer; flex: 1; display: grid; justify-items: center; gap: 4px; font-size: var(--text-caption); border-radius: 8px; }
  .chip { width: 100%; height: 38px; border-radius: 5px; box-shadow: inset 0 0 0 1px var(--line); transition: transform var(--dur-hover) var(--ease-out); }
  .primitive:first-child .chip { border-start-start-radius: 12px; border-end-start-radius: 12px; }
  .primitive:last-child .chip { border-start-end-radius: 12px; border-end-end-radius: 12px; }
  .primitive:hover .chip { transform: translateY(-3px); }
  .inspector { overflow: hidden; }
  .inspector-head { padding: 14px 20px; justify-content: space-between; border-bottom: 1px solid var(--line); }
  .inspector-body { container-type: inline-size; }
  .inspector-body.scroll { padding: 22px; max-height: max(276px, calc(100vh - 366px)); overscroll-behavior: auto; }
  .badge { cursor: pointer; padding: 8px; gap: 6px; font-size: var(--text-label); border-radius: 10px; }
  .badge:hover { background: var(--tint); }
  .badge.fail :global(.icon) { color: var(--danger); }
  @container (max-width: 760px) {
    .palette { display: grid; gap: 8px; }
    .provenance { display: flex; align-items: baseline; gap: 12px; }
    .top { gap: 8px; }
  }
  @container (max-width: 585px) {
    .primitives { flex-wrap: wrap; }
    .primitive { min-width: 58px; }
    /* The name and its menu, then what is done with the theme. The way back is also the way to a new one. */
    .fresh { display: none; }
    .identity { flex-basis: calc(100% - 120px); }
    .view-switch, .switcher, .pill-accent { order: 1; }
    .switcher { flex: 1 1 100%; }
    .switcher :global(.select) { width: 100%; }
  }
</style>
