<script lang="ts">
  // One color, the same way in every tool: its swatch opens the spectrum, the palette and the
  // eyedropper, and the field takes any color CSS can write, plus HSV and CMYK. What the field had to
  // change, or suspects, is said beneath it (lib/typed.ts).
  //
  // `oninput` follows every step of a drag, for a live preview; `onchange` is the color to keep.
  import { t } from "../lib/i18n";
  import { app } from "../lib/app.svelte";
  import { readTyped, type Note } from "../lib/typed";
  import ColorNotes from "./ColorNotes.svelte";
  import ColorPopover from "./ColorPopover.svelte";

  let {
    hex,
    label,
    onchange,
    oninput,
    behind = app.contrastBg,
    optional = false,
    disabled = false,
    raw = false,
    id,
    grow = false,
  }: {
    /** Empty only with `optional`. */
    hex: string;
    label: string;
    onchange: (hex: string) => void;
    oninput?: (hex: string) => void;
    /** What a see-through color is blended on. */
    behind?: string;
    optional?: boolean;
    disabled?: boolean;
    /** `label` is shown as it is, not translated. */
    raw?: boolean;
    id?: string;
    grow?: boolean;
  } = $props();
  const name = $derived(raw ? label : t(label));
  let text = $state<string | null>(null);
  let bad = $state(false);
  let notes = $state<Note[]>([]);
  let anchor = $state<DOMRect | null>(null);
  let box: HTMLElement;
  // Notes belong to the color they were made for.
  let noted = "";
  $effect(() => {
    if (hex !== noted) notes = [];
  });

  function keep(value: string, about: Note[] = []) {
    text = null;
    bad = false;
    noted = value;
    notes = about;
    if (value !== hex) onchange(value);
  }
  function commit() {
    if (text === null) return;
    if (!text.trim() && optional) return keep("");
    const typed = readTyped(text, behind);
    if (typed) keep(typed.hex, typed.notes);
    else bad = true;
  }
</script>

<div class="wrap" class:grow>
  <div class="box" class:bad class:disabled bind:this={box}>
    <button type="button" class="swatch" class:none={!hex} style:background={hex || undefined} {disabled} onclick={() => (anchor = box.getBoundingClientRect())} title={t("اختيار لون")} aria-label="{t('اختيار لون')}: {name}" aria-haspopup="dialog" aria-expanded={anchor !== null}></button>
    <input {id} class="code" dir="ltr" value={text ?? hex} {disabled} maxlength="160" spellcheck="false" autocomplete="off" aria-label={name} aria-invalid={bad || undefined} placeholder={optional ? "—" : ""}
      oninput={(e) => { text = e.currentTarget.value; bad = false; }}
      onfocus={(e) => e.currentTarget.select()}
      onchange={commit}
      onblur={commit}
      onkeydown={(e) => {
        if (e.key === "Enter") { e.preventDefault(); commit(); }
        if (e.key === "Escape" && text !== null) { e.stopPropagation(); text = null; bad = false; }
      }} />
  </div>
  {#if bad}<p class="wrong" role="alert">{t("قيمة لون غير صالحة")}</p>{/if}
  <ColorNotes {notes} onpick={(value) => keep(value)} />
</div>
{#if anchor}
  <ColorPopover hex={hex || app.ws!.color} {label} {anchor} oninput={(value) => { text = null; oninput?.(value); }} onchange={(value) => keep(value)} onclose={() => (anchor = null)} />
{/if}

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .wrap.grow {
    flex: 1;
  }
  .box {
    display: flex;
    align-items: center;
    gap: 6px;
    box-sizing: border-box;
    min-height: max(42px, var(--hit));
    min-width: 142px;
    padding: 5px;
    padding-inline-end: 12px;
    border-radius: 14px;
    border: 1px solid var(--glass-control-line);
    background: var(--glass-control-fill);
    box-shadow: inset 1px 1px 0 var(--glass-light), inset 0 1px 3px var(--glass-contact);
    direction: ltr;
    transition: border-color var(--dur-hover) var(--ease-out);
  }
  .box:focus-within {
    border-color: var(--accent-stroke);
  }
  .box.bad {
    border-color: var(--danger);
  }
  .box.disabled {
    opacity: 0.45;
  }
  .swatch {
    all: unset;
    flex: none;
    width: 30px;
    height: 30px;
    border-radius: 10px;
    box-shadow: inset 0 0 0 1px var(--line);
    cursor: pointer;
    transition: transform var(--dur-press) var(--ease-out);
  }
  .swatch:active {
    transform: scale(0.94);
  }
  /* A finger's target is the whole end of the field, not the chip alone. */
  :global(:root.touch) .swatch {
    position: relative;
  }
  :global(:root.touch) .swatch::after {
    content: "";
    position: absolute;
    inset: -8px;
  }
  /* No color yet: a slash, so an empty role never reads as white or black. */
  .swatch.none {
    background: linear-gradient(135deg, transparent calc(50% - 1px), var(--danger) calc(50% - 1px) calc(50% + 1px), transparent calc(50% + 1px));
  }
  input {
    all: unset;
    flex: 1;
    min-width: 0;
    width: 9ch;
    font-family: var(--font-mono);
    font-size: var(--text-control);
    cursor: text;
    /* As tall as the box, over its padding: a press anywhere beside the chip is in the field. */
    align-self: stretch;
    margin-block: -5px;
  }
  .wrong {
    margin: 0;
    font-size: var(--text-label);
    color: var(--danger);
  }
</style>
