<script lang="ts">
  // Edge navigation: a rail of tool icons on the window's leading edge (the right in Arabic, the left
  // in English) that opens over the page into labelled rows. The panel slides out with a transform,
  // and the rows and the markers are uncovered by a clip that moves with it on the same duration and
  // curve, so the yellow pill grows from a circle into a full row exactly as the panel widens.
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { GROUPS, TOOLS } from "../lib/tools";
  import { usingKeyboard } from "../lib/modality";
  import Icon from "./Icon.svelte";

  const CLOSED = 58, OPEN = 236, LIP = 18, HEAD = 22, TOP = 66, BOTTOM = 10;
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
    // The menu's own row, the tools and Settings, with a heading over each group and a line above Settings.
    const rows = TOOLS.length + 2, heads = GROUPS.length;
    const chrome = 16 + 2 * (LIP + 7) + 3 * (rows + heads) + heads * HEAD + 11;
    // The panel itself is a lip shorter at each end than this box, and stands between the title bar and the edge.
    rowH = Math.max(28, Math.min(44, Math.floor((window.innerHeight - TOP - BOTTOM + 2 * LIP - chrome) / rows)));
  }

  // The menu opens for focus only when the keyboard brought it: focus a script hands back after a
  // click (closing Settings) must not open the menu or leave a ring on the button it lands on.
  function focusIn(e: FocusEvent) {
    if (!usingKeyboard()) return;
    keyboard = true;
    expand(true);
    follow(e.target as HTMLElement);
  }
  function focusOut(e: FocusEvent) {
    if (el.contains(e.relatedTarget as Node)) return;
    keyboard = false;
    if (!over) {
      hoverShown = false;
      expand(false);
    }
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
  onpointerdown={() => { squash = true; keyboard = false; }}
  onpointerup={() => (squash = false)}
  onfocusin={focusIn}
  onfocusout={focusOut}
>
  <div class="body glass-surface glass-regular glass-elevated glass-panel" aria-hidden="true"></div>
  <div class="layers" bind:this={list} style:--row="{rowH}px">
    <span class="marker active" class:shown={currentShown} class:instant={currentInstant} style:transform="translate3d(0, {currentY}px, 0)"></span>
    <span class="marker hover" class:shown={hoverShown} class:instant={hoverInstant} class:squash style:transform="translate3d(0, {hoverY}px, 0) scale({squash ? '0.97, 0.86' : '1, 1'})"></span>
    <div class="row title" aria-hidden="true" onpointerenter={() => (hoverShown = false)}>
      <span class="ico"><Icon name="dots" size={20} /></span><span class="label">{t("القائمة")}</span>
    </div>
    {#each GROUPS as group (group.name)}
      <div class="group" role="group" aria-label={t(group.name)}>
        <div class="head" style:height="{HEAD}px" aria-hidden="true" onpointerenter={() => (hoverShown = false)}><span class="ico"><i></i></span><span class="label">{t(group.name)}</span></div>
        {#each group.pages as i (i)}
          {@const tool = TOOLS[i]}
          <button class="row" class:active={app.page === i} data-tool={i} onpointerenter={(e) => follow(e.currentTarget)} onclick={() => (app.page = i)} aria-current={app.page === i ? "page" : undefined} aria-label={t(tool.title)}>
            <span class="ico"><Icon name={tool.icon} size={20} /></span><span class="label">{t(tool.title)}</span>
          </button>
        {/each}
      </div>
    {/each}
    <span class="rule"></span>
    <button class="row" onpointerenter={(e) => follow(e.currentTarget)} onclick={() => (app.settingsOpen = true)} aria-label={t("الإعدادات")}>
      <span class="ico"><Icon name="settings" size={20} /></span><span class="label">{t("الإعدادات")}</span>
    </button>
  </div>
</nav>

<style>
  /* Everything is written from the leading edge, so the menu mirrors with the language. The few
     values CSS cannot express logically (a transform, a clip) are built from --rtl and --ltr: in
     Arabic the panel hides toward the right and is cut from the left, in English the opposite.
     --cut is how much is hidden: the whole difference closed, nothing open. */
  .spine {
    /* The painted body is a sibling, so its protected text token must reach the rows here. */
    --muted: var(--glass-muted);
    --rtl: 1;
    --ltr: 0;
    --cut: var(--shift);
    --cut-left: calc(var(--cut) * var(--rtl));
    --cut-right: calc(var(--cut) * var(--ltr));
    --toward-edge: calc(var(--rtl) - var(--ltr));
    --icon-x: calc((100% - 44px) * var(--rtl) + 22px);
    position: absolute;
    inset-inline-start: 0;
    /* Halfway between the title bar and the window's lower edge (TOP and BOTTOM above). */
    top: calc(50% + 28px);
    transform: translate3d(0, -50%, 0);
    z-index: var(--z-spine);
    box-sizing: border-box;
    padding: calc(18px + 7px) 7px;
    contain: layout style;
    pointer-events: none;
  }
  :global([dir="ltr"]) .spine {
    --rtl: 0;
    --ltr: 1;
  }
  .spine.open {
    --cut: 0px;
    pointer-events: auto;
  }
  .body {
    position: absolute;
    pointer-events: none;
    inset: 18px 0;
    border: 1px solid var(--glass-rim);
    border-inline-start: 0;
    border-start-end-radius: 22px;
    border-end-end-radius: 22px;
    transform: translate3d(calc(var(--shift) * var(--toward-edge)), 0, 0);
    transition: transform var(--dur-spine) var(--ease-spine);
  }
  .spine.open .body {
    transform: translate3d(0, 0, 0);
  }
  /* The rows are laid out open at all times; the clip shows the icon column when closed and follows
     the panel's edge as it opens, so no label is ever seen before the glass is under it. */
  .layers {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 3px;
    clip-path: inset(0 var(--cut-right) 0 var(--cut-left));
    transition: clip-path var(--dur-spine) var(--ease-spine);
  }
  .row {
    all: unset;
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: 44px 1fr;
    align-items: center;
    height: var(--row);
    color: var(--muted);
    cursor: pointer;
    white-space: nowrap;
    transition:
      color var(--dur-hover) var(--ease-out),
      transform var(--dur-press) var(--ease-out);
  }
  /* Both cells sit in row 1: the icon on the edge side, the label after it. */
  .row .ico {
    grid-row: 1;
    grid-column: 1;
    pointer-events: auto;
  }
  .row .label {
    grid-row: 1;
    grid-column: 2;
    text-align: start;
    padding-inline: 14px 4px;
    line-height: var(--row);
  }
  .spine:not(.open) .row {
    pointer-events: none;
  }
  .spine:not(.open) .row .ico {
    pointer-events: auto;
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
  /* Keyboard focus only. Closed, the row is wider than the rail, so the ring goes round the icon
     cell; open, round the whole row. */
  .spine .row:focus-visible {
    outline: none !important;
  }
  :global(:root.keyboard) .spine:not(.open) .row:focus-visible .ico {
    outline: 2px solid var(--focus);
    outline-offset: -4px;
    border-radius: 999px;
  }
  :global(:root.keyboard) .spine.open .row:focus-visible {
    outline: 2px solid var(--focus) !important;
    outline-offset: -2px !important;
    border-radius: 22px;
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
    transition: opacity calc(var(--dur-spine) * 0.5) var(--ease-out);
  }
  .open .label {
    opacity: 1;
    transition: opacity calc(var(--dur-spine) * 0.7) var(--ease-out) calc(var(--dur-spine) * 0.15);
  }
  /* The markers are placed by a row's distance from the top of the list, so a group is no box of its own. */
  .group {
    display: contents;
  }
  /* Closed, a short line in the icons' column; open, the group's name in line with the tools' names. */
  .head {
    display: grid;
    grid-template-columns: 44px 1fr;
    align-items: center;
    flex: none;
    color: var(--muted);
    white-space: nowrap;
  }
  .head .ico {
    height: 100%;
  }
  .head i {
    width: 18px;
    height: 1px;
    background: var(--line);
  }
  .head .label {
    padding-inline: 14px 4px;
    font-size: var(--text-caption);
    font-weight: 600;
    text-align: start;
  }
  .rule {
    height: 1px;
    margin: 5px 12px;
    background: var(--line);
    flex: none;
    opacity: 0;
    transition: opacity calc(var(--dur-spine) * 0.5) var(--ease-out);
  }
  .open .rule {
    opacity: 1;
  }
  /* A marker is always a full row; its own rounded clip makes it the circle round the icon when the
     menu is closed and opens with the layers' clip, so the pill and the panel grow in lockstep. */
  .marker {
    position: absolute;
    top: 0;
    inset-inline: 0;
    height: var(--row);
    border-radius: 22px;
    opacity: 0;
    pointer-events: none;
    box-sizing: border-box;
    clip-path: inset(0 var(--cut-right) 0 var(--cut-left) round 22px);
    transform-origin: 50% 50%;
    transition:
      transform 240ms var(--ease-spring),
      opacity 120ms var(--ease-out),
      clip-path var(--dur-spine) var(--ease-spine);
  }
  .spine:not(.open) .marker {
    transform-origin: var(--icon-x) 50%;
  }
  .marker.instant {
    transition:
      opacity 120ms var(--ease-out),
      clip-path var(--dur-spine) var(--ease-spine);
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
  :global(.reduce-motion) .body,
  :global(.reduce-motion) .layers,
  :global(.reduce-motion) .marker,
  :global(.reduce-motion) .label,
  :global(.reduce-motion) .rule {
    transition: none;
  }
</style>
