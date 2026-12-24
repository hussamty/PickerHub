<script lang="ts">
  // One way to make a pair pass: how it looks, what changes, and the ratio it reaches.
  import { ratioText } from "../lib/contrast";
  let { bg, fg, glyph = "Aa", label, detail, ratio, onclick }: { bg: string; fg: string; glyph?: string; /** Already translated, like `detail`. */ label: string; detail: string; ratio: number; onclick: () => void } = $props();
</script>

<button class="way" {onclick}>
  <span class="sample" style:background={bg} style:color={fg} aria-hidden="true" data-specimen>{glyph}</span>
  <span class="about"><strong>{label}</strong><span class="code" dir="ltr">{detail}</span></span>
  <span class="code reach">{ratioText(ratio)}</span>
</button>

<style>
  .way {
    all: unset;
    box-sizing: border-box;
    display: grid;
    grid-template-columns: 44px 1fr auto;
    align-items: center;
    gap: 10px;
    padding: 7px 12px 7px 7px;
    border-radius: 14px;
    border: 1px solid var(--glass-control-line);
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  :global([dir="rtl"]) .way {
    padding: 7px 7px 7px 12px;
  }
  .way:hover {
    background: var(--glass-control-hover);
  }
  .sample {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 10px;
    font-weight: 600;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .about {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.5;
  }
  .about strong {
    font-weight: 600;
    font-size: var(--text-control);
  }
  .about .code {
    align-self: flex-start;
    color: var(--muted);
    font-size: var(--text-caption);
  }
  .reach {
    font-size: var(--text-label);
  }
</style>
