<script lang="ts">
  // The license a reviewed open font comes with, as its publisher wrote it.
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import type { AppError, FontCandidate } from "../lib/types";
  import Sheet from "./Sheet.svelte";

  let { candidate, onclose }: { candidate: FontCandidate; onclose: () => void } = $props();
  let text = $state("");
  let error = $state.raw<AppError | null>(null);
  $effect(() => {
    ipc
      .fontLicense(candidate.faceId)
      .then((s) => (text = s))
      .catch((e) => (error = e));
  });
</script>

<Sheet title={t("رخصة {0}", candidate.family)} {onclose} width={720}>
  <p class="muted prose" dir="auto">{candidate.license.copyright}</p>
  <p>{t("مجاني، ورخصته مؤكدة")} · <span class="code">{candidate.license.identifier}</span></p>
  {#if error}
    <p role="alert">{t(error.message)}</p>
  {:else}
    <!-- A scrolling region is reached from the keyboard, so it can be scrolled without a pointer. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <pre class="code scroll" dir="ltr" tabindex="0" role="region" aria-label={t("نص الرخصة")}>{text}</pre>
  {/if}
</Sheet>

<style>
  p { font-size: var(--text-label); overflow-wrap: anywhere; }
  pre { margin: 0; height: clamp(200px, 50vh, 460px); overflow: auto; padding: 16px 18px; border-radius: 12px; border: 1px solid var(--line); background: var(--canvas); font-size: var(--text-caption); line-height: 1.6; white-space: pre-wrap; user-select: text; }
</style>
