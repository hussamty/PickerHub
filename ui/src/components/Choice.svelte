<script lang="ts">
  // A segmented choice: every option visible, the chosen one filled in brand yellow.
  // A radio group is one tab stop; the arrow keys move the choice in reading order.
  import { t } from "../lib/i18n";
  let {
    options,
    value,
    onchange,
    raw = false,
    label = "",
    disabled = false,
    wide = false,
  }: { options: readonly string[]; value: number; onchange: (i: number) => void; raw?: boolean; label?: string; disabled?: boolean; /** Across the whole row, every option as wide as the others. */ wide?: boolean } = $props();
  let group: HTMLElement;
  // Where there is no room for all of them, the row scrolls sideways; the chosen one is never out of sight.
  $effect(() => {
    void value;
    const on = group?.querySelector<HTMLElement>(".on");
    if (!on || group.scrollWidth <= group.clientWidth) return;
    // Only this row moves: `scrollIntoView` would scroll the page to it as well.
    const row = group.getBoundingClientRect(), at = on.getBoundingClientRect();
    if (at.left < row.left) group.scrollLeft += at.left - row.left - 4;
    else if (at.right > row.right) group.scrollLeft += at.right - row.right + 4;
  });
  function key(e: KeyboardEvent) {
    const rtl = getComputedStyle(group).direction === "rtl";
    const step = { ArrowDown: 1, ArrowUp: -1, ArrowRight: rtl ? -1 : 1, ArrowLeft: rtl ? 1 : -1 }[e.key];
    const next = step === undefined ? (e.key === "Home" ? 0 : e.key === "End" ? options.length - 1 : -1) : (value + step + options.length) % options.length;
    if (next < 0) return;
    e.preventDefault();
    onchange(next);
    requestAnimationFrame(() => group.querySelectorAll<HTMLElement>("[role=radio]")[next]?.focus());
  }
</script>

<div class="choice" class:disabled class:wide role="radiogroup" aria-label={label ? t(label) : undefined} aria-disabled={disabled || undefined} bind:this={group}>
  {#each options as option, i}
    <button role="radio" aria-checked={i === value} tabindex={i === (value >= 0 && value < options.length ? value : 0) ? 0 : -1} class:on={i === value} {disabled} onclick={() => onchange(i)} onkeydown={key}>{raw ? option : t(option)}</button>
  {/each}
</div>

<style>
  .choice {
    display: inline-flex;
    flex: none;
    max-width: 100%;
    box-sizing: border-box;
    overflow-x: auto;
    scrollbar-width: none;
    padding: 3px;
    gap: 2px;
    border-radius: 999px;
    background: var(--glass-sheen), var(--glass-control-fill);
    border: 1px solid var(--glass-control-line);
    box-shadow: var(--glass-control-shadow);
  }
  /* The options fill it to the edge, so it stands no taller than the buttons beside it. */
  :global(:root.touch) .choice {
    padding: 0;
  }
  .choice.disabled {
    opacity: 0.5;
  }
  .choice.wide {
    display: flex;
    flex: 0 1 auto;
    width: 100%;
    min-width: 0;
  }
  .wide button {
    flex: 1 0 auto;
  }
  .choice::-webkit-scrollbar {
    display: none;
  }
  button {
    all: unset;
    flex: none;
    min-width: var(--hit);
    min-height: max(32px, var(--hit));
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0 14px;
    border-radius: 999px;
    font-size: var(--text-control);
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
    --focus-offset: 1px;
    transition:
      background-color var(--dur-hover) var(--ease-out),
      color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    button:hover:not(:disabled) {
      background-color: var(--glass-control-hover);
    }
  }
  @media (max-width: 440px) {
    button {
      padding: 0 10px;
    }
  }
  button:active:not(:disabled) {
    box-shadow: var(--glass-pressed-shadow);
  }
  button.on,
  button.on:hover {
    background-color: var(--color-brand);
    color: var(--color-brand-ink);
    font-weight: 600;
  }
  button:disabled {
    cursor: default;
  }
</style>
