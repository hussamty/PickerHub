<script lang="ts">
  // What the text is: its size and weight decide which WCAG requirement holds.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import Choice from "./Choice.svelte";
  const WEIGHTS = ["400", "500", "600", "700"] as const;
  const tools = app.tools;
</script>

<label class="slider-row">
  <span class="muted">{t("حجم النص")}</span>
  <input type="range" min="12" max="48" bind:value={tools.textSize} />
  <span class="code val">{tools.textSize}px</span>
</label>
<div class="weight-row">
  <span class="muted">{t("سُمك الخط")}</span>
  <Choice options={WEIGHTS} raw value={Math.max(0, WEIGHTS.indexOf(String(tools.weight) as (typeof WEIGHTS)[number]))} onchange={(i) => (tools.weight = Number(WEIGHTS[i]))} label="سُمك الخط" />
</div>

<style>
  .slider-row {
    display: grid;
    grid-template-columns: 84px 1fr 44px;
    align-items: center;
    gap: 10px;
    font-size: var(--text-label);
  }
  .val {
    text-align: end;
  }
  .weight-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    font-size: var(--text-label);
  }
</style>
