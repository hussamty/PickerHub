<script lang="ts">
  // News arrives as a toast: a small pane of frosted glass rising from the bottom corner where
  // reading starts. A message that carries a color shows it. Pointing at the toast holds it.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { fly } from "svelte/transition";
</script>

<!-- Two hidden live regions read the news: politely for information, at once for a failure. The
     visible toasts are one list for the eye and the pointer, and are not themselves announced. -->
<div class="announce" role="status">{#each app.toasts.filter((x) => x.tone !== "error").slice(-1) as toast (toast.id)}{t(toast.text, ...(toast.args ?? []))}{/each}</div>
<div class="announce" role="alert">{#each app.toasts.filter((x) => x.tone === "error").slice(-1) as toast (toast.id)}{t(toast.text, ...(toast.args ?? []))}{/each}</div>
<div class="toasts">
  {#each app.toasts as toast (toast.id)}
    <button onpointerenter={() => app.pause(toast.id)} onpointerleave={() => toast.tone !== "error" && app.resume(toast.id)} onfocus={() => app.pause(toast.id)} onblur={() => toast.tone !== "error" && app.resume(toast.id)} onclick={() => app.dismiss(toast.id)} class="toast glass glass-thick glass-floating glass-interactive" class:error={toast.tone === "error"} transition:fly={{ y: 16, duration: app.motion ? 240 : 0, easing: (k) => 1 - Math.pow(1 - k, 3) }}>
      {#if toast.color}<span class="chip" style:background={toast.color}></span>{/if}
      <span>{t(toast.text, ...(toast.args ?? []))}</span>
    </button>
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
    inset-inline-start: 76px;
    margin-inline-start: 0;
    bottom: 20px;
    z-index: var(--z-toast);
    display: flex;
    flex-direction: column;
    gap: 8px;
    pointer-events: none;
  }
  .toast {
    color:var(--ink); cursor:pointer;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    border-radius: 16px;
    font-size: var(--text-control);
    font-weight: 500;
    max-width: 420px;
    pointer-events: auto;
  }
  .toast.error {
    border-color: var(--danger);
    color: var(--danger);
  }
  .chip {
    width: 18px;
    height: 18px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
    flex: none;
  }
</style>
