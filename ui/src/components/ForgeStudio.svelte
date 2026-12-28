<script lang="ts">
  // The interactive preview: sample screens painted only with the theme's roles, in one mode or both
  // side by side, at a desktop, tablet or phone width, in either language, as people with a color
  // vision deficiency may see them, and with an inspector that names the roles under the pointer and
  // the contrast Rust measured for them. A legend rings each role where it is used, and opens it in
  // the editor. Nothing here edits the theme: Rust works out the simulated colors (src/vision.rs)
  // and every contrast; the samples' state stays in memory and goes when the preview closes.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { forge } from "../lib/forge.svelte";
  import { MODES, MODE_NAMES, ROLES, SCENES, Ticket, VISIONS, WIDTHS, WIDTH_NAMES, health, newSample, roleName, seenAs } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Choice from "./Choice.svelte";
  import Options from "./Options.svelte";
  import Select from "./Select.svelte";
  import Sheet from "./Sheet.svelte";
  import Toggle from "./Toggle.svelte";
  import ForgePreview from "./ForgePreview.svelte";

  let { theme, onrole, oncontrast }: {
    theme: ThemeDocument;
    /** Opens a role in the editor, in a mode. */
    onrole: (role: string, mode: string) => void;
    /** Opens the contrast matrix at a mode's first pair below target. */
    oncontrast: (mode: string) => void;
  } = $props();

  const view = forge.view;
  const modes = $derived(view.compare ? [...MODES] : [forge.mode]);
  const language = $derived(view.language || app.language);
  const width = $derived(WIDTHS[view.width] ?? 0);
  let inspect = $state(false);
  /** In a narrow window: what is changed less often, in a sheet; marked on its button while it changes the view. */
  let arranging = $state(false);
  const arranged = $derived(inspect || view.vision > 0 || (!!view.language && view.language !== app.language));
  /** The role ringed in the samples: under the pointer or focus in the legend or the inspector. */
  let spot = $state("");
  // One interaction drives both panes. Nothing here is written to the library.
  let sample = $state(newSample());
  let screens: HTMLElement[] = $state([]);
  let paneWidths: number[] = $state([]);

  // ---------- Color-vision simulation ----------
  /** Rust's simulations of each color the samples paint, by HEX: the roles of both modes and the
   *  picture's colors, asked for once each. */
  let seen = $state<Record<string, string[]>>({});
  const hexes = $derived([
    ...new Set([...MODES.flatMap((m) => ROLES.map((r) => theme.modes[m]?.[r]?.hex ?? "")), ...theme.primitives.map((p) => p.hex)].filter(Boolean)),
  ]);
  const asked = new Ticket();
  $effect(() => {
    if (!view.vision) return;
    const missing = hexes.filter((h) => !seen[h]);
    if (!missing.length) return;
    const ticket = asked.next();
    ipc
      .visions(missing)
      .then((rows) => {
        if (asked.current(ticket)) seen = { ...seen, ...Object.fromEntries(missing.map((h, i) => [h, rows[i]])) };
      })
      .catch((e) => app.fail(e));
  });
  const see = (hex: string) => (view.vision ? (seen[hex]?.[view.vision - 1] ?? hex) : hex);
  const shown = (mode: string) => (view.vision ? seenAs(theme.modes[mode] ?? {}, see) : (theme.modes[mode] ?? {}));
  const colors = $derived(theme.primitives.map((p) => see(p.hex)));

  // ---------- The roles on screen ----------
  /** The roles the current screen paints, in Rust's order, kept up to date as the samples change. */
  let present = $state<string[]>([]);
  let views = $state<HTMLElement>();
  $effect(() => {
    const root = views;
    if (!root) return;
    let frame = 0;
    const read = () => {
      frame = 0;
      const found = new Set<string>();
      for (const el of root.querySelectorAll<HTMLElement>("[data-uses]")) for (const r of el.dataset.uses!.split(" ")) found.add(r);
      const next = ROLES.filter((r) => found.has(r));
      if (next.join() !== present.join()) present = next;
    };
    const watch = new MutationObserver(() => (frame ||= requestAnimationFrame(read)));
    watch.observe(root, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-uses"] });
    read();
    return () => {
      watch.disconnect();
      cancelAnimationFrame(frame);
    };
  });
  /** The roles that sit on top in a pair below target, per mode: marked in the legend, as in the roles list. */
  const failing = $derived(Object.fromEntries(MODES.map((m) => [m, new Set(theme.findings.filter((f) => f.mode === m && !f.passes).map((f) => f.foreground))])));

  // ---------- Compare: both panes scroll together ----------
  let syncing = false;
  function synced(e: Event) {
    const from = e.target as HTMLElement;
    if (!view.compare || syncing || !from.classList?.contains("screen")) return;
    syncing = true;
    for (const s of screens) if (s && s !== from) s.scrollTop = from.scrollTop;
    requestAnimationFrame(() => (syncing = false));
  }

  // A message at the foot of a sample leaves after a few seconds.
  $effect(() => {
    const message = sample.toast;
    if (!message) return;
    const timer = setTimeout(() => {
      if (sample.toast === message) sample.toast = "";
    }, 5000);
    return () => clearTimeout(timer);
  });
  function stageKey(e: KeyboardEvent) {
    // Escape leaves the inspector once nothing in it is pinned (a pinned card takes Escape first).
    if (e.key === "Escape" && inspect && !e.defaultPrevented) {
      inspect = false;
      spot = "";
    }
  }
  const modeName = (mode: string) => t(MODE_NAMES[mode]);
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="studio" class:glass={!app.compact} aria-label={t("معاينة على واجهة")} onkeydown={stageKey}>
  {#if app.compact}
    <div class="brief">
      <Select options={SCENES} value={view.scene} onchange={(i) => (view.scene = i)} label="شاشة المعاينة" grow />
      <button class="round" class:on={arranged} onclick={() => (arranging = true)} aria-haspopup="dialog" title={t("خيارات المعاينة")} aria-label={t("خيارات المعاينة")}><Icon name="adjustments" size={18} /></button>
    </div>
    <Choice wide options={["فاتح", "داكن", "مقارنة"]} value={view.compare ? 2 : MODES.indexOf(forge.mode)}
      onchange={(i) => { view.compare = i === 2; if (!view.compare) forge.mode = MODES[i]; }} label="فاتح أو داكن" />
    {#if arranging}
      <Sheet title={t("خيارات المعاينة")} onclose={() => (arranging = false)} width={420}>
        <Toggle label="معرفة لون كل جزء" hint="المس أي جزء من الشاشة لترى ألوانه ووضوحها." checked={inspect} onchange={(v) => { inspect = v; spot = ""; }} />
        <Options label="لغة المعاينة" options={["العربية", "الإنجليزية"]} value={language === "ar" ? 0 : 1} onchange={(i) => (view.language = i ? "en" : "ar")} />
        <Options label="محاكاة عمى الألوان" options={VISIONS} value={view.vision} onchange={(i) => (view.vision = i)} />
      </Sheet>
    {/if}
  {:else}
  <div class="head">
    <Choice options={SCENES} value={view.scene} onchange={(i) => (view.scene = i)} label="شاشة المعاينة" />
    <div class="modes">
      <Choice options={["فاتح", "داكن", "مقارنة"]} value={view.compare ? 2 : MODES.indexOf(forge.mode)}
        onchange={(i) => { view.compare = i === 2; if (!view.compare) forge.mode = MODES[i]; }} label="فاتح أو داكن" />
    </div>
  </div>

  <div class="tools" role="toolbar" aria-label={t("أدوات المعاينة")}>
    <button class="pill inspect" aria-pressed={inspect} onclick={() => { inspect = !inspect; spot = ""; }} title={t("أشر إلى أي جزء لترى ألوانه ووضوحها")}>
      <Icon name="pointer" size={16} />{t("معرفة لون كل جزء")}
    </button>
    <Choice options={WIDTH_NAMES} value={view.width} onchange={(i) => (view.width = i)} label="مقاس الشاشة" />
    <span class="vision" class:on={view.vision > 0}>
      <Icon name="eye" size={16} />
      <Select options={VISIONS} value={view.vision} onchange={(i) => (view.vision = i)} label="محاكاة عمى الألوان" />
    </span>
    <Choice options={["العربية", "English"]} raw value={language === "ar" ? 0 : 1} onchange={(i) => (view.language = i ? "en" : "ar")} label="لغة المعاينة" />
    {#if !view.compare}{@render facts(forge.mode, 0)}{/if}
  </div>
  {/if}

  <div class="notes" aria-live="polite">
    {#if inspect}<p><Icon name="pointer" size={15} />{t(app.phone ? "المس أي جزء من الشاشة لترى ألوانه ووضوحها." : "أشر إلى أي جزء لترى ألوانه ووضوحها، وانقر لتثبيت البطاقة. اضغط Esc للإنهاء.")}</p>{/if}
    {#if view.vision}<p><Icon name="eye" size={15} />{t("محاكاة عمى الألوان تقريبية، ونتائج التباين محسوبة على الألوان الأصلية.")}</p>{/if}
    {#if !inspect && !view.vision}<p>{t("اضغط على أي عنصر لتجرّبه. البيانات تجريبية ولا تُحفظ.")}</p>{/if}
  </div>

  <div class="body" class:compare={view.compare} class:noted={inspect && view.vision > 0}>
  <div class="views" class:compare={view.compare} bind:this={views} onscrollcapture={synced}>
    {#each modes as mode, i (mode)}
      <div class="pane" bind:clientWidth={paneWidths[i]}>
        {#if view.compare}
          <div class="pane-head">
            <h3>{modeName(mode)}</h3>
            {@render facts(mode, i)}
          </div>
        {/if}
        <ForgePreview
          {theme}
          {mode}
          roles={shown(mode)}
          {colors}
          scene={view.scene}
          {language}
          {width}
          {inspect}
          {spot}
          bind:sample
          bind:screen={screens[i]}
          {onrole}
          onspot={(role) => (spot = role)}
        />
      </div>
    {/each}
  </div>

  <div class="legend" role="group" aria-labelledby="forge-legend-title">
    <h3 class="legend-title" id="forge-legend-title">{t("الألوان في هذه الشاشة")}</h3>
    <div class="chips">
      {#each present as role (role)}
        {@const below = modes.some((m) => failing[m]?.has(role))}
        <button
          class="role"
          class:fail={below}
          onpointerenter={() => (spot = role)}
          onpointerleave={() => (spot = "")}
          onfocus={() => (spot = role)}
          onblur={() => (spot = "")}
          onclick={() => onrole(role, forge.mode)}
          title={t("تعديل {0}", t(roleName(role)))}
        >
          <span class="swatch" aria-hidden="true">{#each modes as m (m)}<i style:background={see(theme.modes[m]?.[role]?.hex ?? "")}></i>{/each}</span>
          {t(roleName(role))}
          {#if below}<Icon name="alert-triangle" size={14} /><span class="sr-only">{t("فيه لونان غير واضحين معاً")}</span>{/if}
        </button>
      {/each}
    </div>
  </div>
  </div>
</section>

<!-- A pane's width in pixels, and how many of its mode's pairs pass (opening the contrast matrix). -->
{#snippet facts(mode: string, i: number)}
  {@const h = health(theme, mode)}
  <span class="facts">
    <span class="code dims" title={t("عرض الشاشة بالبكسل")}>{Math.round(Math.min(width || Infinity, paneWidths[i] ?? 0))} px</span>
    <button class="health" class:fail={h.failing > 0} onclick={() => oncontrast(mode)} title={t("عرض التباين ({0})", modeName(mode))}>
      <Icon name={h.failing ? "alert-triangle" : "circle-check"} size={15} />
      <span class="code">{h.total - h.failing}/{h.total}</span>
      <span class="sr-only">{h.failing ? t("ألوان غير واضحة معاً: {0}", h.failing) : t("كل الألوان واضحة معاً")}</span>
    </button>
  </span>
{/snippet}

<style>
  .studio {
    --app-focus: var(--focus);
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
    padding: 12px 16px 14px;
  }
  :global(:root.compact) .studio {
    padding: 0;
  }
  .brief {
    display: flex;
    gap: 8px;
  }
  .brief .on {
    background: var(--color-brand);
    border-color: transparent;
    color: var(--color-brand-ink);
  }
  .head,
  .tools,
  .pane-head,
  .facts {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }
  .head {
    justify-content: space-between;
    margin-inline: -16px;
    padding: 0 16px 12px;
    border-block-end: 1px solid var(--line);
  }
  .tools {
    gap: 8px 10px;
  }
  .inspect[aria-pressed="true"] {
    background: var(--color-brand);
    color: var(--color-brand-ink);
    border-color: transparent;
    font-weight: 600;
  }
  .vision {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .vision :global(.select) {
    min-inline-size: 196px;
  }
  .vision.on :global(.trigger) {
    border-color: var(--ink);
    font-weight: 600;
  }
  .facts {
    gap: 4px;
    margin-inline-start: auto;
  }
  .dims {
    padding-inline: 6px;
    font-size: var(--text-caption);
    color: var(--muted);
  }
  .health {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-block-size: 32px;
    padding: 0 10px;
    border-radius: 999px;
    border: 0;
    background: none;
    color: var(--ink);
    font-size: var(--text-label);
    cursor: pointer;
  }
  .health:hover {
    background: var(--tint);
  }
  .health.fail :global(.icon) {
    color: var(--danger);
  }
  .notes {
    display: grid;
    gap: 4px;
  }
  .notes {
    margin-block: -4px -2px;
  }
  .notes p {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    color: var(--muted);
    font-size: var(--text-label);
  }
  /* The frames take the window's remaining height and scroll inside, so the tools above them stay
     in view at the default window size; the key of roles stands beside them. */
  .body {
    --frame-height: max(340px, calc(100vh - 410px));
    display: grid;
    grid-template-columns: minmax(0, 1fr) 190px;
    align-items: start;
    gap: 16px;
  }
  /* Both hints: a second line above the frames. */
  .body.noted {
    --frame-height: max(340px, calc(100vh - 436px));
  }
  .body.compare {
    --frame-height: max(320px, calc(100vh - 448px));
  }
  .body.compare.noted {
    --frame-height: max(320px, calc(100vh - 474px));
  }
  /* A phone's own screen, as tall as there is room for between the controls and the dock. */
  :global(:root.compact) .body {
    --frame-height: clamp(380px, calc(100vh - 400px), 640px);
  }
  .views {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }
  .pane {
    display: grid;
    gap: 6px;
    min-inline-size: 0;
  }
  .pane-head {
    gap: 8px;
  }
  .pane-head h3 {
    margin: 0;
    padding-inline-start: 4px;
    font-size: var(--text-control);
    font-weight: 600;
  }
  .legend {
    display: grid;
    align-content: start;
    gap: 8px;
    max-block-size: var(--frame-height);
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .compare .legend {
    max-block-size: calc(var(--frame-height) + 38px);
  }
  .legend-title {
    margin: 0;
    padding-inline: 8px;
    color: var(--muted);
    font-size: var(--text-label);
    font-weight: 500;
  }
  .chips {
    display: grid;
  }
  .role {
    display: flex;
    align-items: center;
    gap: 8px;
    min-block-size: max(28px, var(--hit));
    padding: 2px 8px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: none;
    color: var(--ink);
    font-size: var(--text-label);
    text-align: start;
    cursor: pointer;
    transition:
      background-color var(--dur-hover) var(--ease-out),
      border-color var(--dur-hover) var(--ease-out);
  }
  .role:hover {
    background: var(--tint);
  }
  .role.fail {
    border-style: dashed;
    border-color: var(--danger);
  }
  .role.fail :global(.icon) {
    margin-inline-start: auto;
    color: var(--danger);
  }
  .swatch {
    display: inline-flex;
    overflow: hidden;
    inline-size: 20px;
    block-size: 20px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .swatch i {
    flex: 1;
  }
  @container (min-width: 760px) {
    .views.compare {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  /* Narrow: the key goes under the frames, its roles side by side. */
  @container (max-width: 860px) {
    .body {
      grid-template-columns: minmax(0, 1fr);
    }
    .legend {
      max-block-size: none;
      overflow: visible;
    }
    .chips {
      display: flex;
      flex-wrap: wrap;
      gap: 6px;
    }
    .role {
      border-color: var(--line);
      border-radius: 999px;
      padding-inline: 6px 10px;
    }
  }
</style>
