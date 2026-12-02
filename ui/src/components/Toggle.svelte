<script lang="ts">
  import { t } from "../lib/i18n";
  let { label, hint = "", checked, onchange }: { label: string; hint?: string; checked: boolean; onchange: (v: boolean) => void } = $props();
</script>

<label class="toggle">
  <span class="text">
    <span>{t(label)}</span>
    {#if hint}<small class="muted">{t(hint)}</small>{/if}
  </span>
  <input type="checkbox" role="switch" {checked} onchange={(e) => onchange((e.currentTarget as HTMLInputElement).checked)} />
  <span class="track" aria-hidden="true"><span class="thumb"></span></span>
</label>

<style>
  .toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 44px;
    cursor: pointer;
  }
  .text {
    display: flex;
    flex-direction: column;
  }
  small {
    font-size: var(--text-label);
    line-height: 1.6;
  }
  input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .track {
    position: relative;
    flex: none;
    width: 44px;
    height: 26px;
    border-radius: 999px;
    background: var(--glass-sheen), var(--glass-control-fill);
    border: 1px solid var(--glass-control-line);
    box-shadow: var(--glass-control-shadow);
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  .thumb {
    position: absolute;
    top: 3px;
    inset-inline-start: 3px;
    width: 18px;
    height: 18px;
    border-radius: 999px;
    background: var(--ink);
    transition: transform var(--dur-menu) var(--ease-out), background-color var(--dur-hover) var(--ease-out);
  }
  input:checked + .track {
    background: var(--color-brand);
  }
  @media (hover: hover) and (pointer: fine) {
    .toggle:hover input:not(:checked) + .track {
      background-color: var(--glass-control-hover);
    }
  }
  .toggle:active .track {
    box-shadow: var(--glass-pressed-shadow);
  }
  input:checked + .track .thumb {
    transform: translateX(18px);
    background: var(--color-brand-ink);
  }
  :global([dir="rtl"]) input:checked + .track .thumb {
    transform: translateX(-18px);
  }
  :global(:root.keyboard) input:focus-visible + .track {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
