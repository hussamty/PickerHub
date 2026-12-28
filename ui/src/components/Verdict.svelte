<script lang="ts">
  // The answer of a contrast check: one mark, one sentence, one number, and what was asked for.
  import { ratioText } from "../lib/contrast";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  let { pass, detail, ratio, needs }: { pass: boolean; /** Already translated. */ detail: string; ratio: number; needs: number } = $props();
</script>

<div class="verdict" class:fail={!pass} role="status">
  <span class="mark"><Icon name={pass ? "check" : "x"} size={22} /></span>
  <div class="words">
    <h3>{t(pass ? "واضح بما يكفي" : "غير واضح بما يكفي")}</h3>
    <p>{detail}</p>
  </div>
  <div class="measure">
    <strong class="ratio code">{ratioText(ratio)}</strong>
    <span class="muted">{t("المطلوب {0}", `${needs}:1`)}</span>
  </div>
</div>

<style>
  .verdict {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px 14px;
    padding: 14px 16px;
    border-radius: 18px;
    background: var(--tint);
    border: 1px solid var(--line);
  }
  .mark {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 14px;
    background: var(--color-brand);
    color: var(--color-brand-ink);
    flex: none;
  }
  .fail .mark {
    background: none;
    border: 2px solid var(--danger);
    box-sizing: border-box;
    color: var(--danger);
  }
  .words {
    flex: 1;
    min-width: 120px;
  }
  .words h3,
  .words p {
    margin: 0;
  }
  .words h3 {
    font-size: var(--text-title);
    font-weight: 600;
  }
  .words p,
  .measure span {
    font-size: var(--text-label);
  }
  .measure {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }
  .ratio {
    font-size: 34px;
    line-height: 1.15;
  }
  :global(:root.compact) .verdict {
    gap: 12px;
    padding: 12px 14px;
  }
  :global(:root.compact) .ratio {
    font-size: 27px;
  }
</style>
