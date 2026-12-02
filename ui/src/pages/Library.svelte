<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { FORMATS, FORMAT_MENU, useInContrast } from "../lib/actions";
  import { pickMany } from "../lib/pick";
  import type { Swatch } from "../lib/types";
  import Icon from "../components/Icon.svelte";
  import Select from "../components/Select.svelte";
  import Choice from "../components/Choice.svelte";
  import Roles from "../components/Roles.svelte";
  import Matrix from "../components/Matrix.svelte";
  import ProjectSearch from "../components/ProjectSearch.svelte";
  import DeckView from "../components/DeckView.svelte";

  import { tick } from "svelte";
  import { deltaEOK, oklch } from "../lib/color-tools";
  import type { NameRow } from "../lib/types";
  const PAGE = 48;
  const VIEWS = ["grid", "list", "deck"] as const;
  const VIEW_LABELS = ["شبكة", "قائمة", "بطاقات"];

  const filters = app.libraryFilters;
  let searching = $state(Boolean(filters.query));
  let simulated = $state<Record<string, string[]>>({});
  let selected = $state<Set<string>>(new Set());
  let english = $state<Record<string, NameRow>>({});
  const displayName = (c: Swatch) => {
    if (app.language !== "en") return c.name;
    const row = english[c.hex];
    if (!row) return c.name;
    if (row.name === c.name) return row.english;
    if (row.prevName === c.name) return row.prevEnglish ?? row.english;
    return c.name;
  };
  let inks = $state<Record<string, string>>({});
  let roleFocus = $state("");
  let renaming = $state(""),
    renameText = $state("");
  async function finishRename(c: Swatch) {
    if (renameText.trim() && (await app.edit([{ op: "renameColor", palette: palette.id, id: c.id, name: renameText.trim() }])))
      renaming = "";
  }
  let sheet = $state<"" | "roles" | "matrix" | "search">("");
  function selectCard(index: number) {
    filters.cardId = filtered[index]?.id ?? "";
  }
  async function reorderCard(c: Swatch, by: number) {
    const neighbour = filtered[card + by];
    if (!neighbour) return;
    if (
      await app.edit([{ op: "moveColor", palette: palette.id, id: c.id, to: palette.colors.findIndex((s) => s.id === neighbour.id) }])
    )
      filters.cardId = c.id;
  }

  const palette = $derived(app.palette!);
  const paletteKey = $derived(palette.id);
  const view = $derived(app.ws!.libraryView);
  const filtered = $derived.by(() => {
    const q = filters.query.trim().toLowerCase().replace(/^#/, "");
    const matches = palette.colors.filter(
      (c) =>
        (!filters.favorites || c.favorite) &&
        (!q || c.name.toLowerCase().includes(q) || displayName(c).toLowerCase().includes(q) || c.hex.toLowerCase().includes(q)),
    );
    if (!filters.sort) return matches;
    const seed = app.ws!.color;
    return matches
      .map((c) => {
        const rank = filters.sort === 1 ? oklch(c.hex)[2] : deltaEOK(c.hex, seed);
        return { c, rank };
      })
      .sort((a, b) => a.rank - b.rank)
      .map((row) => row.c);
  });
  const card = $derived(
    Math.max(
      0,
      filtered.findIndex((c) => c.id === filters.cardId),
    ),
  );
  const pages = $derived(Math.max(1, Math.ceil(filtered.length / PAGE)));
  const shown = $derived(filtered.slice(filters.pageIndex * PAGE, filters.pageIndex * PAGE + PAGE));

  $effect(() => {
    void paletteKey;
    selected = new Set();
  });
  $effect(() => {
    if (filters.pageIndex >= pages) filters.pageIndex = pages - 1;
  });
  $effect(() => {
    const need = shown.map((c) => c.hex).filter((h) => !inks[h]);
    if (need.length)
      ipc.names(need).then((rows) => {
        const next = { ...inks };
        rows.forEach((r) => {
          next[r.hex] = r.ink;
          english[r.hex] = r;
        });
        inks = next;
      });
  });

  $effect(() => {
    const current = new Set(palette.colors.map((c) => c.id));
    if ([...selected].some((id) => !current.has(id))) selected = new Set([...selected].filter((id) => current.has(id)));
  });
  $effect(() => {
    const hexes = shown.map((c) => c.hex);
    let active = true;
    if (filters.simulation)
      ipc
        .visions(hexes)
        .then((rows) => {
          if (active) simulated = Object.fromEntries(hexes.map((h, i) => [h, rows[i]]));
        })
        .catch((e) => app.fail(e));
    return () => {
      active = false;
    };
  });
  async function jump(id: string, hex?: string, role?: string, swatch?: string) {
    app.paletteId = id;
    sheet = "";
    filters.query = hex ?? "";
    filters.favorites = false;
    filters.pageIndex = 0;
    if (swatch) {
      filters.cardId = swatch;
      await tick();
      selected = new Set([swatch]);
    }
    if (role) {
      roleFocus = role;
      sheet = "roles";
    }
  }
  function toggle(id: string) {
    const next = new Set(selected);
    next.has(id) ? next.delete(id) : next.add(id);
    selected = next;
  }
  const picked = $derived(palette.colors.filter((c) => selected.has(c.id)));

  async function newPalette() {
    const name = await app.prompt("لوحة جديدة", "", "اسم اللوحة");
    if (!name) return;
    if (await app.edit([{ op: "addPalette", name, colors: [] }])) app.paletteId = app.ws!.palettes.at(-1)!.id;
  }
  async function exportPalette(colors?: Swatch[], anchor?: DOMRect) {
    const choice = await app.choose(colors ? "تصدير المحدد" : "تصدير اللوحة", FORMAT_MENU, anchor);
    if (choice == null) return;
    try {
      const saved = colors
        ? await ipc.exportColors(palette.name, colors.map((c) => [c.name, c.hex]), FORMATS[choice])
        : await ipc.exportPalette(palette.id, FORMATS[choice]);
      if (saved) app.toast("حُفظ الملف");
    } catch (e) { app.fail(e); }
  }
  async function importPalette() {
    try {
      const preview = await ipc.importPalette(palette.id);
      if (!preview) return;
      const i = await app.choose(
        t("{0} لون في الملف", preview.palette.colors.length) + " · " + t("الدمج في {0}: إضافة {1} وتجاوز {2} مكررة", palette.name, preview.unique, preview.duplicates),
        ["إنشاء لوحة جديدة", "دمج في اللوحة الحالية"],
      );
      if (i == null) return;
      if (await app.edit([{ op: "import", palette: preview.palette, into: i === 1 ? palette.id : null }])) {
        if (i === 0) app.paletteId = app.ws!.palettes.at(-1)!.id;
        app.toast("استُوردت اللوحة.");
      }
    } catch (e) { app.fail(e); }
  }
  async function movePicked(ids: string[]) {
    const others = app.ws!.palettes.filter((p) => p.id !== palette.id);
    if (!others.length) { app.fail("أنشئ لوحة ثانية أولاً."); return; }
    const i = await app.choose("نقل إلى لوحة", others.map((p) => ({ label: p.collection ? `${p.collection} · ${p.name}` : p.name, raw: true })));
    if (i == null) return;
    if (await app.edit([{ op: "moveColorsTo", from: palette.id, to: others[i].id, ids }])) selected = new Set();
  }
  async function deletePicked() {
    if (!(await app.confirm("حذف المحدد", "حذف الألوان المحددة؟ يمكنك التراجع.", true))) return;
    if (await app.edit([{ op: "deleteColors", palette: palette.id, ids: [...selected] }])) selected = new Set();
  }
  async function tools(e: MouseEvent) {
    const actions = [
      "تسمية اللوحة",
      "اسم المشروع",
      "أدوار الألوان",
      "مصفوفة التباين",
      "استيراد لوحة",
      "البحث في المشاريع",
      "إزالة المكرر",
      "حذف اللوحة",
    ];
    const i = await app.choose("أدوات اللوحة", actions, (e.currentTarget as HTMLElement).getBoundingClientRect());
    if (i === 0) {
      const n = await app.prompt("تسمية اللوحة", palette.name, "اسم اللوحة");
      if (n) app.edit([{ op: "renamePalette", id: palette.id, name: n }]);
    }
    if (i === 1) {
      const n = await app.prompt("اسم المشروع", palette.collection, "اسم المشروع");
      if (n != null) app.edit([{ op: "setCollection", id: palette.id, collection: n }]);
    }
    if (i === 2) sheet = "roles";
    if (i === 3) sheet = "matrix";
    if (i === 4) importPalette();
    if (i === 5) sheet = "search";
    if (i === 6) {
      const before = palette.colors.length;
      if (await app.edit([{ op: "dedupe", palette: palette.id }]))
        app.toast("أزيلت الألوان المكررة: {0}", undefined, [before - app.palette!.colors.length]);
    }
    if (i === 7 && (await app.confirm("حذف اللوحة", t("حذف «") + palette.name + t("» بكل ألوانها؟"), true)))
      app.edit([{ op: "deletePalette", id: palette.id }]);
  }
  async function swatchMenu(c: Swatch, e: MouseEvent) {
    const i = await app.choose(
      c.name,
      [
        "اسم اللون",
        "نقل اللون إلى",
        "فتح في الملتقط",
        "استخدام اللون المحدد للنص",
        "استخدام اللون المحدد للخلفية",
        "تقديم",
        "تأخير",
        "حذف اللون",
      ],
      (e.currentTarget as HTMLElement).getBoundingClientRect(),
    );
    const at = palette.colors.findIndex((x) => x.id === c.id);
    if (i === 0) {
      if (view === "deck") {
        const n = await app.prompt("اسم اللون", c.name);
        if (n) await app.edit([{ op: "renameColor", palette: palette.id, id: c.id, name: n }]);
      } else {
        renaming = c.id;
        renameText = c.name;
        await tick();
        document.getElementById("rename-swatch")?.focus();
      }
    }
    if (i === 1) movePicked([c.id]);
    if (i === 2) {
      app.edit([{ op: "setColor", hex: c.hex }]);
      app.page = 0;
    }
    if (i === 3) useInContrast(c.hex, "fg");
    if (i === 4) useInContrast(c.hex, "bg");
    if (i === 5 && at > 0) app.edit([{ op: "moveColor", palette: palette.id, id: c.id, to: at - 1 }]);
    if (i === 6) app.edit([{ op: "moveColor", palette: palette.id, id: c.id, to: at + 1 }]);
    if (i === 7) app.edit([{ op: "deleteColors", palette: palette.id, ids: [c.id] }]);
  }
  const paletteNames = $derived(app.ws!.palettes.map((p) => (p.collection ? `${p.collection} · ${p.name}` : p.name)));
</script>

<div class="toolbar">
  <div class="group">
    <Select options={paletteNames} raw value={app.ws!.palettes.findIndex((p) => p.id === palette.id)} onchange={(i) => (app.paletteId = app.ws!.palettes[i].id)} label="لوحات الألوان" width={184} />
    <button class="round" onclick={newPalette} title={t("لوحة جديدة")} aria-label={t("لوحة جديدة")}><Icon name="plus" size={17} /></button>
  </div>
  <div class="group">
    <button class="pill pill-accent" onclick={() => app.edit([{ op: "addColors", palette: palette.id, hexes: [app.ws!.color] }], "أُضيفت إلى اللوحة الحالية")}>
      <span class="swatch-dot" style:background={app.ws!.color} aria-hidden="true"></span>{t("إضافة اللون المحدد")}
    </button>
    <button class="pill" onclick={() => pickMany(palette.id)}><Icon name="color-picker" size={16} />{t("التقاط متعدد")}</button>
  </div>
  <span class="grow"></span>
  <div class="group">
    <Choice options={VIEW_LABELS} value={VIEWS.indexOf(view)} onchange={(i) => app.setting("libraryView", VIEWS[i])} label="طريقة العرض" />
    <button class="round" class:on={searching} aria-pressed={searching} onclick={() => { searching = !searching; if (!searching) filters.query = ""; }} title={t("البحث في ألوان اللوحة")} aria-label={t("البحث في ألوان اللوحة")}><Icon name="search" size={17} /></button>
    <button class="round" onclick={(e) => exportPalette(undefined, e.currentTarget.getBoundingClientRect())} title={t("تصدير اللوحة")} aria-label={t("تصدير اللوحة")} aria-haspopup="menu"><Icon name="download" size={17} /></button>
    <button class="round" onclick={tools} title={t("أدوات اللوحة")} aria-label={t("أدوات اللوحة")} aria-haspopup="menu"><Icon name="dots" size={17} /></button>
  </div>
</div>

<div class="filters">
  {#if searching || filters.query}
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field search" dir="auto" bind:value={filters.query} placeholder={t("ابحث بالاسم أو HEX")} autofocus aria-label={t("البحث في ألوان اللوحة")} onkeydown={(e) => { if (e.key === "Escape" && !filters.query) searching = false; }} />
  {/if}
  <label class="fav"><input type="checkbox" bind:checked={filters.favorites} /><span>{t("المفضلة فقط")}</span></label>
  <Select label="ترتيب الألوان" options={["ترتيب اللوحة", "تدرج اللون", "تشابه مع اللون الحالي"]} value={filters.sort} onchange={(i) => { filters.sort = i; filters.pageIndex = 0; }} />
  {#if view !== "deck"}<Select label="محاكاة رؤية الألوان" options={["رؤية عادية", "عمى الأحمر (Protanopia)", "عمى الأخضر (Deuteranopia)", "عمى الأزرق (Tritanopia)"]} value={filters.simulation} onchange={(i) => (filters.simulation = i)} />{/if}
  <span class="muted code count" title={t("عدد الألوان في اللوحة")}>{palette.colors.length} / 2048</span>
</div>
{#if view === "deck" && filtered.length}
  <DeckView items={filtered.map((c) => ({ id:c.id, hex: c.hex, name: displayName(c) }))} bind:index={() => card, selectCard} title={palette.name}>
    {#snippet actions()}
      {@const c = filtered[card]}
      {#if c}
        <button class="round" onclick={() => app.copy(c.hex)} title={t("نسخ اللون")} aria-label={t("نسخ اللون")}><Icon name="copy" size={16} /></button>
        <button class="round" onclick={() => { app.edit([{ op: "setColor", hex: c.hex }]); app.page = 0; }} title={t("فتح في الملتقط")} aria-label={t("فتح في الملتقط")}><Icon name="color-picker" size={16} /></button>
        <button class="round" onclick={(e) => swatchMenu(c,e)} title={t("إجراءات اللون")} aria-label={t("إجراءات اللون")}><Icon name="dots" size={16} /></button>
        <button class="round" disabled={card === 0 || !!filters.sort} onclick={() => reorderCard(c,-1)} title={t("تقديم")} aria-label={t("تقديم")}><Icon name="arrow-up" size={16} /></button>
        <button class="round" disabled={card >= filtered.length - 1 || !!filters.sort} onclick={() => reorderCard(c,1)} title={t("تأخير")} aria-label={t("تأخير")}><Icon name="arrow-down" size={16} /></button>
        <button class="round" onclick={() => movePicked([c.id])} title={t("نقل إلى لوحة")} aria-label={t("نقل إلى لوحة")}><Icon name="folder" size={16} /></button>
        <button class="round" onclick={() => app.edit([{ op: "deleteColors", palette: palette.id, ids: [c.id] }])} title={t("حذف اللون")} aria-label={t("حذف اللون")}><Icon name="trash" size={16} /></button>
      {/if}
    {/snippet}
  </DeckView>
{:else}
<section class="glass pane">


  {#if palette.colors.length === 0}
    <div class="empty">
      <Icon name="palette" size={34} />
      <h2>{t("ابدأ لوحتك الأولى")}</h2>
      <p class="muted">{t("أضف اللون المحدد أو احفظ مجموعة من الملتقط.")}</p>
    </div>
  {:else if filtered.length === 0}
    <p class="muted empty">{t("لا توجد ألوان مطابقة. جرّب بحثاً آخر.")}</p>
  {:else}
    <div class="pager">
      {#if selected.size}
        <span class="muted">{t("المحدد: ")}<span class="code">{selected.size}</span></span>
        <button class="pill" onclick={() => app.copy(picked.map((c) => c.hex).join("\n"), true)}>{t("نسخ المحدد")}</button>
        <button class="pill" onclick={(e) => exportPalette(picked, e.currentTarget.getBoundingClientRect())}>{t("تصدير المحدد")}</button>
        <button class="pill" onclick={() => movePicked([...selected])}>{t("نقل المحدد")}</button>
        <button class="pill" onclick={deletePicked}>{t("حذف المحدد")}</button>
        <button class="pill" onclick={() => (selected = new Set())}>{t("إلغاء التحديد")}</button>
      {:else}
        <button class="pill" onclick={() => (selected = new Set(shown.map((c) => c.id)))}>{t("تحديد الصفحة")}</button>
      {/if}
      {#if pages > 1}
        <span class="grow"></span>
        <button class="pill" disabled={filters.pageIndex === 0} onclick={() => filters.pageIndex--}>{t("السابق")}</button>
        <span class="code">{filters.pageIndex + 1} / {pages}</span>
        <button class="pill" disabled={filters.pageIndex >= pages - 1} onclick={() => filters.pageIndex++}>{t("التالي")}</button>
      {/if}
    </div>

    <div class="swatches {view}">
      {#each shown as c (c.id)}
        <article draggable="true" ondragstart={(e) => e.dataTransfer?.setData("application/x-pickerhub-swatch", c.id)} ondragover={(e) => e.preventDefault()} ondrop={(e) => { e.preventDefault(); const id = e.dataTransfer?.getData("application/x-pickerhub-swatch"); if (id && palette.colors.some(s => s.id === id)) app.edit([{op:"moveColor", palette:palette.id,id,to:palette.colors.findIndex(s => s.id === c.id)}]); }} class="swatch" class:picked={selected.has(c.id)} style:background={simulated[c.hex]?.[filters.simulation-1] ?? c.hex} style:color={inks[c.hex] ?? "#111"}>
          <strong class="code hex">{c.hex}</strong>
          {#if renaming===c.id}<form onsubmit={e=>{e.preventDefault();finishRename(c);}}><input class="field" id="rename-swatch" aria-label={t("اسم اللون")} bind:value={renameText} maxlength="100" onkeydown={e=>{if(e.key==="Escape")renaming="";}}/><button class="pill">{t("حفظ")}</button></form>{:else}
          <label class="name">
            <input type="checkbox" checked={selected.has(c.id)} onchange={() => toggle(c.id)} aria-label={t("تحديد ") + c.name} />
            <span class="ring" aria-hidden="true"></span>
            <span>{displayName(c)}</span>
          </label>{/if}
          <div class="actions" dir="ltr">
            <button class="round on-color on-swatch" onclick={(e) => swatchMenu(c,e)} title={t("إجراءات اللون")} aria-label={t("إجراءات اللون")}><Icon name="dots" size={15} /></button>
            <button class="round on-color on-swatch" onclick={() => app.copy(c.hex)} title={t("نسخ اللون")} aria-label={t("نسخ اللون")}><Icon name="copy" size={15} /></button>
            <button class="round on-color on-swatch star" class:fav={c.favorite} onclick={() => app.edit([{ op: "favorite", palette: palette.id, id: c.id, value: !c.favorite }])} title={t("تبديل المفضلة: ") + c.name} aria-pressed={c.favorite}>
              <svg width="17" height="17" viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3 2.8 5.7 6.3.9-4.5 4.4 1 6.2-5.6-3-5.6 3 1-6.2L3 9.6l6.2-.9Z" fill={c.favorite ? "currentColor" : "none"} stroke="currentColor" stroke-width="1.8"/></svg>
            </button>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>

{/if}

{#if sheet === "roles"}<Roles palette={palette} focusRole={roleFocus} onclose={() => {sheet="";roleFocus="";}} />{/if}
{#if sheet === "matrix"}<Matrix colors={(picked.length ? picked : palette.colors).slice(0, 12)} onclose={() => (sheet = "")} />{/if}
{#if sheet === "search"}<ProjectSearch onjump={jump} onclose={() => (sheet = "")} />{/if}

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    align-items: center;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .round.on {
    background: var(--color-brand);
    border-color: transparent;
    color: var(--color-brand-ink);
  }
  .swatch-dot {
    width: 14px;
    height: 14px;
    border-radius: 999px;
    box-shadow: 0 0 0 1.5px var(--color-brand-ink);
  }
  .pane {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .filters,
  .pager {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .filters input.search {
    flex: 1;
    min-width: 220px;
    min-height: 40px;
  }
  label.fav {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
  label.fav input {
    -webkit-appearance: none;
    appearance: none;
    width: 18px;
    height: 18px;
    border-radius: 6px;
    border: 1.5px solid var(--line);
    background: var(--tint);
    display: grid;
    place-items: center;
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out), border-color var(--dur-hover) var(--ease-out);
  }
  label.fav input:checked {
    background: var(--color-brand);
    border-color: transparent;
  }
  label.fav input:checked::after {
    content: "";
    width: 5px;
    height: 9px;
    border: solid var(--color-brand-ink);
    border-width: 0 2px 2px 0;
    transform: rotate(45deg) translate(-0.5px, -0.5px);
  }
  .count {
    margin-inline-start: auto;
  }
  .grow {
    flex: 1;
  }
  .empty {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 6px;
    padding: 40px 0;
  }
  .empty h2 {
    margin: 6px 0 0;
  }
  .empty p {
    margin: 0;
  }
  .swatches.grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 12px;
  }
  .swatches.deck {
    display: flex;
    gap: 14px;
    overflow-x: auto;
    padding-bottom: 8px;
    scroll-snap-type: x mandatory;
  }
  .swatches.deck .swatch {
    flex: 0 0 240px;
    min-height: 300px;
    scroll-snap-align: center;
  }
  .swatches.list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .swatch {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 186px;
    padding: 16px;
    border-radius: 18px;
    border: 1px solid var(--line);
    transition: transform var(--dur-menu) var(--ease-out), box-shadow var(--dur-menu) var(--ease-out);
  }
  .swatch:hover {
    transform: translateY(-2px);
    box-shadow: var(--glass-shadow);
  }
  .swatch.picked {
    outline: 3px solid var(--accent-stroke);
    outline-offset: 2px;
  }
  .list .swatch {
    flex-direction: row;
    align-items: center;
    min-height: 0;
    padding: 8px 12px;
    border-radius: 14px;
  }
  .list .swatch:hover {
    transform: none;
  }
  .list .hex {
    width: 90px;
  }
  .list .name {
    flex: 1;
    margin: 0;
  }
  .list .actions {
    margin: 0;
  }
  .hex {
    text-align: center;
    margin-top: 18px;
  }
  .list .hex {
    margin: 0;
    text-align: start;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: auto;
    font-weight: 600;
    cursor: pointer;
  }
  .name input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .ring {
    width: 18px;
    height: 18px;
    flex: none;
    border-radius: 999px;
    border: 1.5px solid currentColor;
  }
  .name input:checked + .ring {
    background: currentColor;
    box-shadow: inset 0 0 0 3px var(--canvas);
  }
  :global(:root.keyboard) .name input:focus-visible + .ring {
    outline: 2px solid var(--accent-stroke);
    outline-offset: 2px;
  }
  .actions {
    display: flex;
    gap: 6px;
    justify-content: center;
  }
  .actions .round {
    width: 36px;
    height: 36px;
  }
  .on-color {
    background: color-mix(in srgb, currentColor 14%, transparent);
    border-color: color-mix(in srgb, currentColor 22%, transparent);
    color: inherit;
  }
  .star {
    font-size: 15px;
  }
</style>
