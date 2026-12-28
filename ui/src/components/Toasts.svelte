<script lang="ts">
  // News arrives as a toast: a small pane of frosted glass under the title bar, in the corner where
  // reading ends, clear of every page's main buttons. A message that carries a color shows it, and
  // one that can be taken back carries the button. Pointing at a toast holds it. In a narrow window it lies over the page
  // itself, and nothing shines through.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { fly } from "svelte/transition";
  import Icon from "./Icon.svelte";
  const hold = (id: number) => app.pause(id);
  const release = (toast: { id: number; tone?: string }) => toast.tone !== "error" && app.resume(toast.id);
</script>

<!-- Two hidden live regions read the news: politely for information, at once for a failure. The
     visible toasts are one list for the eye and the pointer, and are not themselves announced. -->
<div class="announce" role="status">{#each app.toasts.filter((x) => x.tone !== "error").slice(-1) as toast (toast.id)}{t(toast.text, ...(toast.args ?? []))}{/each}</div>
<div class="announce" role="alert">{#each app.toasts.filter((x) => x.tone === "error").slice(-1) as toast (toast.id)}{t(toast.text, ...(toast.args ?? []))}{/each}</div>
<div class="toasts" role="region" aria-label={t("الرسائل")}>
  {#each app.toasts as toast (toast.id)}
    <div role="group" aria-label={t("رسالة")} class="toast glass glass-thick glass-floating" class:glass-opaque={app.compact} class:error={toast.tone === "error"} transition:fly={{ y: -12, duration: app.motion ? 240 : 0, easing: (k) => 1 - Math.pow(1 - k, 3) }}
      onpointerenter={() => hold(toast.id)} onpointerleave={() => release(toast)} onfocusin={() => hold(toast.id)} onfocusout={() => release(toast)}>
      {#if toast.color}<span class="chip" style:background={toast.color}></span>{/if}
      <span class="text">{t(toast.text, ...(toast.args ?? []))}</span>
      {#if toast.action}
        {@const action = toast.action}
        <button class="act" onclick={() => { app.dismiss(toast.id); action.run(); }}>{t(action.label)}</button>
      {/if}
      <button class="shut" onclick={() => app.dismiss(toast.id)} title={t("إخفاء الرسالة")} aria-label={t("إخفاء الرسالة")}><Icon name="x" size={14} /></button>
    </div>
  {/each}
</div>

<style>
  .announce {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .toasts {
    position: fixed;
    inset-inline-end: 20px;
    top: 76px;
    z-index: var(--z-toast);
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
    pointer-events: none;
  }
  .toast {
    color: var(--ink);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 6px 6px 16px;
    min-height: 44px;
    box-sizing: border-box;
    border-radius: 16px;
    font-size: var(--text-control);
    font-weight: 500;
    max-width: min(440px, calc(100vw - 40px));
    pointer-events: auto;
  }
  :global([dir="rtl"]) .toast {
    padding: 6px 16px 6px 6px;
  }
  .toast.error {
    border-color: var(--danger);
    color: var(--danger);
  }
  .text {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .chip {
    width: 18px;
    height: 18px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
    flex: none;
  }
  .act,
  .shut {
    all: unset;
    box-sizing: border-box;
    flex: none;
    display: inline-grid;
    place-items: center;
    min-height: 32px;
    border-radius: 11px;
    cursor: pointer;
    --focus-offset: -2px;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  .act {
    padding-inline: 12px;
    font-weight: 600;
    background: var(--tint-strong);
  }
  .shut {
    width: 32px;
    color: var(--muted);
  }
  .act:hover,
  .shut:hover {
    background: var(--glass-control-hover);
  }
</style>
