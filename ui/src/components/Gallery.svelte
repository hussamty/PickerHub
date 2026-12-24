<script lang="ts">
  // Every palette, open to everyone: a wall of posters that narrows by words, mood, use, hue, weight,
  // edition, or a color the palette should have.
  import { app } from "../lib/app.svelte";
  import { FAMILIES, MOOD_LABELS, USE_LABELS, collection, words } from "../lib/collection.svelte";
  import { NO_FILTERS, filtered, find, type Filters } from "../lib/gallery";
  import { t, tr } from "../lib/i18n";
  import type { CollectionPalette } from "../lib/types";
  import ColorField from "./ColorField.svelte";
  import Icon from "./Icon.svelte";
  import PosterCard from "./PosterCard.svelte";
  import Select from "./Select.svelte";

  let { filters, onfilter, onopen, onsave, onarchive }: { filters: Filters; onfilter: (f: Filters) => void; onopen: (p: CollectionPalette) => void; onsave: (p: CollectionPalette) => void; onarchive?: () => void } = $props();
  const PAGE = 24;
  let shown = $state(PAGE);
  let end = $state<HTMLElement>();
  const set = $derived(collection.set!);
  // A tag's words in both languages, whichever one the interface speaks.
  const NAMES: Record<string, string> = { ...MOOD_LABELS, ...USE_LABELS, ...Object.fromEntries(FAMILIES.map(([key, label]) => [key, label])) };
  const both = (tag: string) => `${NAMES[tag] ?? ""} ${tr("en", NAMES[tag] ?? "")} ${tag}`;
  const results = $derived(find(set.palettes, filters, set.editions, both));
  const change = (f: Partial<Filters>) => {
    shown = PAGE;
    onfilter({ ...filters, ...f });
  };
  const toggle = (key: "mood" | "family", value: string) => change({ [key]: filters[key] === value ? "" : value });
  const WEIGHTS = ["", "light", "mid", "deep"];
  const saved = $derived(new Set(app.ws!.palettes.map((p) => p.colors.map((c) => c.hex.toUpperCase()).join())));

  // More posters as the end of the wall comes near.
  $effect(() => {
    if (!end) return;
    const watch = new IntersectionObserver((e) => e[0].isIntersecting && shown < results.length && (shown += PAGE), { rootMargin: "600px" });
    watch.observe(end);
    return () => watch.disconnect();
  });
</script>

<div class="glass card filters">
  <div class="line">
    <label class="search"><Icon name="search" size={17} /><input value={filters.query} oninput={(e) => change({ query: e.currentTarget.value })} placeholder={t("اسم أو مزاج أو لون")} aria-label={t("بحث في المعرض")} maxlength="80" /></label>
    <Select options={[t("كل الاستخدامات"), ...set.uses.map((u) => t(USE_LABELS[u]))]} raw value={set.uses.indexOf(filters.use) + 1} onchange={(i) => change({ use: set.uses[i - 1] ?? "" })} label={t("الاستخدام")} />
    <Select options={["كل الدرجات", "فاتحة", "متوسطة", "عميقة"]} value={WEIGHTS.indexOf(filters.weight)} onchange={(i) => change({ weight: WEIGHTS[i] })} label={t("الدرجة")} />
    <Select options={[t("كل الإصدارات"), ...set.editions.map((e) => words(e.name))]} raw value={set.editions.findIndex((e) => e.id === filters.edition) + 1} onchange={(i) => change({ edition: set.editions[i - 1]?.id ?? "" })} label={t("الإصدار")} />
    {#if onarchive}<button class="round" onclick={onarchive} title={t("أرشيفي")} aria-label={t("أرشيفي")}><Icon name="archive" size={18} /></button>{/if}
  </div>
  <div class="moods" role="group" aria-label={t("المزاج")}>
    {#each set.moods as mood (mood)}<button class:on={filters.mood === mood} aria-pressed={filters.mood === mood} onclick={() => toggle("mood", mood)}>{t(MOOD_LABELS[mood])}</button>{/each}
  </div>
  <div class="line hues">
    <div class="dots" role="group" aria-label={t("لون القائد")}>
      {#each FAMILIES as [key, label, hex] (key)}<button class:on={filters.family === key} aria-pressed={filters.family === key} onclick={() => toggle("family", key)} title={t(label)} aria-label={t(label)}><i style:background={hex}></i></button>{/each}
    </div>
    <div class="near"><span>{t("فيها لون قريب من")}</span><ColorField hex={filters.near} label="فيها لون قريب من" optional onchange={(near) => change({ near })} /></div>
  </div>
</div>

<p class="count" role="status"><span>{t(results.length === 1 ? "لوحة واحدة" : "اللوحات: {0}", results.length)}</span>
  {#if filtered(filters)}<button class="link" onclick={() => change(NO_FILTERS)}>{t("مسح التصفية")}</button>{/if}
  {#if filters.edition}{@const e = set.editions.find((x) => x.id === filters.edition)}{#if e}<span class="muted">{words(e.note)}</span>{/if}{/if}
</p>

{#if results.length}
  <div class="wall">
    {#each results.slice(0, shown) as p (p.id)}<PosterCard palette={p} saved={saved.has(p.colors.join())} onopen={() => onopen(p)} onsave={() => onsave(p)} />{/each}
  </div>
  <div bind:this={end} class="end"></div>
{:else}
  <div class="glass card none"><p><b>{t("لا لوحة بهذه الصفات.")}</b></p><p class="muted">{t("خفّف التصفية، أو اختر لوناً أقرب إلى ما تريد.")}</p></div>
{/if}

<style>
  .filters {
    display: grid;
    gap: 14px;
    padding: 16px 18px;
    position: relative;
    z-index: 3;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .search {
    flex: 1 1 220px;
    display: flex;
    align-items: center;
    gap: 9px;
    height: var(--control-height);
    padding: 0 14px;
    border-radius: 99px;
    box-shadow: inset 0 0 0 1px var(--glass-control-line);
    color: var(--muted);
  }
  .search:focus-within {
    box-shadow: inset 0 0 0 2px var(--focus);
  }
  .search input {
    flex: 1;
    min-width: 0;
    background: none;
    border: 0;
    outline: 0;
    color: var(--ink);
    font-size: var(--text-body);
  }
  .moods {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }
  .moods button {
    min-height: 34px;
    padding: 0 14px;
    border-radius: 99px;
    font-size: var(--text-label);
    box-shadow: inset 0 0 0 1px var(--glass-control-line);
  }
  .moods button:hover {
    background: var(--tint);
  }
  .moods .on {
    background: var(--color-brand);
    color: var(--color-brand-ink);
    font-weight: 600;
    box-shadow: none;
  }
  .hues {
    justify-content: space-between;
  }
  .dots {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
  }
  .dots button {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
  }
  .dots i {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    box-shadow: 0 0 0 1px var(--line);
    transition: transform var(--dur-press) var(--ease-out);
  }
  .dots button:hover i {
    transform: scale(1.12);
  }
  .dots .on {
    box-shadow: inset 0 0 0 2px var(--accent-stroke);
  }
  .near {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: var(--text-label);
    color: var(--muted);
  }
  .count {
    display: flex;
    align-items: baseline;
    gap: 14px;
    margin: 18px 4px 12px;
    font-size: var(--text-label);
  }
  .link {
    font-weight: 600;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .wall {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
    gap: 22px 18px;
  }
  @media (max-width: 760px) {
    .wall {
      grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
      gap: 20px 14px;
    }
  }
  .end {
    height: 1px;
  }
  .none {
    padding: 34px;
    text-align: center;
  }
</style>
