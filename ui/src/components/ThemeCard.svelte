<script lang="ts">
  // A theme as a card: both modes as one small landscape, the colors it came from, and how its contrast stands.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { MODES, health } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";
  let { theme: d, disabled = false, onclick }: { theme: ThemeDocument; disabled?: boolean; onclick: () => void } = $props();
  const h = $derived(health(d));
  const day = (iso: string) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleDateString(app.language === "ar" ? "ar" : "en", { dateStyle: "medium" });
  };
</script>

<button class="theme glass" {disabled} {onclick}>
  <span class="cover" aria-hidden="true" data-specimen>
    {#each MODES as mode}
      {@const r = d.modes[mode]}
      <svg viewBox="0 0 160 100" preserveAspectRatio="xMidYMid slice" style:background={r.background.hex}>
        <circle cx="106" cy="44" r="30" fill={r.accent.hex} />
        <path d="M0 90Q50 20 89 60T160 42V100H0Z" fill={r.primary.hex} />
        <path d="M0 55C26 29 64 100 160 65V100H0Z" fill={r.text.hex} />
      </svg>
    {/each}
  </span>
  <span class="strip" aria-hidden="true">{#each d.primitives as p}<i style:background={p.hex}></i>{/each}</span>
  <span class="caption">
    <strong dir="auto">{d.name}</strong>
    <span class="muted small meta"><span dir="auto">{d.source.label}</span>{#if !app.compact}<span>· {day(d.updatedAt)}</span>{/if}</span>
    <span class="small health" class:fail={h.failing > 0}>
      <Icon name={h.failing ? "alert-triangle" : "circle-check"} size={15} />
      {h.failing ? t("ألوان غير واضحة معاً: {0}", h.failing) : t("كل الألوان واضحة معاً")}
    </span>
  </span>
</button>

<style>
  .theme { display: grid; grid-template-columns: minmax(0,1fr); width: 100%; overflow: hidden; text-align: start; cursor: pointer; border-radius: 17px; transition: border-color var(--dur-hover); }
  .theme:hover { border-color: var(--ink); }
  .cover { display: flex; overflow: hidden; }
  .cover svg { width: 50%; height: 100px; transition: width var(--dur-enter) var(--ease-out); }
  .theme:is(:hover,:focus-visible) svg:first-child { width: 38%; }
  .theme:is(:hover,:focus-visible) svg:last-child { width: 62%; }
  .caption { display: grid; grid-template-columns: minmax(0,1fr); gap: 4px; padding: 14px 16px; }
  strong { font-size: var(--text-title); font-weight: 600; }
  .meta { display: flex; gap: 0.5ch; }
  .meta > :first-child { overflow: hidden; text-overflow: ellipsis; }
  .meta > :nth-child(2) { flex: none; }
  .caption .health { white-space: normal; margin-top: 8px; }
  .health.fail :global(.icon) { color: var(--danger); }
  .theme:disabled { cursor: default; }
  .strip { display: flex; height: 14px; }
  .strip i { flex: 1; }
  .small { font-size: var(--text-label); }
  /* Two to a row in a narrow window: the picture's name without the date. */
  :global(:root.compact) .caption { padding: 12px 13px; }
  :global(:root.compact) .caption .health { flex-wrap: nowrap; gap: 6px; margin-top: 4px; font-size: var(--text-caption); line-height: 1.65; }
  :global(:root.compact) .health :global(.icon) { flex: none; }
  .caption > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .health { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
</style>
