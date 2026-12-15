<script lang="ts">
  // One pane of the interactive preview: a sample screen painted only with one mode's roles, in a
  // frame that scrolls on its own, and the inspector that names the roles of whatever part is under
  // the pointer or the keyboard, with the contrast Rust measured for it.
  //
  // Every colored part of a sample says which roles it paints (data-uses) and, when it fills itself,
  // which one (data-bg). The inspector reads those, the legend rings them, and nothing else is
  // needed: the samples stay plain markup.
  import { tick } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { LEVEL_NAMES, kebab, pairRoles, pairsHere, ratioText, roleName, themeVars, type SampleState } from "../lib/forge";
  import type { ThemeDocument, ThemeToken } from "../lib/types";
  import Icon from "./Icon.svelte";
  import ForgeSceneDashboard from "./ForgeSceneDashboard.svelte";
  import ForgeSceneSettings from "./ForgeSceneSettings.svelte";
  import ForgeSceneStore from "./ForgeSceneStore.svelte";
  import ForgeSceneReader from "./ForgeSceneReader.svelte";
  import ForgeSceneStates from "./ForgeSceneStates.svelte";

  let {
    theme,
    mode,
    roles,
    colors,
    scene,
    language,
    width,
    inspect,
    spot,
    sample = $bindable(),
    screen = $bindable(),
    onrole,
    onspot,
  }: {
    theme: ThemeDocument;
    mode: string;
    /** The roles as shown: the theme's own, or as a color-vision simulation sees them. */
    roles: Record<string, ThemeToken>;
    /** The image's colors as shown, in the theme's order. */
    colors: string[];
    scene: number;
    language: string;
    /** The frame's width in CSS pixels; 0 fills the stage. */
    width: number;
    inspect: boolean;
    spot: string;
    sample: SampleState;
    screen?: HTMLElement;
    onrole: (role: string, mode: string) => void;
    onspot: (role: string) => void;
  } = $props();

  const rtl = $derived(language === "ar");
  const real = $derived(theme.modes[mode] ?? {});

  // ---------- Inspector ----------
  /** The part being inspected: under the pointer, focused, or pinned by a click or Enter. */
  let target = $state<HTMLElement | null>(null);
  let pinned = $state(false);
  let box = $state({ x: 0, y: 0, w: 0, h: 0 });
  let content = $state<HTMLElement>();
  let card = $state<HTMLElement>();
  let cardWidth = $state(0);
  let cardHeight = $state(0);
  let contentWidth = $state(0);
  let scrollTop = $state(0);
  let viewHeight = $state(0);
  /** Where keyboard focus was when a part was pinned, to go back to. */
  let returnTo: HTMLElement | null = null;

  function partOf(node: EventTarget | null): HTMLElement | null {
    const part = node instanceof Element ? node.closest<HTMLElement>("[data-uses]") : null;
    return part && content?.contains(part) && !card?.contains(part) ? part : null;
  }
  function measure(part: HTMLElement) {
    if (!content) return;
    const r = part.getBoundingClientRect();
    const c = content.getBoundingClientRect();
    box = { x: r.left - c.left, y: r.top - c.top, w: r.width, h: r.height };
  }
  function show(part: HTMLElement | null) {
    if (part === target) return;
    target = part;
    if (part) measure(part);
  }
  function release(focusBack = false) {
    pinned = false;
    if (focusBack) returnTo?.focus({ preventScroll: true });
    returnTo = null;
  }
  // Off, or on another screen or language: nothing is inspected.
  $effect(() => {
    void scene;
    void language;
    if (!inspect) release();
    target = null;
  });
  // The frame changed width: the part moved with it.
  $effect(() => {
    void width;
    void contentWidth;
    const part = target;
    if (part?.isConnected) measure(part);
  });

  function onmove(e: PointerEvent) {
    if (inspect && !pinned) show(partOf(e.target));
  }
  function onleave() {
    if (inspect && !pinned) target = null;
  }
  function onfocusin(e: FocusEvent) {
    if (inspect && !pinned) show(partOf(e.target));
  }
  /** While inspecting, a click pins the part instead of using it. */
  function onclick(e: MouseEvent) {
    if (!inspect || card?.contains(e.target as Node)) return;
    e.preventDefault();
    e.stopPropagation();
    const part = partOf(e.target);
    if (!part) return release();
    target = part;
    measure(part);
    pinned = true;
  }
  async function onkeydown(e: KeyboardEvent) {
    if (!inspect || card?.contains(e.target as Node)) return;
    if (e.key === "Escape" && pinned) {
      e.preventDefault();
      e.stopPropagation();
      return release();
    }
    if (e.key !== "Enter" && e.key !== " ") return;
    const part = partOf(e.target);
    if (!part) return;
    // Enter and Space pin the part, as a click does, and take the keyboard into its card.
    e.preventDefault();
    e.stopPropagation();
    returnTo = e.target as HTMLElement;
    target = part;
    measure(part);
    pinned = true;
    await tick();
    card?.querySelector<HTMLElement>("button")?.focus();
  }
  function cardKey(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopPropagation();
    release(true);
  }

  // What the card says about the part.
  const uses = $derived(target ? (target.dataset.uses ?? "").split(" ").filter((r) => real[r]) : []);
  const own = $derived(target?.dataset.bg ?? "");
  const under = $derived(target?.parentElement?.closest<HTMLElement>("[data-bg]")?.dataset.bg ?? "background");
  const pairs = $derived(target ? pairsHere(theme, mode, uses, own, under) : []);
  const pairName = (pair: string) => {
    const [fg, bg] = pairRoles(pair);
    return t("{0} على {1}", t(roleName(fg)), t(roleName(bg)));
  };
  /** The card sits below the part, or above it when there is no room below in view, and lines up
   *  with the part's reading start without leaving the frame. */
  const place = $derived.by(() => {
    const gap = 10;
    const w = cardWidth || 288;
    const h = cardHeight || 140;
    const below = box.y + box.h + gap;
    const above = box.y - gap - h;
    const y = below + h <= scrollTop + viewHeight || above < scrollTop ? below : above;
    const start = rtl ? box.x + box.w - w : box.x;
    const x = Math.max(8, Math.min(start, contentWidth - w - 8));
    return { x, y };
  });
  function trackScroll() {
    if (!screen) return;
    scrollTop = screen.scrollTop;
    viewHeight = screen.clientHeight;
  }
</script>

<figure
  class="demo forge-sample"
  class:inspecting={inspect}
  data-specimen
  style={themeVars(roles)}
  style:color-scheme={mode}
  style:--frame-width={width ? width + "px" : undefined}
  data-spot={spot || undefined}
  lang={language}
  dir={rtl ? "rtl" : "ltr"}
  aria-label={t("معاينة الوضع {0}", t(mode === "dark" ? "داكن" : "فاتح"))}
>
  <!-- The sheet of states has nothing to focus, so its frame takes the keyboard itself to scroll
       (WCAG 2.1.1). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="screen scroll" bind:this={screen} onscroll={trackScroll} bind:clientHeight={viewHeight}
    tabindex={scene === 4 ? 0 : undefined} role={scene === 4 ? "group" : undefined} aria-label={scene === 4 ? t("حالات العناصر") : undefined}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="content"
      bind:this={content}
      bind:clientWidth={contentWidth}
      onpointermove={onmove}
      onpointerleave={onleave}
      onfocusin={onfocusin}
      onclickcapture={onclick}
      onkeydowncapture={onkeydown}
    >
      {#if scene === 0}
        <ForgeSceneDashboard {language} bind:sample />
      {:else if scene === 1}
        <ForgeSceneSettings {language} bind:sample />
      {:else if scene === 2}
        <ForgeSceneStore {language} {colors} {theme} bind:sample />
      {:else if scene === 3}
        <ForgeSceneReader {language} bind:sample />
      {:else}
        <ForgeSceneStates {language} />
      {/if}

      {#if inspect && target}
        <span class="probe" class:pinned aria-hidden="true" style:translate="{box.x}px {box.y}px" style:width="{box.w}px" style:height="{box.h}px"></span>
        <!-- Escape inside the card lets the part go and gives focus back. -->
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <div
          class="inspector glass-surface glass-thick glass-floating"
          class:pinned
          bind:this={card}
          bind:offsetWidth={cardWidth}
          bind:offsetHeight={cardHeight}
          style:translate="{place.x}px {place.y}px"
          dir={app.language === "ar" ? "rtl" : "ltr"}
          lang={app.language}
          role="group"
          aria-label={t("أدوار هذا الجزء")}
          inert={!pinned}
          onkeydown={cardKey}
        >
          <ul class="uses">
            {#each uses as role (role)}
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <li onpointerenter={() => onspot(role)} onpointerleave={() => onspot("")}>
                <span class="chip" style:background={real[role].hex}></span>
                <span class="name">{t(roleName(role))}</span>
                <span class="code hex">{real[role].hex}</span>
                <button class="mini" onclick={() => app.copy("--color-" + kebab(role), true)} onfocus={() => onspot(role)} onblur={() => onspot("")}
                  title={t("نسخ اسم متغير CSS")} aria-label={t("نسخ اسم متغير CSS") + " --color-" + kebab(role)}><Icon name="copy" size={14} /></button>
                <button class="mini" onclick={() => onrole(role, mode)} title={t("تحرير {0}", t(roleName(role)))} aria-label={t("تحرير {0}", t(roleName(role)))}><Icon name="pencil" size={14} /></button>
              </li>
            {/each}
          </ul>
          {#if pairs.length}
            <ul class="pairs">
              {#each pairs as f (f.pair)}
                <li class:fail={!f.passes}>
                  <Icon name={f.passes ? "circle-check" : "alert-triangle"} size={15} />
                  <span class="name">{pairName(f.pair)}</span>
                  <span class="code">{ratioText(f.ratio)}</span>
                  <span class="level">{t(LEVEL_NAMES[f.level])}</span>
                </li>
              {/each}
            </ul>
          {:else if uses.length}
            <p class="quiet">{t("هذا الجزء ليس من الأزواج التي تُفحص.")}</p>
          {/if}
          {#if !pinned}<p class="quiet hint">{t("انقر أو اضغط Enter لتثبيت البطاقة.")}</p>{/if}
        </div>
      {/if}
    </div>
  </div>
</figure>

<style>
  /* ---------- The frame ---------- */
  .demo {
    --focus: var(--t-focus);
    container-type: inline-size;
    /* Paint containment makes the frame the containing block of what floats in a sample (menus,
       dialogs, toasts), so they stay inside it rather than over the window. */
    contain: layout paint;
    position: relative;
    margin: 0 auto;
    inline-size: 100%;
    max-inline-size: var(--frame-width, none);
    block-size: var(--frame-height, 520px);
    overflow: hidden;
    border-radius: 18px;
    background: var(--t-background);
    color: var(--t-text);
    font-size: var(--text-body);
    box-shadow: 0 0 0 1px var(--t-border);
  }
  /* The samples' own reading: their language's face and scale, whatever the interface's. */
  .demo:lang(en) {
    font-family: var(--font-sans);
    line-height: 1.5;
    --text-caption: 12px;
    --text-label: 13px;
    --text-control: 13px;
    --text-body: 14px;
  }
  .demo:lang(ar) {
    font-family: var(--font-arabic);
    line-height: 1.7;
    --text-caption: 13px;
    --text-label: 13.5px;
    --text-control: 14px;
    --text-body: 15px;
  }
  :global(.comfortable) .demo {
    --text-caption: 13.5px;
    --text-label: 15px;
    --text-control: 15px;
    --text-body: 16px;
  }
  .screen {
    block-size: 100%;
    overflow: auto;
    overscroll-behavior: contain;
    border-radius: inherit;
    --focus-offset: -3px;
  }
  .content {
    position: relative;
    min-block-size: 100%;
  }
  .inspecting .content,
  .inspecting .content :global(*) {
    --hand: precision;
  }

  /* ---------- The sample kit ----------
     Everything below draws its colors from the roles (--t-*), and its hover and pressed states mix
     those same roles. Shapes: controls 10 px, cards 14 px, the frame 18, and badges, avatars and
     switches round. */
  /* Resets without weight, so every sample's own rules win over them. */
  :global(:where(.forge-sample) :where(h3, h4, p, ul, ol, figure, blockquote, fieldset, legend)) {
    margin: 0;
  }
  :global(:where(.forge-sample) :where(button)) {
    font: inherit;
    color: inherit;
    background: none;
    border: 0;
    padding: 0;
    cursor: pointer;
  }
  .demo :global(.sub) {
    color: var(--t-muted);
  }
  .demo :global(.num) {
    font-variant-numeric: tabular-nums;
  }

  /* Buttons: primary, secondary, quiet, danger and danger-line. .is-* draw a state at rest, for the
     sheet of states. */
  .demo :global(.btn) {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-block-size: 38px;
    padding: 0 14px;
    border-radius: 10px;
    border: 1px solid transparent;
    font-size: var(--text-control);
    font-weight: 600;
    white-space: nowrap;
    transition:
      background-color var(--dur-hover) var(--ease-out),
      border-color var(--dur-hover) var(--ease-out),
      color var(--dur-hover) var(--ease-out),
      transform var(--dur-press) var(--ease-out);
  }
  .demo :global(.btn:enabled:active),
  .demo :global(.btn.is-active) {
    transform: scale(0.97);
  }
  .demo :global(.btn.small) {
    min-block-size: 32px;
    padding: 0 12px;
  }
  .demo :global(.btn.icon) {
    padding: 0;
    inline-size: 38px;
  }
  .demo :global(.btn.primary) {
    background: var(--t-primary);
    color: var(--t-on-primary);
  }
  .demo :global(:is(.btn.primary:enabled:hover, .btn.primary.is-hover)) {
    background: color-mix(in srgb, var(--t-primary) 86%, var(--t-on-primary));
  }
  .demo :global(:is(.btn.primary:enabled:active, .btn.primary.is-active)) {
    background: color-mix(in srgb, var(--t-primary) 76%, var(--t-on-primary));
  }
  .demo :global(.btn.secondary) {
    border-color: var(--t-border);
    color: var(--t-text);
  }
  .demo :global(:is(.btn.secondary, .btn.quiet):enabled:hover),
  .demo :global(:is(.btn.secondary, .btn.quiet).is-hover) {
    background: color-mix(in srgb, var(--t-text) 7%, transparent);
  }
  .demo :global(:is(.btn.secondary, .btn.quiet):enabled:active),
  .demo :global(:is(.btn.secondary, .btn.quiet).is-active) {
    background: color-mix(in srgb, var(--t-text) 12%, transparent);
  }
  .demo :global(.btn.secondary[aria-pressed="true"]) {
    background: var(--t-accent);
    border-color: var(--t-accent);
    color: var(--t-on-accent);
  }
  .demo :global(.btn.quiet) {
    color: var(--t-text);
  }
  .demo :global(.btn.danger) {
    background: var(--t-danger);
    color: var(--t-background);
  }
  .demo :global(:is(.btn.danger:enabled:hover, .btn.danger.is-hover)) {
    background: color-mix(in srgb, var(--t-danger) 86%, var(--t-background));
  }
  .demo :global(:is(.btn.danger:enabled:active, .btn.danger.is-active)) {
    background: color-mix(in srgb, var(--t-danger) 76%, var(--t-background));
  }
  .demo :global(.btn.danger-line) {
    border-color: var(--t-danger);
    color: var(--t-danger);
  }
  .demo :global(:is(.btn.danger-line:enabled:hover, .btn.danger-line.is-hover)) {
    background: color-mix(in srgb, var(--t-danger) 10%, transparent);
  }
  .demo :global(:is(.btn:disabled, .btn.is-disabled)) {
    cursor: default;
    background: var(--t-surface);
    border-color: var(--t-border);
    color: var(--t-muted);
    transform: none;
  }
  .demo :global(.btn.is-focus) {
    outline: 2px solid var(--t-focus);
    outline-offset: 2px;
  }

  .demo :global(.link) {
    color: var(--t-primary);
    font-weight: 600;
    text-decoration: underline;
    text-decoration-thickness: 1px;
    text-underline-offset: 3px;
  }
  .demo :global(.link:hover),
  .demo :global(.link.is-hover) {
    text-decoration-thickness: 2px;
  }

  /* Text fields. */
  .demo :global(.input) {
    display: flex;
    align-items: center;
    gap: 8px;
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: 40px;
    padding: 0 12px;
    border-radius: 10px;
    border: 1px solid var(--t-border);
    background: var(--t-background);
    color: var(--t-text);
    transition:
      border-color var(--dur-hover) var(--ease-out),
      box-shadow var(--dur-hover) var(--ease-out);
  }
  .demo :global(.input input) {
    all: unset;
    flex: 1;
    min-inline-size: 0;
    block-size: 38px;
    color: var(--t-text);
    caret-color: var(--t-primary);
    user-select: text;
  }
  .demo :global(.input input::placeholder) {
    color: var(--t-muted);
  }
  .demo :global(.input:hover) {
    border-color: var(--t-muted);
  }
  .demo :global(:is(.input:focus-within, .input.is-focus)) {
    border-color: var(--t-focus);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--t-focus) 28%, transparent);
  }
  .demo :global(.input:has(input[aria-invalid="true"])),
  .demo :global(.input.is-invalid) {
    border-color: var(--t-danger);
  }
  .demo :global(.input.is-disabled) {
    background: var(--t-surface);
    color: var(--t-muted);
  }
  .demo :global(.input :is(.icon)) {
    color: var(--t-muted);
  }
  .demo :global(.label) {
    display: grid;
    gap: 6px;
    font-weight: 600;
    font-size: var(--text-label);
  }
  .demo :global(.hint) {
    font-size: var(--text-label);
    font-weight: 400;
    color: var(--t-muted);
  }
  .demo :global(.hint.error) {
    color: var(--t-danger);
    font-weight: 550;
  }

  /* Checkboxes, radios and switches: the input itself is hidden, its look drawn beside it. */
  .demo :global(.choice-row) {
    display: flex;
    align-items: center;
    gap: 10px;
    min-block-size: 32px;
    cursor: pointer;
  }
  .demo :global(.choice-row input) {
    position: absolute;
    opacity: 0;
    inline-size: 1px;
    block-size: 1px;
    pointer-events: none;
  }
  .demo :global(:is(.box, .dot)) {
    flex: none;
    display: grid;
    place-items: center;
    inline-size: 18px;
    block-size: 18px;
    border: 1.5px solid var(--t-muted);
    border-radius: 5px;
    transition:
      background-color var(--dur-hover) var(--ease-out),
      border-color var(--dur-hover) var(--ease-out);
  }
  .demo :global(.dot) {
    border-radius: 50%;
  }
  .demo :global(.box::after) {
    content: "";
    inline-size: 9px;
    block-size: 5px;
    margin-block-start: -2px;
    border: 2px solid var(--t-on-primary);
    border-block-start: 0;
    border-inline-end: 0;
    transform: rotate(-45deg) scale(0);
    transition: transform var(--dur-press) var(--ease-out);
  }
  .demo :global(.dot::after) {
    content: "";
    inline-size: 8px;
    block-size: 8px;
    border-radius: 50%;
    background: var(--t-primary);
    transform: scale(0);
    transition: transform var(--dur-press) var(--ease-out);
  }
  .demo :global(:is(input:checked + .box, .box.is-on)) {
    background: var(--t-primary);
    border-color: var(--t-primary);
  }
  .demo :global(:is(input:checked + .box, .box.is-on)::after),
  .demo :global(:is(input:checked + .dot, .dot.is-on)::after) {
    transform: rotate(-45deg) scale(1);
  }
  .demo :global(:is(input:checked + .dot, .dot.is-on)::after) {
    transform: scale(1);
  }
  .demo :global(:is(input:checked + .dot, .dot.is-on)) {
    border-color: var(--t-primary);
  }
  .demo :global(.knob) {
    flex: none;
    position: relative;
    inline-size: 38px;
    block-size: 22px;
    border-radius: 999px;
    background: var(--t-muted);
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  .demo :global(.knob::after) {
    content: "";
    position: absolute;
    inset-block-start: 3px;
    inset-inline-start: 3px;
    inline-size: 16px;
    block-size: 16px;
    border-radius: 50%;
    background: var(--t-background);
    transition: translate var(--dur-hover) var(--ease-out);
  }
  .demo :global(:is(input:checked + .knob, .knob.is-on)) {
    background: var(--t-primary);
  }
  .demo :global(:is(input:checked + .knob, .knob.is-on)::after) {
    background: var(--t-on-primary);
    translate: 16px 0;
  }
  .demo[dir="rtl"] :global(:is(input:checked + .knob, .knob.is-on)::after) {
    translate: -16px 0;
  }
  .demo :global(:is(.box, .dot, .knob).is-disabled) {
    opacity: 0.45;
  }
  :global(:root.keyboard) .demo :global(.choice-row input:focus-visible + :is(.box, .dot, .knob)),
  .demo :global(:is(.box, .dot, .knob).is-focus) {
    outline: 2px solid var(--t-focus);
    outline-offset: 2px;
  }

  /* Cards, badges, avatars, alerts, meters, tooltips. */
  .demo :global(.card) {
    background: var(--t-surface);
    border: 1px solid var(--t-border);
    border-radius: 14px;
  }
  .demo :global(.badge) {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-block-size: 24px;
    padding: 0 9px;
    border-radius: 999px;
    font-size: var(--text-caption);
    font-weight: 600;
    line-height: 1;
    white-space: nowrap;
  }
  .demo :global(.badge.neutral) {
    background: var(--t-background);
    box-shadow: inset 0 0 0 1px var(--t-border);
  }
  .demo :global(.badge.solid) {
    background: var(--t-primary);
    color: var(--t-on-primary);
  }
  .demo :global(.badge.accent) {
    background: var(--t-accent);
    color: var(--t-on-accent);
  }
  .demo :global(.badge:is(.success, .warning, .danger)) {
    box-shadow: inset 0 0 0 1px currentColor;
  }
  .demo :global(.success) {
    color: var(--t-success);
  }
  .demo :global(.warning) {
    color: var(--t-warning);
  }
  .demo :global(.danger) {
    color: var(--t-danger);
  }
  .demo :global(.avatar) {
    flex: none;
    display: inline-grid;
    place-items: center;
    inline-size: 34px;
    block-size: 34px;
    border-radius: 50%;
    background: var(--t-accent);
    color: var(--t-on-accent);
    font-size: var(--text-caption);
    font-weight: 700;
  }
  .demo :global(.alert) {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: 2px 10px;
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--t-surface);
    border: 1px solid var(--t-border);
    border-inline-start: 3px solid currentColor;
  }
  .demo :global(.alert strong) {
    font-weight: 650;
  }
  .demo :global(.alert span) {
    grid-column: 2;
    color: var(--t-text);
    font-size: var(--text-label);
  }
  .demo :global(.alert .icon) {
    margin-block-start: 2px;
  }
  .demo :global(.meter) {
    display: block;
    block-size: 6px;
    border-radius: 999px;
    background: var(--t-border);
    overflow: hidden;
  }
  .demo :global(.meter i) {
    display: block;
    block-size: 100%;
    border-radius: inherit;
    background: var(--t-primary);
  }
  .demo :global(.tip) {
    display: inline-block;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--t-text);
    color: var(--t-background);
    font-size: var(--text-caption);
    font-weight: 600;
  }

  /* What floats over the sample: menus, dialogs and toasts. The frame is their containing block
     (paint containment), so they stay in its view while the sample scrolls under them. */
  .demo :global(.pop) {
    position: absolute;
    z-index: 2;
    inset-block-start: calc(100% + 8px);
    inset-inline-end: 0;
    inline-size: min(300px, calc(100cqi - 24px));
    padding: 6px;
    background: var(--t-surface);
    border: 1px solid var(--t-border);
    border-radius: 14px;
    box-shadow: 0 14px 34px color-mix(in srgb, var(--t-text) 18%, transparent);
  }
  .demo :global(.scrim) {
    position: fixed;
    z-index: 3;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 16px;
    background: color-mix(in srgb, var(--t-text) 42%, transparent);
  }
  .demo :global(.dialog) {
    display: grid;
    gap: 10px;
    inline-size: min(100%, 400px);
    padding: 22px;
    background: var(--t-surface);
    border: 1px solid var(--t-border);
    border-radius: 16px;
    box-shadow: 0 24px 60px color-mix(in srgb, var(--t-text) 26%, transparent);
  }
  .demo :global(.toast) {
    position: fixed;
    z-index: 3;
    inset-block-end: 16px;
    inset-inline-start: 16px;
    max-inline-size: calc(100% - 32px);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 10px 10px 14px;
    padding-inline: 14px 10px;
    border-radius: 12px;
    background: var(--t-text);
    color: var(--t-background);
    font-size: var(--text-label);
    font-weight: 550;
    box-shadow: 0 12px 32px color-mix(in srgb, var(--t-text) 24%, transparent);
  }
  .demo :global(.toast button) {
    padding: 4px 8px;
    border-radius: 8px;
    color: var(--t-background);
    font-weight: 700;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .demo :global(.toast button:hover) {
    background: color-mix(in srgb, var(--t-background) 14%, transparent);
  }

  /* ---------- Where a role is used ----------
     The role in hand (the legend, the inspector's card, the roles list) is ringed wherever the
     sample paints it, with the eyedropper's loupe: black and yellow, readable on any color. */
  .demo :global([data-uses]) {
    transition: box-shadow var(--dur-hover) var(--ease-out);
  }
  .demo[data-spot="surface"] :global([data-uses~="surface"]),
  .demo[data-spot="border"] :global([data-uses~="border"]),
  .demo[data-spot="text"] :global([data-uses~="text"]),
  .demo[data-spot="muted"] :global([data-uses~="muted"]),
  .demo[data-spot="primary"] :global([data-uses~="primary"]),
  .demo[data-spot="onPrimary"] :global([data-uses~="onPrimary"]),
  .demo[data-spot="accent"] :global([data-uses~="accent"]),
  .demo[data-spot="onAccent"] :global([data-uses~="onAccent"]),
  .demo[data-spot="focus"] :global([data-uses~="focus"]),
  .demo[data-spot="success"] :global([data-uses~="success"]),
  .demo[data-spot="warning"] :global([data-uses~="warning"]),
  .demo[data-spot="danger"] :global([data-uses~="danger"]) {
    box-shadow:
      0 0 0 2px #111111,
      0 0 0 4px #fff000;
  }
  .demo::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 4;
    border-radius: inherit;
    pointer-events: none;
    box-shadow:
      inset 0 0 0 3px #fff000,
      inset 0 0 0 5px #111111;
    opacity: 0;
    transition: opacity var(--dur-hover) var(--ease-out);
  }
  .demo[data-spot="background"]::after {
    opacity: 1;
  }

  /* ---------- Inspector ---------- */
  .probe {
    position: absolute;
    z-index: 5;
    top: 0;
    border-radius: 6px;
    pointer-events: none;
    box-shadow:
      0 0 0 2px #111111,
      0 0 0 4px #fff000;
    transition:
      translate var(--dur-press) var(--ease-out),
      width var(--dur-press) var(--ease-out),
      height var(--dur-press) var(--ease-out);
  }
  /* Positioned from the left in both directions: the card's place is worked out in pixels. */
  .probe,
  .inspector {
    left: 0;
    right: auto;
  }
  .inspector {
    position: absolute;
    z-index: 6;
    top: 0;
    inline-size: min(300px, calc(100cqi - 16px));
    display: grid;
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--glass-rim);
    border-radius: 16px;
    color: var(--ink);
    font-family: var(--font-sans);
    font-size: var(--text-label);
    line-height: 1.5;
    pointer-events: none;
    --focus: var(--app-focus, #fff000);
    --hand: pointer;
  }
  .inspector:lang(ar) {
    font-family: var(--font-arabic);
    line-height: 1.6;
  }
  .inspector.pinned {
    pointer-events: auto;
  }
  ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 4px;
  }
  .uses li {
    display: grid;
    grid-template-columns: 18px minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: 8px;
    min-block-size: 30px;
  }
  .chip {
    inline-size: 18px;
    block-size: 18px;
    border-radius: 5px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .name {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 550;
  }
  .hex {
    font-size: var(--text-caption);
    color: var(--muted);
  }
  .mini {
    display: inline-grid;
    place-items: center;
    inline-size: 28px;
    block-size: 28px;
    border-radius: 999px;
    color: var(--ink);
    background: none;
    border: 0;
    cursor: pointer;
  }
  .mini:hover {
    background: var(--tint-strong);
  }
  .inspector:not(.pinned) .mini {
    visibility: hidden;
  }
  .pairs {
    padding-block-start: 10px;
    border-block-start: 1px solid var(--line);
  }
  .pairs li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 8px;
    min-block-size: 26px;
  }
  .pairs .level {
    font-size: var(--text-caption);
    color: var(--muted);
  }
  .pairs .fail :global(.icon) {
    color: var(--danger);
  }
  .pairs .fail .level {
    color: var(--ink);
    font-weight: 600;
  }
  .quiet {
    margin: 0;
    color: var(--muted);
    font-size: var(--text-caption);
  }
  .hint {
    padding-block-start: 8px;
    border-block-start: 1px solid var(--line);
  }
  @media (forced-colors: active) {
    .probe {
      outline: 2px solid Highlight;
    }
  }
</style>
