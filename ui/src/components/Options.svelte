<script lang="ts">
  // One of a few choices, each on a row of its own with its full name: what a segmented choice (Choice.svelte) has no
  // room for in a narrow window. One tab stop; the arrow keys move the choice.
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  let { label, options, value, onchange }: { label: string; options: readonly string[]; value: number; onchange: (i: number) => void } = $props();
  const id = `options-${Math.random().toString(36).slice(2, 8)}`;
  let group: HTMLElement;
  function key(e: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    const next = step === undefined ? (e.key === "Home" ? 0 : e.key === "End" ? options.length - 1 : -1) : (value + step + options.length) % options.length;
    if (next < 0) return;
    e.preventDefault();
    onchange(next);
    requestAnimationFrame(() => group.querySelectorAll<HTMLElement>("[role=radio]")[next]?.focus());
  }
</script>

<div>
  <h3 class="eyebrow" {id}>{t(label)}</h3>
  <div class="options" role="radiogroup" aria-labelledby={id} bind:this={group}>
    {#each options as option, i}
      <button role="radio" aria-checked={i === value} tabindex={i === Math.max(0, value) ? 0 : -1} class:on={i === value} onclick={() => onchange(i)} onkeydown={key}>
        <span>{t(option)}</span>{#if i === value}<Icon name="check" size={18} />{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  h3 {
    margin-bottom: 6px;
  }
  .options {
    display: grid;
    border-radius: 16px;
    border: 1px solid var(--line);
    overflow: hidden;
  }
  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    --tall: 50px;
    min-height: var(--tall);
    padding: 6px 16px;
    font-size: var(--text-body);
    text-align: start;
    cursor: pointer;
    --focus-offset: -3px;
  }
  button + button {
    border-top: 1px solid var(--line);
  }
  .on {
    font-weight: 600;
    background: var(--tint);
  }
  @media (hover: hover) and (pointer: fine) {
    button:hover {
      background: var(--tint);
    }
  }
</style>
