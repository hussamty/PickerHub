<script lang="ts">
  import { t } from "../lib/i18n";
  import { forge } from "../lib/forge.svelte";
  import { MODES, MODE_NAMES } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import Choice from "./Choice.svelte";
  import ForgePreview from "./ForgePreview.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  const screens = ["لوحة المتابعة", "نموذج", "المتجر", "قراءة بلغتين"];
  let screen = $state(0);
  let compare = $state(false);
  const modes = $derived(compare ? MODES : [forge.mode]);
  // One interaction drives both panes. Nothing here is written to the library.
  let sample = $state({ month: 5, lastYear: true, email: "", digest: true, submitted: false, quantity: 1, added: false, large: false, saved: false });
</script>

<section class="studio" aria-label={t("معاينة تفاعلية")}>
  <div class="tools">
    <Choice options={screens} value={screen} onchange={(i) => (screen = i)} label="الواجهة النموذجية" />
    <Choice options={["فاتح", "داكن", "مقارنة"]} value={compare ? 2 : MODES.indexOf(forge.mode)}
      onchange={(i) => { compare = i === 2; if (!compare) forge.mode = MODES[i]; }} label="الوضع" />
  </div>
  <p class="muted">{t("جرّب عناصر الواجهة ببيانات تجريبية. لا تُحفظ تفاعلاتك.")}</p>
  <div class="views" class:compare>
    {#each modes as mode (mode)}
      <div>
        {#if compare}<h3>{t(MODE_NAMES[mode])}</h3>{/if}
        <ForgePreview roles={theme.modes[mode]} {mode} {screen} bind:state={sample} />
      </div>
    {/each}
  </div>
</section>

<style>
  .studio { container-type: inline-size; }
  .tools { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 10px; }
  p { margin: 10px 0 16px; font-size: var(--text-label); }
  h3 { margin-bottom: 10px; font-weight: 600; }
  .views { display: grid; grid-template-columns: minmax(0, 1fr); gap: 16px; }
  @container (min-width: 710px) {
    .compare { grid-template-columns: repeat(2,minmax(0,1fr)); }
  }
</style>
