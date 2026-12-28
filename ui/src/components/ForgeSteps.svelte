<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { forge } from "../lib/forge.svelte";
  import Icon from "./Icon.svelte";

  const steps = ["إضافة صورة", "اختيار الألوان", "تعديل المظهر"];
  const current = $derived(forge.draft ? 1 : !forge.busy && app.ws?.themes?.some((d) => d.id === forge.themeId) ? 2 : 0);
</script>

<ol aria-label={t("خطوات إنشاء المظهر")}>
  {#each steps as step, i}
    <li class:done={i < current} aria-current={i === current ? "step" : undefined}>
      <span aria-hidden="true">{#if i < current}<Icon name="check" size={15} />{:else}{i + 1}{/if}</span>
      <b>{t(step)}</b>
    </li>
  {/each}
</ol>

<style>
  ol, li { display: flex; align-items: center; }
  ol { margin-inline-start: auto; flex-wrap: wrap; gap: 6px 0; font-size: var(--text-label); font-weight: 500; }
  li { color: var(--muted); gap: 8px; white-space: nowrap; }
  li + li::before { content: ""; width: clamp(20px, 4vw, 60px); margin-inline: 12px 4px; height: 1px; background: var(--glass-control-line); }
  .done + li::before { background: var(--ink); }
  span { border-radius: 50%; border: 1px solid var(--glass-control-line); width: 28px; height: 28px; display: grid; place-items: center; }
  [aria-current] { color: var(--ink); font-weight: 700; }
  [aria-current] span { background: var(--color-brand); color: var(--color-brand-ink); }
  .done span { background: var(--ink); color: var(--canvas); }
  b { font-weight: inherit; }
  /* A narrow window names the step you are on and numbers the others. */
  @media (max-width: 640px) {
    ol { flex-wrap: nowrap; margin-inline-start: 0; }
    li:not([aria-current]) b { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    li + li::before { width: 18px; margin-inline: 8px 0; }
  }
</style>
