<script lang="ts">
  // Every palette, open to everyone: a wall of posters that narrows by words, mood, use, hue, weight,
  // edition, or a color the palette should have. A narrow window shows the words and the moods, and keeps
  // the rest in a sheet, so that the posters begin at the top.
  import { app } from "../lib/app.svelte";
  import { FAMILIES, MOOD_LABELS, USE_LABELS, collection, words } from "../lib/collection.svelte";
  import { NO_FILTERS, filtered, find, type Filters } from "../lib/gallery";
  import { t, tr } from "../lib/i18n";
  import type { CollectionPalette } from "../lib/types";
  import Choice from "./Choice.svelte";
  import ColorField from "./ColorField.svelte";
  import Icon from "./Icon.svelte";
  import PosterCard from "./PosterCard.svelte";
  import Select from "./Select.svelte";
  import Sheet from "./Sheet.svelte";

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
  let narrowing = $state(false);
  /** How many of the sheet's filters are on. */
  const active = $derived([filters.use, filters.weight, filters.edition, filters.family, filters.near].filter(Boolean).length);
  const saved = $derived(new Set(app.ws!.palettes.map((p) => p.colors.map((c) => c.hex.toUpperCase()).join())));

  // More posters as the end of the wall comes near.
  $effect(() => {
    if (!end) return;
    const watch = new IntersectionObserver((e) => e[0].isIntersecting && shown < results.length && (shown += PAGE), { rootMargin: "600px" });
    watch.observe(end);
    return () => watch.disconnect();
  });
</script>

{#snippet search()}
  <label class="search"><Icon name="search" size={17} /><input value={filters.query} oninput={(e) => change({ query: e.currentTarget.value })} placeholder={t("اسم أو طابع أو لون")} aria-label={t("بحث في المعرض")} maxlength="80" enterkeyhint="search" /></label>
{/snippet}
{#snippet moods()}
  <div class="moods" role="group" aria-label={t("الطابع")}>
    {#each set.moods as mood (mood)}<button class:on={filters.mood === mood} aria-pressed={filters.mood === mood} onclick={() => toggle("mood", mood)}>{t(MOOD_LABELS[mood])}</button>{/each}
  </div>
{/snippet}
{#snippet uses()}<Select options={[t("كل الاستخدامات"), ...set.uses.map((u) => t(USE_LABELS[u]))]} raw value={set.uses.indexOf(filters.use) + 1} onchange={(i) => change({ use: set.uses[i - 1] ?? "" })} label={t("الاستخدام")} />{/snippet}
{#snippet editions()}<Select options={[t("كل المجموعات"), ...set.editions.map((e) => words(e.name))]} raw value={set.editions.findIndex((e) => e.id === filters.edition) + 1} onchange={(i) => change({ edition: set.editions[i - 1]?.id ?? "" })} label={t("المجموعة")} />{/snippet}
{#snippet hues()}
  <div class="dots" role="group" aria-label={t("اللون الرئيسي في اللوحة")}>
    {#each FAMILIES as [key, label, hex] (key)}<button class:on={filters.family === key} aria-pressed={filters.family === key} onclick={() => toggle("family", key)} title={t(label)} aria-label={t(label)}><i style:background={hex}></i></button>{/each}
  </div>
{/snippet}
{#snippet near()}<ColorField hex={filters.near} label="تحتوي لوناً قريباً من" optional onchange={(near) => change({ near })} />{/snippet}

{#if app.compact}
  <div class="line find">
    {@render search()}
    <button class="round" class:on={active} onclick={() => (narrowing = true)} aria-haspopup="dialog" title={t("تصفية اللوحات")} aria-label={active ? t("تصفية اللوحات") + ": " + active : t("تصفية اللوحات")}><Icon name="adjustments" size={18} />{#if active}<b>{active}</b>{/if}</button>
  </div>
  {@render moods()}
{:else}
  <div class="glass card filters">
    <div class="line">
      {@render search()}
      {@render uses()}
      <Select options={["فاتحة وداكنة", "فاتحة", "متوسطة", "داكنة"]} value={WEIGHTS.indexOf(filters.weight)} onchange={(i) => change({ weight: WEIGHTS[i] })} label={t("الإضاءة")} />
      {@render editions()}
      {#if onarchive}<button class="round" onclick={onarchive} title={t("لوحات الأيام السابقة")} aria-label={t("لوحات الأيام السابقة")}><Icon name="archive" size={18} /></button>{/if}
    </div>
    {@render moods()}
    <div class="line hues">
      {@render hues()}
      <div class="near"><span>{t("تحتوي لوناً قريباً من")}</span>{@render near()}</div>
    </div>
  </div>
{/if}

<p class="count" role="status"><span>{t(results.length === 1 ? "لوحة واحدة" : "اللوحات: {0}", results.length)}</span>
  {#if filtered(filters)}<button class="link" onclick={() => change(NO_FILTERS)}>{t("إلغاء التصفية")}</button>{/if}
  {#if filters.edition && !app.compact}{@const e = set.editions.find((x) => x.id === filters.edition)}{#if e}<span class="muted">{words(e.note)}</span>{/if}{/if}
  {#if app.compact && onarchive}<button class="link past" onclick={onarchive}>{t("لوحات الأيام السابقة")}</button>{/if}
</p>

{#if narrowing}
  <Sheet title={t("تصفية اللوحات")} onclose={() => (narrowing = false)} width={460}>
    <div class="ask"><span class="eyebrow">{t("الاستخدام")}</span>{@render uses()}</div>
    <div class="ask"><span class="eyebrow">{t("المجموعة")}</span>{@render editions()}</div>
    <div class="ask"><span class="eyebrow">{t("الإضاءة")}</span><div class="line"><Choice wide options={["الكل", "فاتحة", "متوسطة", "داكنة"]} value={WEIGHTS.indexOf(filters.weight)} onchange={(i) => change({ weight: WEIGHTS[i] })} label="الإضاءة" /></div></div>
    <div class="ask"><span class="eyebrow">{t("اللون الرئيسي في اللوحة")}</span>{@render hues()}</div>
    <div class="ask"><span class="eyebrow">{t("تحتوي لوناً قريباً من")}</span>{@render near()}</div>
    {#snippet foot()}
      <button class="pill pill-accent show" disabled={!results.length} onclick={() => (narrowing = false)}>{results.length ? t(results.length === 1 ? "عرض لوحة واحدة" : "عرض اللوحات ({0})", results.length) : t("لا توجد لوحة بهذه الشروط.")}</button>
      <button class="pill" disabled={!active} onclick={() => change({ use: "", weight: "", edition: "", family: "", near: "" })}>{t("إلغاء التصفية")}</button>
    {/snippet}
  </Sheet>
{/if}

{#if results.length}
  <div class="wall">
    {#each results.slice(0, shown) as p (p.id)}<PosterCard palette={p} saved={saved.has(p.colors.join())} onopen={() => onopen(p)} onsave={() => onsave(p)} />{/each}
  </div>
  <div bind:this={end} class="end"></div>
{:else}
  <div class="glass card none"><p><b>{t("لا توجد لوحة بهذه الشروط.")}</b></p><p class="muted">{t("أزل بعض الشروط، أو اختر لوناً آخر.")}</p></div>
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
  /* One row, moved sideways, from edge to edge. */
  :global(:root.compact) .moods {
    flex-wrap: nowrap;
    margin: -4px -16px 0;
    padding: 2px 16px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  :global(:root.compact) .moods::-webkit-scrollbar {
    display: none;
  }
  :global(:root.compact) .moods button {
    flex: none;
  }
  .find {
    flex-wrap: nowrap;
  }
  .find .search {
    flex-basis: 0;
  }
  .find b {
    position: absolute;
    top: -3px;
    inset-inline-end: -3px;
    min-width: 19px;
    height: 19px;
    border-radius: 99px;
    background: var(--color-brand);
    color: var(--color-brand-ink);
    font-size: 12px;
    line-height: 19px;
    text-align: center;
  }
  .find .on {
    border-color: var(--accent-stroke);
  }
  .ask {
    display: grid;
    gap: 6px;
  }
  .show {
    flex: 1;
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
  :global(:root.compact) .count {
    align-items: center;
    margin: -6px 2px -4px;
    min-height: 44px;
  }
  .past {
    margin-inline-start: auto;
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
