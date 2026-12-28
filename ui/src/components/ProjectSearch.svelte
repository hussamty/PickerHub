<script lang="ts">
  // One search over everything with colors in it: the user's palettes, their moodboards and the gallery.
  // By words (a project, palette, color name, HEX code, role or mood), by a color, or by both.
  import { app } from "../lib/app.svelte";
  import { openRoles } from "../lib/actions";
  import { boardColors } from "../lib/boards";
  import { boards } from "../lib/boards.svelte";
  import { FAMILIES, MOOD_LABELS, USE_LABELS, collection, words } from "../lib/collection.svelte";
  import { NO_FILTERS, find, fold, closest } from "../lib/gallery";
  import { t, tr } from "../lib/i18n";
  import { studio } from "../lib/studio.svelte";
  import { ROLE_LABELS, type CollectionPalette } from "../lib/types";
  import ColorField from "./ColorField.svelte";
  import Sheet from "./Sheet.svelte";

  const onclose = () => (app.searching = false);
  /** Opens a palette the search found: at the color it found in it, or in the theme that holds its role. */
  async function jump(r: Row) {
    onclose();
    app.paletteId = r.palette;
    Object.assign(app.libraryFilters, { query: r.role ? "" : (r.hex ?? ""), favorites: false, pageIndex: 0 }, r.swatch && { cardId: r.swatch });
    app.found = r.swatch ?? "";
    app.page = 1;
    if (r.role) await openRoles(app.palette!, r.role);
  }
  let query = $state("");
  let near = $state("");
  let typed = 0;
  collection.load();
  // How long a keystroke takes to reach the drawn results, for the local timing log.
  $effect(() => { void results; if (typed) { app.timed("palette-search-to-frame", typed); typed = 0; } });
  /** The farthest a color may be and still be the one asked for (lib/gallery.ts uses the same). */
  const NEAR = 0.11;
  type Row = { palette: string; label: string; hex?: string; role?: string; swatch?: string; detail: string; off: number };
  const results = $derived.by(() => {
    const q = fold(query.trim()).replace(/^#/, "");
    if (!q && !near) return [];
    const out: Row[] = [];
    for (const p of app.ws!.palettes) {
      if (q && !near && (fold(p.name).includes(q) || fold(p.collection).includes(q)))
        out.push({ palette: p.id, label: p.name, detail: p.collection ? t("المشروع: ") + p.collection : "", off: 0 });
      for (const c of p.colors) {
        const off = near ? closest(near, [c.hex]) : 0;
        if (off > NEAR || (q && ![c.name, c.hex, p.name, p.collection].some((x) => fold(x).includes(q)))) continue;
        if (!near && !fold(c.name).includes(q) && !c.hex.toLowerCase().includes(q)) continue;
        out.push({ palette: p.id, label: c.name, swatch: c.id, hex: c.hex, detail: p.name, off });
      }
      if (q && !near)
        for (const [role, hex] of Object.entries(p.roles))
          if (role.includes(q) || fold(t(ROLE_LABELS[role])).includes(q) || hex.toLowerCase().includes(q))
            out.push({ palette: p.id, label: t(ROLE_LABELS[role]), role, hex, detail: p.name, off: 0 });
    }
    return near ? out.sort((a, b) => a.off - b.off) : out;
  });
  const onBoards = $derived.by(() => {
    const q = fold(query.trim());
    if (!q && !near) return [];
    return boards.list
      .map((b) => ({ b, colors: boardColors(b.items, 8).map((c) => c.hex) }))
      .filter(({ b, colors }) => (!near || (colors.length > 0 && closest(near, colors) <= NEAR)) && (!q || [b.name, b.collection ?? "", ...b.items.map((i) => i.text ?? i.picture?.name ?? "")].some((x) => fold(x).includes(q))));
  });
  const NAMES: Record<string, string> = { ...MOOD_LABELS, ...USE_LABELS, ...Object.fromEntries(FAMILIES.map(([key, label]) => [key, label])) };
  const gallery = $derived.by<CollectionPalette[]>(() => {
    if ((!query.trim() && !near) || !collection.set) return [];
    return find(collection.set.palettes, { ...NO_FILTERS, query, near }, collection.set.editions, (tag) => `${NAMES[tag] ?? ""} ${tr("en", NAMES[tag] ?? "")} ${tag}`);
  });
  const nothing = $derived((query.trim() || near) && !results.length && !onBoards.length && !gallery.length);
  function openBoard(id: string) {
    boards.id = id;
    app.page = 9;
    onclose();
  }
  function openPalette(p: CollectionPalette) {
    studio.open(p);
    app.daily.id = p.id;
    app.daily.place = "one";
    app.page = 6;
    onclose();
  }
</script>

<Sheet title={t("بحث في كل الألوان")} {onclose} width={600}>
  <input class="field" dir="auto" bind:value={query} oninput={() => (typed = performance.now())} placeholder={t("اسم أو مشروع أو لون أو طابع")} aria-label={t("بحث")} maxlength="80" />
  <div class="near"><span class="muted">{t("تحتوي لوناً قريباً من")}</span><ColorField hex={near} label="تحتوي لوناً قريباً من" optional grow onchange={(hex) => (near = hex)} /></div>
  {#if nothing}<p class="muted">{t("لا توجد نتائج مطابقة.")}</p>{/if}
  {#if results.length}
    <h3>{t("لوحاتي")}</h3>
    <ul>
      {#each results.slice(0, 30) as r}
        <li>
          <button onclick={() => jump(r)}>
            {#if r.hex}<span class="chip" style:background={r.hex}></span>{/if}
            <span class="label">{r.label}</span>
            {#if r.hex}<span class="code muted">{r.hex}</span>{/if}
            <span class="muted detail">{r.detail}</span>
          </button>
        </li>
      {/each}
    </ul>
    {#if results.length > 30}<p class="muted small">{t("أول 30 نتيجة فقط. ضيّق البحث لرؤية غيرها")}</p>{/if}
  {/if}
  {#if onBoards.length}
    <h3>{t("لوحات الإلهام")}</h3>
    <ul>
      {#each onBoards.slice(0, 12) as { b, colors } (b.id)}
        <li><button onclick={() => openBoard(b.id)}><span class="strip">{#each colors.slice(0, 5) as hex, i (i)}<i style:background={hex}></i>{/each}</span><span class="label">{b.name}</span><span class="muted detail">{b.items.length}</span></button></li>
      {/each}
    </ul>
  {/if}
  {#if gallery.length}
    <h3>{t("المعرض")}</h3>
    <ul>
      {#each gallery.slice(0, 12) as p (p.id)}
        <li><button onclick={() => openPalette(p)}><span class="strip">{#each p.colors as hex, i (i)}<i style:background={hex}></i>{/each}</span><span class="label">{words(p.name)}</span><span class="muted detail">{p.moods.map((m) => t(MOOD_LABELS[m])).join(app.language === "ar" ? "، " : ", ")}</span></button></li>
      {/each}
    </ul>
    {#if gallery.length > 12}<button class="pill" onclick={() => { app.daily.filters = { ...NO_FILTERS, query, near }; app.daily.place = "gallery"; app.page = 6; onclose(); }}>{t("كل نتائج المعرض ({0})", gallery.length)}</button>{/if}
  {/if}
</Sheet>

<style>
  .near {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: var(--text-label);
  }
  h3 {
    margin: 6px 0 -6px;
    font-size: var(--text-label);
    font-weight: 600;
    color: var(--muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  li button {
    all: unset;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    box-sizing: border-box;
    padding: 8px 10px;
    border-radius: 10px;
    cursor: pointer;
  }
  li button:hover,
  :global(:root.keyboard) li button:focus-visible {
    background: var(--tint-strong);
  }
  .chip {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .strip {
    display: flex;
    width: 74px;
    height: 22px;
    flex: none;
    border-radius: 7px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .strip i {
    flex: 1;
  }
  .label {
    font-weight: 600;
  }
  .detail {
    margin-inline-start: auto;
    font-size: var(--text-label);
  }
  .small {
    font-size: var(--text-label);
  }
</style>
