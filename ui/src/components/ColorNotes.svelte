<script lang="ts">
  // What a color field changed or suspected about typed text (lib/typed.ts), with the other reading
  // one press away.
  import { t } from "../lib/i18n";
  import type { Note } from "../lib/typed";
  let { notes, onpick }: { notes: Note[]; onpick: (hex: string) => void } = $props();
</script>

{#if notes.length}
  <div class="notes" role="status">
    {#each notes as note}
      <p>
        <span>{t(note.text, ...(note.args ?? []))}</span>
        {#if note.label && note.hex}
          {@const hex = note.hex}
          <button type="button" onclick={() => onpick(hex)}><span class="chip" style:background={hex} aria-hidden="true"></span>{t(note.label, ...(note.labelArgs ?? []))}</button>
        {/if}
      </p>
    {/each}
  </div>
{/if}

<style>
  .notes {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: var(--text-label);
  }
  p {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    color: var(--muted);
  }
  button {
    all: unset;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 28px;
    color: var(--ink);
    font-weight: 600;
    text-decoration: underline;
    text-decoration-color: var(--accent-stroke);
    text-underline-offset: 4px;
    cursor: pointer;
    border-radius: 6px;
  }
  .chip {
    width: 14px;
    height: 14px;
    border-radius: 5px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
</style>
