<script lang="ts">
  // Everything that opens over the page lives in one layer inside the window,
  // so it can be real glass over the page and follow the theme.
  import type { Snippet } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { usingKeyboard } from "../lib/modality";
  import { portal } from "../lib/portal";
  import { pull } from "../lib/pull";
  import Icon from "./Icon.svelte";

  let {
    title,
    onclose,
    width = 460,
    height,
    children,
    foot,
  }: { title: string; onclose: () => void; width?: number; height?: number; children: Snippet; /** Stays below while the rest scrolls. */ foot?: Snippet } = $props();
  let panel: HTMLElement;
  const id = `sheet-${Math.random().toString(36).slice(2, 8)}`;
  /** On a phone, a sheet that opens on a field to type in stands near the top from the start: the keyboard shortens
   *  the page, and the sheet would move away under the finger. */
  let high = $state(false);
  const TYPED = 'textarea, input:not([type="checkbox"], [type="radio"], [type="range"], [type="file"])';
  // The first control takes focus. On close, a keyboard user is taken back to what opened the sheet;
  // after a click focus is let go, so it does not linger (with a ring, in WebKit) on that button.
  $effect(() => {
    const opener = document.activeElement as HTMLElement | null;
    const focusable = panel?.querySelector<HTMLElement>("input, button:not(.close), select, textarea");
    high = app.phone && !!focusable?.matches(TYPED);
    // On a phone only a sheet for typing takes its field at once: elsewhere it would bring up the keyboard, or start
    // the sheet scrolled down to wherever its first control is.
    if (app.phone && !high) panel?.focus({ preventScroll: true });
    else focusable?.focus();
    return () => {
      if (usingKeyboard() && opener?.isConnected) opener.focus({ preventScroll: true });
    };
  });
  // Tab and Shift+Tab stay inside the sheet while it is open.
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") { e.stopPropagation(); onclose(); return; }
    if (e.key !== "Tab") return;
    const list = [...panel.querySelectorAll<HTMLElement>("button, input, select, textarea, summary, [tabindex]:not([tabindex='-1'])")].filter((el) => !el.hasAttribute("disabled") && el.offsetParent !== null);
    if (!list.length) return;
    const first = list[0], last = list[list.length - 1];
    if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
  }
</script>

<!-- At the end of the document, so the sheet opened last is the one on top. -->
<div class="layer" use:portal>
<div class="scrim" onclick={onclose} aria-hidden="true"></div>
<div
  class="sheet glass glass-thick glass-floating"
  class:glass-live={!app.phone}
  class:glass-opaque={app.phone}
  data-rises
  role="dialog"
  aria-modal="true"
  aria-labelledby={id}
  tabindex="-1"
  bind:this={panel}
  class:fixed={height !== undefined}
  class:high
  style:width="min({width}px, calc(100vw - 48px))"
  style:height={height === undefined ? undefined : `min(${height}px, calc(100vh - 80px))`}
  onkeydown={keys}
>
  <div class="head" use:pull={onclose}>
    <h2 {id}>{title}</h2>
    <button class="round close" onclick={onclose} aria-label={t("إغلاق")}><Icon name="x" size={16} /></button>
  </div>
  <div class="body scroll">{@render children()}</div>
  {#if foot}<div class="foot">{@render foot()}</div>{/if}
</div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: var(--z-scrim);
    background: var(--scrim);
    animation: scrim-in var(--dur-menu) var(--ease-out);
  }
  .sheet {
    position: fixed;
    z-index: var(--z-sheet);
    inset: 0;
    margin: auto;
    height: fit-content;
    max-height: calc(100vh - 80px);
    display: flex;
    flex-direction: column;
    outline: none;
    animation: sheet-in var(--dur-enter) var(--ease-out);
  }
  @keyframes scrim-in {
    from { opacity: 0; }
  }
  @keyframes sheet-in {
    from { opacity: 0; transform: translate3d(0, 8px, 0) scale(0.98); }
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 18px 20px 8px;
  }
  h2 {
    margin: 0;
    font-size: var(--text-heading);
    font-weight: 600;
  }
  .body {
    padding: 8px 20px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .foot {
    display: flex;
    gap: 8px;
    padding: 12px 20px 18px;
    border-top: 1px solid var(--line);
  }
  /* On a phone it stands on the bottom edge, under the thumb, and is pulled down to close. */
  :global(:root.phone) .sheet {
    inset: auto 0 0;
    width: 100% !important;
    max-width: 600px;
    max-height: calc(100vh - var(--edge-top, 0px) - 44px);
    border-radius: 26px 26px 0 0;
    border-width: 1px 0 0;
    animation-name: sheet-rise;
  }
  :global(:root.phone) .head {
    padding-top: 26px;
  }
  :global(:root.phone) .head::before {
    content: "";
    position: absolute;
    top: 10px;
    left: 50%;
    width: 40px;
    height: 4px;
    margin-left: -20px;
    border-radius: 99px;
    background: var(--tint-strong);
  }
  :global(:root.phone) .body:last-child,
  :global(:root.phone) .foot {
    padding-bottom: calc(20px + var(--edge-bottom, 0px));
  }
  :global(:root.phone) .sheet.high {
    inset: calc(var(--edge-top, 0px) + 56px) 12px auto;
    width: auto !important;
    margin-inline: auto;
    max-height: calc(100vh - var(--edge-top, 0px) - 72px);
    border-width: 1px;
    border-radius: 26px;
    animation-name: sheet-in;
  }
  :global(:root.phone) .high .head {
    padding-top: 18px;
  }
  :global(:root.phone) .high .head::before {
    content: none;
  }
  :global(:root.phone) .high .body:last-child {
    padding-bottom: 20px;
  }
  @keyframes sheet-rise {
    from { opacity: 0; transform: translate3d(0, 48px, 0); }
  }
  /* A sheet of fixed size (Settings) keeps its frame whatever it shows; its content fills the body
     and scrolls inside itself. */
  .sheet.fixed .body {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
</style>
