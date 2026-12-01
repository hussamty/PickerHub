<script lang="ts">
  // Edge navigation: a rail of tool icons on the window's right edge that opens over the page into
  // labelled rows. Opening and closing move only transform and opacity, so nothing is laid out again.
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { TOOLS } from "../lib/tools";
  import Icon from "./Icon.svelte";

  const CLOSED = 58, OPEN = 236, LIP = 18;
  let el: HTMLElement;
  let list: HTMLElement;
  let hovering = $state(false);
  const expanded = $derived(hovering || !!app.ws?.pinnedNavigation);
  let keyboard = false;
  let over = false;
  let closing = 0;
  let rowH = $state(44);
  let hoverY = $state(0), hoverShown = $state(false), hoverInstant = $state(true), squash = $state(false);
  let currentY = $state(0), currentShown = $state(false), currentInstant = $state(true);

  function expand(open: boolean) {
    hovering = open;
  }
  function enter() {
    over = true;
    clearTimeout(closing);
    expand(true);
  }
  function leave() {
    over = false;
    hoverShown = false;
    clearTimeout(closing);
    if (!keyboard) closing = window.setTimeout(() => { if (!over && !keyboard) expand(false); }, app.motion ? 160 : 0);
  }
  function follow(row: HTMLElement) {
    hoverInstant = !hoverShown;
    hoverY = row.offsetTop;
    hoverShown = true;
  }
  function mark() {
    const row = list?.querySelector<HTMLElement>(`[data-tool="${app.page}"]`);
    if (!row) return;
    currentInstant = !currentShown;
    currentY = row.offsetTop;
    currentShown = true;
  }
  $effect(() => { void app.page; void rowH; requestAnimationFrame(mark); });

  function fit() {
    const rows = TOOLS.length + 2, rules = 2;
    const chrome = 16 + 2 * (LIP + 7) + 3 * (rows + rules - 1) + rules * 11;
    rowH = Math.max(30, Math.min(44, Math.floor((window.innerHeight - 64 - chrome) / rows)));
  }

  onMount(() => {
    fit();
    addEventListener("resize", fit);
    return () => { removeEventListener("resize", fit); };
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav
  class="spine"
  class:open={expanded}
  bind:this={el}
  aria-label={t("التنقل")}
  style:width="{OPEN}px"
  style:--shift="{OPEN - CLOSED}px"
  onpointerenter={enter}
  onpointerleave={leave}
  onpointerdown={() => (squash = true)}
  onpointerup={() => (squash = false)}
  onfocusin={(e) => { if ((e.target as HTMLElement).matches(":focus-visible")) { keyboard = true; expand(true); follow(e.target as HTMLElement); } }}
  onfocusout={(e) => { if (!el.contains(e.relatedTarget as Node)) { keyboard = false; if (!over) { hoverShown = false; expand(false); } } }}
>
  <div class="body" aria-hidden="true"></div>
  <div class="layers" class:rtl={app.language === "ar"} dir="ltr" bind:this={list} style:--row="{rowH}px">
    <span class="marker active" class:shown={currentShown} class:instant={currentInstant} style:transform="translate3d(0, {currentY}px, 0)"></span>
    <span class="marker hover" class:shown={hoverShown} class:instant={hoverInstant} class:squash style:transform="translate3d(0, {hoverY}px, 0) scale({squash ? '0.97, 0.86' : '1, 1'})"></span>
    <div class="row title" aria-hidden="true" onpointerenter={() => (hoverShown = false)}>
      <span class="ico"><Icon name="dots" size={20} /></span><span class="label" dir={app.language === "ar" ? "rtl" : "ltr"}>{t("القائمة")}</span>
    </div>
    <span class="rule"></span>
    {#each TOOLS as tool, i}
      <button class="row" class:active={app.page === i} data-tool={i} onpointerenter={(e) => follow(e.currentTarget)} onclick={() => (app.page = i)} aria-current={app.page === i ? "page" : undefined} aria-label={t(tool.title)}>
        <span class="ico"><Icon name={tool.icon} size={20} /></span><span class="label" dir={app.language === "ar" ? "rtl" : "ltr"}>{t(tool.title)}</span>
      </button>
    {/each}
    <span class="rule"></span>
    <button class="row" onpointerenter={(e) => follow(e.currentTarget)} onclick={() => (app.settingsOpen = true)} aria-label={t("الإعدادات")}>
      <span class="ico"><Icon name="settings" size={20} /></span><span class="label" dir={app.language === "ar" ? "rtl" : "ltr"}>{t("الإعدادات")}</span>
    </button>
  </div>
</nav>

<style>
  .spine {
    position: absolute;
    right: 0;
    top: 50%;
    transform: translate3d(0, calc(-50% - 8px), 0);
    z-index: var(--z-spine);
    box-sizing: border-box;
    padding: calc(18px + 7px) 7px;
    contain: layout style;
    pointer-events: none;
  }
  .spine.open {
    pointer-events: auto;
  }
  .body {
    position: absolute;
    pointer-events: none;
    inset: 18px 0;
    border-radius: 22px 0 0 22px;
    border: 1px solid var(--glass-rim);
    border-right: 0;
    background: var(--glass-sheen), var(--dense-tint);
    box-shadow: var(--glass-shadow), var(--glass-highlight);
    transform: translate3d(var(--shift), 0, 0);
    transition: transform 280ms var(--ease-out);
  }
  .spine.open .body {
    transform: translate3d(0, 0, 0);
  }
  :global(.full-glass) .body {
    background: var(--glass-sheen), var(--glass-tint);
    backdrop-filter: var(--glass-blur);
    -webkit-backdrop-filter: var(--glass-blur);
  }
  :global(.reduce-transparency) .body {
    background: var(--raised);
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }
  .layers {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .row {
    all: unset;
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: 1fr 44px;
    align-items: center;
    height: var(--row);
    color: var(--muted);
    cursor: pointer;
    white-space: nowrap;
    transition:
      color var(--dur-hover) var(--ease-out),
      transform var(--dur-press) var(--ease-out);
  }
  /* Both cells sit in row 1. The icon comes first in the markup and takes column 2, so without an
     explicit row the label (column 1) would be auto-placed in the next row, one row below its icon. */
  .row .ico {
    grid-row: 1;
    grid-column: 2;
    pointer-events: auto;
  }
  .row .label {
    grid-row: 1;
    grid-column: 1;
    text-align: start;
    padding-inline: 14px 4px;
    line-height: var(--row);
  }
  .layers.rtl .row .label {
    text-align: start;
    padding-inline: 14px 4px;
  }
  .spine:not(.open) .row {
    pointer-events: none;
  }
  .spine:not(.open) .row .ico {
    pointer-events: auto;
  }
  .spine:not(.open) .marker {
    transform-origin: right center;
  }
  .row:hover {
    color: var(--ink);
  }
  .row.title {
    cursor: default;
    --hand: idle;
  }
  .row.title,
  .row.title:hover {
    color: var(--muted);
  }
  .row.title:active {
    transform: none;
  }
  .row.title .label {
    font-weight: 600;
  }
  .row:active {
    transform: scale(0.97, 0.94);
  }
  .row.active {
    color: var(--color-brand-ink);
  }
  /* The row is wider than the rail when closed; the ring goes round the icon cell instead. */
  .row:focus-visible {
    outline: none !important;
  }
  .row:focus-visible .ico {
    outline: 2px solid var(--focus);
    outline-offset: -4px;
    border-radius: 999px;
  }
  .open .row:focus-visible {
    outline: 2px solid var(--focus) !important;
    outline-offset: -2px !important;
    border-radius: 22px;
  }
  .open .row:focus-visible .ico {
    outline: none;
  }
  /* The icon cell is exactly one row tall, so the icon sits on the centre line of the row's markers.
     (WebKit lays a button's content out in an anonymous box that does not stretch to the button's
     height, so the cell cannot rely on the grid track for its height.) */
  .ico {
    display: grid;
    place-items: center;
    height: var(--row);
  }
  .label {
    font-size: var(--text-control);
    font-weight: 500;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--dur-menu) var(--ease-out);
  }
  .open .label {
    opacity: 1;
  }
  .rule {
    height: 1px;
    margin: 5px 12px;
    background: var(--line);
    flex: none;
    opacity: 0;
    transition: opacity var(--dur-menu) var(--ease-out);
  }
  .open .rule {
    opacity: 1;
  }
  .marker {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: var(--row);
    border-radius: 22px;
    opacity: 0;
    pointer-events: none;
    box-sizing: border-box;
    transition:
      transform 240ms var(--ease-spring),
      opacity 120ms var(--ease-out);
  }
  .spine:not(.open) .marker {
    left: auto;
    width: 44px;
  }
  .marker.instant {
    transition: opacity 120ms var(--ease-out);
  }
  .marker.shown {
    opacity: 1;
  }
  /* Flat: a tint under the pointer and a plain yellow fill for the current tool, no rims or shadows. */
  .marker.hover {
    background: var(--tint);
  }
  .marker.active {
    background: var(--color-brand);
  }
  :global(.reduce-motion) .spine,
  :global(.reduce-motion) .marker,
  :global(.reduce-motion) .label {
    transition: none;
  }
</style>
