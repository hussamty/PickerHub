<script lang="ts">
  // Everything that opens over the page lives in one layer inside the window,
  // so it can be real glass over the page and follow the theme.
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n";
  import { usingKeyboard } from "../lib/modality";
  import Icon from "./Icon.svelte";

  let {
    title,
    onclose,
    width = 460,
    height,
    children,
  }: { title: string; onclose: () => void; width?: number; height?: number; children: Snippet } = $props();
  let panel: HTMLElement;
  const id = `sheet-${Math.random().toString(36).slice(2, 8)}`;
  // The first control takes focus. On close, a keyboard user is taken back to what opened the sheet;
  // after a click focus is let go, so it does not linger (with a ring, in WebKit) on that button.
  $effect(() => {
    const opener = document.activeElement as HTMLElement | null;
    const focusable = panel?.querySelector<HTMLElement>("input, button:not(.close), select, textarea");
    focusable?.focus();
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

<div class="scrim" onclick={onclose} aria-hidden="true"></div>
<div
  class="sheet glass"
  role="dialog"
  aria-modal="true"
  aria-labelledby={id}
  tabindex="-1"
  bind:this={panel}
  class:fixed={height !== undefined}
  style:width="min({width}px, calc(100vw - 48px))"
  style:height={height === undefined ? undefined : `min(${height}px, calc(100vh - 80px))`}
  onkeydown={keys}
>
  <div class="head">
    <h2 {id}>{title}</h2>
    <button class="round close" onclick={onclose} aria-label={t("إغلاق")}><Icon name="x" size={16} /></button>
  </div>
  <div class="body scroll">{@render children()}</div>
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
    background: var(--glass-sheen), var(--canvas);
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
  /* A sheet of fixed size (Settings) keeps its frame whatever it shows; its content fills the body
     and scrolls inside itself. */
  .sheet.fixed .body {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
</style>
