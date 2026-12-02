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
  }: { options: readonly string[]; value: number; onchange: (i: number) => void; raw?: boolean; label?: string; disabled?: boolean } = $props();
  let group: HTMLElement;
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

<div class="choice" class:disabled role="radiogroup" aria-label={label ? t(label) : undefined} aria-disabled={disabled || undefined} bind:this={group}>
  {#each options as option, i}
    <button role="radio" aria-checked={i === value} tabindex={i === (value >= 0 && value < options.length ? value : 0) ? 0 : -1} class:on={i === value} {disabled} onclick={() => onchange(i)} onkeydown={key}>{raw ? option : t(option)}</button>
  {/each}
</div>

<style>
  .choice {
    display: inline-flex;
    flex-wrap: wrap;
    padding: 3px;
    gap: 2px;
    border-radius: 999px;
    background: var(--glass-sheen), var(--glass-control-fill);
    border: 1px solid var(--glass-control-line);
    box-shadow: var(--glass-control-shadow);
  }
  .choice.disabled {
    opacity: 0.5;
  }
  button {
    all: unset;
    min-height: 32px;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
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
