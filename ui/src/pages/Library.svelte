<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { FORMATS, FORMAT_MENU, addTo, anchorOf, checkContrast, choosePalette, newPalette, openRoles, paletteName, sendColors, useInContrast } from "../lib/actions";
  import { shownName } from "../lib/color-names";
  import { pageLevel } from "../lib/page-level.svelte";
  import { pickMany } from "../lib/pick";
  import { projects } from "../lib/projects.svelte";
  import type { ImportPreview, Swatch } from "../lib/types";
  import Icon from "../components/Icon.svelte";
  import Select from "../components/Select.svelte";
  import Choice from "../components/Choice.svelte";
  import ColorTile from "../components/ColorTile.svelte";
  import DeckView from "../components/DeckView.svelte";
  import Dock from "../components/Dock.svelte";
  import Options from "../components/Options.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Toggle from "../components/Toggle.svelte";

  import { tick, untrack } from "svelte";
  import type { MenuItem } from "../lib/app.svelte";
  import { deltaEOK, oklch } from "../lib/color-tools";
  import { CAMERA_PAGE } from "../lib/tools";
  import type { NameRow } from "../lib/types";
  const PAGE = 48;
  const VIEWS = ["grid", "list", "deck"] as const;
  const VIEW_LABELS = ["شبكة", "قائمة", "بطاقات"];
  const ORDERS = ["الترتيب الأصلي", "حسب اللون", "الأقرب إلى اللون الحالي"];
  const VISIONS = ["بلا محاكاة", "عمى الأحمر (Protanopia)", "عمى الأخضر (Deuteranopia)", "عمى الأزرق (Tritanopia)"];
  /** A narrow window has a field to search in only where there is something to look through. */
  const MANY = 12;

  const filters = app.libraryFilters;
  let searching = $state(Boolean(filters.query));
  let simulated = $state<Record<string, string[]>>({});
  let selected = $state<Set<string>>(new Set());
  let english = $state<Record<string, NameRow>>({});
  const displayName = (c: Swatch) => shownName(c.name, english[c.hex]);
  let inks = $state<Record<string, string>>({});
  let renaming = $state(""),
    renameText = $state("");
  async function finishRename(c: Swatch) {
    if (renameText.trim() && (await app.edit([{ op: "renameColor", palette: palette.id, id: c.id, name: renameText.trim() }])))
      renaming = "";
  }
  /** In a narrow window: how the colors are shown, in a sheet; and colors being chosen, by pressing them. */
  let arranging = $state(false);
  let choosing = $state(false);
  let found = $state("");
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
    choosing = false;
    found = "";
  });
  // A color a search led to is marked: among the chosen ones, or by a ring in a narrow window.
  $effect(() => {
    const id = app.found;
    if (!id) return;
    app.found = "";
    untrack(() => (app.compact ? (found = id) : (selected = new Set([id]))));
  });
  // While colors are being chosen, the title counts them and going back ends it.
  const stopChoosing = () => { choosing = false; selected = new Set(); };
  pageLevel(() => (choosing ? { title: t("المحدد: ") + selected.size, back: stopChoosing } : null));
  $effect(() => {
    if (!app.compact || view === "deck") choosing = false;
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
  function toggle(id: string) {
    const next = new Set(selected);
    next.has(id) ? next.delete(id) : next.add(id);
    selected = next;
  }
  const picked = $derived(palette.colors.filter((c) => selected.has(c.id)));

  /** Which palette is on show, or a new one. */
  async function pickPalette(e: MouseEvent) {
    const list = app.ws!.palettes;
    const rows: MenuItem[] = list.map((p) => ({ label: paletteName(p), raw: true, hint: String(p.colors.length), colors: p.colors.slice(0, 5).map((c) => c.hex), on: p.id === palette.id }));
    const i = await app.choose("لوحات الألوان", [...rows, "لوحة جديدة…"], anchorOf(e));
    if (i == null) return;
    if (list[i]) app.paletteId = list[i].id;
    else newPalette("", []);
  }
  /** Where a color for this palette comes from. */
  async function addColor(e: MouseEvent) {
    const hex = app.ws!.color;
    const ways: [MenuItem, () => unknown][] = [
      [{ label: t("اللون الحالي {0}", hex), raw: true, colors: [hex] }, () => addTo(palette.id, [hex])],
      ["اختيار لون جديد…", () => (app.page = 0)],
      ...(app.phone ? [["لون من الكاميرا", () => (app.page = CAMERA_PAGE)] as [MenuItem, () => unknown]] : [["التقاط عدة ألوان", () => pickMany(palette.id)] as [MenuItem, () => unknown]]),
      ["ألوان من صورة", () => (app.page = 3)],
    ];
    const i = await app.choose("إضافة لون", ways.map(([w]) => w), anchorOf(e));
    if (i != null) await ways[i][1]();
  }
  async function exportPalette(anchor?: DOMRect) {
    const choice = await app.choose("تصدير اللوحة", FORMAT_MENU, anchor);
    if (choice == null) return;
    try {
      if (await ipc.exportPalette(palette.id, FORMATS[choice])) app.toast("حُفظ الملف");
    } catch (e) { app.fail(e); }
  }
  /** Moves colors to a palette the person picks, or to a new one. */
  async function movePicked(ids: string[], anchor?: DOMRect) {
    let to = await choosePalette("نقل إلى لوحة", anchor, palette.id);
    if (to === null) return;
    if (!to) {
      const name = await app.prompt("لوحة جديدة", "", "اسم اللوحة");
      if (!name || !(await app.edit([{ op: "addPalette", name, colors: [] }]))) return;
      to = app.ws!.palettes.at(-1)!.id;
    }
    const target = app.ws!.palettes.find((p) => p.id === to)!;
    if (await app.edit([{ op: "moveColorsTo", from: palette.id, to, ids }], ids.length > 1 ? "نُقلت الألوان ({1}) إلى {0}" : "نُقل اللون إلى {0}", { args: [target.name, ids.length] })) stopChoosing();
  }
  async function remove(ids: string[]) {
    const one = ids.length === 1 ? palette.colors.find((c) => c.id === ids[0]) : undefined;
    const done = one ? app.edit([{ op: "deleteColors", palette: palette.id, ids }], "حُذف {0}", { args: [displayName(one)], color: one.hex }) : app.edit([{ op: "deleteColors", palette: palette.id, ids }], "حُذفت الألوان المحددة ({0})", { args: [ids.length] });
    if (!(await done)) return;
    selected = new Set([...selected].filter((id) => !ids.includes(id)));
    if (!selected.size) choosing = false;
  }
  /** A press on a color in a narrow window: copies it or, while colors are being chosen, chooses it. */
  function press(c: Swatch) {
    found = "";
    if (choosing) toggle(c.id);
    else app.copy(c.hex);
  }
  function hold(c: Swatch) {
    choosing = true;
    selected = new Set([...selected, c.id]);
  }
  const source = (colors: Swatch[]) => ({ name: palette.name, colors: colors.map((c) => ({ hex: c.hex, name: displayName(c) })) });
  async function tools(e: MouseEvent) {
    const anchor = anchorOf(e);
    const all: [MenuItem, () => unknown, boolean?][] = [
      ["لوحة جديدة…", () => newPalette("", []), app.compact],
      ["تغيير اسم اللوحة", async () => {
        const n = await app.prompt("تغيير اسم اللوحة", palette.name, "اسم اللوحة");
        if (n) app.edit([{ op: "renamePalette", id: palette.id, name: n }]);
      }],
      ["تحديد عدة ألوان", () => (choosing = true), app.compact && view !== "deck" && palette.colors.length > 1],
      [{ label: "إضافة إلى مشروع…", hint: palette.collection }, () => projects.choose("palette", palette.id, palette.name, palette.collection, anchor)],
      ["ألوان الواجهة", () => openRoles(palette)],
      ["جدول التباين", () => checkContrast(source(picked.length ? picked : palette.colors))],
      ["استيراد لوحة", () => app.importPalette()],
      ["بحث في كل الألوان", () => (app.searching = true), !app.phone],
      ["حذف الألوان المكررة", () => {
        const extra = palette.colors.length - new Set(palette.colors.map((c) => c.hex)).size;
        if (extra) app.edit([{ op: "dedupe", palette: palette.id }], "أزيلت الألوان المكررة: {0}", { args: [extra] });
        else app.toast("لا ألوان مكررة في هذه اللوحة.");
      }],
      ["حذف اللوحة", () => app.edit([{ op: "deletePalette", id: palette.id }], "حُذفت اللوحة {0}", { args: [palette.name] })],
    ];
    const list = all.filter(([, , has = true]) => has);
    const i = await app.choose("خيارات اللوحة", list.map(([l]) => l), anchor);
    if (i != null) await list[i][1]();
  }
  async function swatchMenu(c: Swatch, e: MouseEvent) {
    const anchor = anchorOf(e);
    const at = palette.colors.findIndex((x) => x.id === c.id);
    const all: [MenuItem, () => unknown, boolean?][] = [
      ["تغيير اسم اللون", async () => {
        if (view === "deck" || app.compact) {
          const n = await app.prompt("تغيير اسم اللون", displayName(c), "اسم اللون");
          if (n && n !== displayName(c)) await app.edit([{ op: "renameColor", palette: palette.id, id: c.id, name: n }]);
          return;
        }
        renaming = c.id;
        renameText = c.name;
        await tick();
        document.getElementById("rename-swatch")?.focus();
      }],
      [c.favorite ? "إزالة من المفضلة" : "إضافة إلى المفضلة", () => app.edit([{ op: "favorite", palette: palette.id, id: c.id, value: !c.favorite }]), app.compact || view === "deck"],
      ["فتح في منتقي الألوان", () => {
        app.edit([{ op: "setColor", hex: c.hex }]);
        app.page = 0;
      }],
      ["استخدام كلون للنص", () => useInContrast(c.hex, "fg")],
      ["استخدام كلون للخلفية", () => useInContrast(c.hex, "bg")],
      ["نقل إلى لوحة أخرى…", () => movePicked([c.id], anchor)],
      ["نقل إلى الموضع السابق", () => app.edit([{ op: "moveColor", palette: palette.id, id: c.id, to: at - 1 }]), at > 0],
      ["نقل إلى الموضع التالي", () => app.edit([{ op: "moveColor", palette: palette.id, id: c.id, to: at + 1 }]), at < palette.colors.length - 1],
      ["حذف اللون", () => remove([c.id])],
    ];
    const list = all.filter(([, , has = true]) => has);
    const i = await app.choose(displayName(c), list.map(([l]) => l), anchor);
    if (i != null) await list[i][1]();
  }
  const paletteNames = $derived(app.ws!.palettes.map(paletteName));
  /** The colors aren't all shown, or not in their own order, or not as they are. */
  const arranged = $derived(filters.favorites || !!filters.sort || (!!filters.simulation && view !== "deck"));
</script>

{#snippet chip(text: string, off: () => void)}
  <button class="chip" onclick={off} aria-label="{t('إلغاء التصفية')}: {text}"><span>{text}</span><Icon name="x" size={14} /></button>
{/snippet}

{#if app.compact}
  <button class="which glass" onclick={pickPalette} aria-haspopup="menu" aria-label="{t('لوحات الألوان')}: {paletteName(palette)}">
    <span class="who"><strong dir="auto">{palette.name}</strong><span class="muted">{[palette.collection, t("الألوان: {0}", palette.colors.length)].filter(Boolean).join(" · ")}</span></span>
    <span class="colors" aria-hidden="true">{#each palette.colors.slice(0, 8) as c (c.id)}<i style:background={c.hex}></i>{/each}</span>
    <Icon name="chevron-down" size={18} />
  </button>
  <div class="views">
    <Choice wide options={VIEW_LABELS} value={VIEWS.indexOf(view)} onchange={(i) => app.setting("libraryView", VIEWS[i])} label="طريقة العرض" />
    <button class="round" class:on={arranged} onclick={() => (arranging = true)} aria-haspopup="dialog" title={t("الترتيب والتصفية")} aria-label={t("الترتيب والتصفية")}><Icon name="adjustments" size={18} /></button>
    <button class="round" onclick={tools} aria-haspopup="menu" title={t("خيارات اللوحة")} aria-label={t("خيارات اللوحة")}><Icon name="dots" size={18} /></button>
  </div>
  {#if filters.query || palette.colors.length > MANY}
    <input class="field" type="search" dir="auto" bind:value={filters.query} placeholder={t("ابحث بالاسم أو HEX")} aria-label={t("البحث في ألوان اللوحة")} oninput={() => (filters.pageIndex = 0)} />
  {/if}
  {#if arranged}
    <div class="chips">
      {#if filters.favorites}{@render chip(t("المفضلة فقط"), () => (filters.favorites = false))}{/if}
      {#if filters.sort}{@render chip(t(ORDERS[filters.sort]), () => (filters.sort = 0))}{/if}
      {#if filters.simulation && view !== "deck"}{@render chip(t(VISIONS[filters.simulation]), () => (filters.simulation = 0))}{/if}
    </div>
  {/if}

  {#if !palette.colors.length}
    <div class="empty">
      <Icon name="palette" size={34} />
      <h2>{t("ابدأ لوحتك الأولى")}</h2>
      <p class="muted">{t("أضف لوناً من الكاميرا أو من صورة، أو اختره بنفسك.")}</p>
    </div>
  {:else if !filtered.length}
    <p class="muted empty">{t("لا توجد ألوان مطابقة. جرّب بحثاً آخر.")}</p>
  {:else if view === "deck"}
    <DeckView items={filtered.map((c) => ({ id: c.id, hex: c.hex, name: displayName(c) }))} bind:index={() => card, selectCard} title={palette.name}>
      {#snippet actions()}
        {@const c = filtered[card]}
        {#if c}
          <button class="pill" onclick={() => app.copy(c.hex)}><Icon name="copy" size={16} />{t("نسخ اللون")}</button>
          <button class="round" onclick={(e) => swatchMenu(c, e)} aria-haspopup="menu" title={t("خيارات اللون")} aria-label={t("خيارات اللون")}><Icon name="dots" size={17} /></button>
        {/if}
      {/snippet}
    </DeckView>
  {:else}
    <div class="tiles" class:rows={view === "list"}>
      {#each shown as c (c.id)}
        <ColorTile hex={c.hex} name={displayName(c)} ink={inks[c.hex]} shown={simulated[c.hex]?.[filters.simulation - 1]} row={view === "list"} favorite={c.favorite} {choosing} chosen={selected.has(c.id)} found={found === c.id} onpress={() => press(c)} onmenu={(e) => swatchMenu(c, e)} onhold={() => hold(c)} />
      {/each}
    </div>
    {#if pages > 1}
      <div class="turn">
        <button class="pill" disabled={filters.pageIndex === 0} onclick={() => filters.pageIndex--}>{t("السابق")}</button>
        <span class="code">{filters.pageIndex + 1} / {pages}</span>
        <button class="pill" disabled={filters.pageIndex >= pages - 1} onclick={() => filters.pageIndex++}>{t("التالي")}</button>
      </div>
    {/if}
  {/if}

  {#if choosing}
    <Dock
      before={{ icon: "arrows-exchange", label: t("نقل"), run: (e) => movePicked([...selected], anchorOf(e)), disabled: !selected.size, menu: true }}
      main={{ icon: "send", label: t("استخدام في…"), run: (e) => sendColors(source(picked), anchorOf(e)), disabled: !selected.size, menu: true }}
      after={{ icon: "trash", label: t("حذف"), run: () => remove([...selected]), disabled: !selected.size }}
    >
      {#snippet lead()}
        <div class="picking">
          <button class="pill" disabled={shown.every((c) => selected.has(c.id))} onclick={() => (selected = new Set([...selected, ...shown.map((c) => c.id)]))}>{t("تحديد كل المعروض")}</button>
          <button class="pill" onclick={stopChoosing}>{t("إلغاء التحديد")}</button>
        </div>
      {/snippet}
    </Dock>
  {:else}
    <Dock
      before={{ icon: "send", label: t("استخدام في…"), run: (e) => sendColors(source(palette.colors), anchorOf(e)), disabled: !palette.colors.length, menu: true }}
      main={{ icon: "plus", label: t("إضافة لون"), run: addColor, menu: true }}
      after={{ icon: "download", label: t("تصدير"), run: (e) => exportPalette(anchorOf(e)), disabled: !palette.colors.length, menu: true }}
    />
  {/if}

  {#if arranging}
    <Sheet title={t("الترتيب والتصفية")} onclose={() => (arranging = false)} width={420}>
      <Toggle label="المفضلة فقط" checked={filters.favorites} onchange={(v) => { filters.favorites = v; filters.pageIndex = 0; }} />
      <Options label="ترتيب الألوان" options={ORDERS} value={filters.sort} onchange={(i) => { filters.sort = i; filters.pageIndex = 0; }} />
      {#if view !== "deck"}<Options label="محاكاة عمى الألوان" options={VISIONS} value={filters.simulation} onchange={(i) => (filters.simulation = i)} />{/if}
    </Sheet>
  {/if}
{:else}
<div class="toolbar">
  <div class="group">
    <Select options={paletteNames} raw value={app.ws!.palettes.findIndex((p) => p.id === palette.id)} onchange={(i) => (app.paletteId = app.ws!.palettes[i].id)} label="لوحات الألوان" width={184} />
    <button class="round" onclick={() => newPalette("", [])} title={t("لوحة جديدة")} aria-label={t("لوحة جديدة")}><Icon name="plus" size={17} /></button>
  </div>
  <div class="group">
    <button class="pill pill-accent" onclick={() => addTo(palette.id, [app.ws!.color])}>
      <span class="swatch-dot" style:background={app.ws!.color} aria-hidden="true"></span>{t("إضافة اللون الحالي")}
    </button>
    <button class="pill desk" onclick={() => pickMany(palette.id)}><Icon name="color-picker" size={16} />{t("التقاط عدة ألوان")}</button>
  </div>
  <span class="grow"></span>
  <div class="group">
    <Choice options={VIEW_LABELS} value={VIEWS.indexOf(view)} onchange={(i) => app.setting("libraryView", VIEWS[i])} label="طريقة العرض" />
    <button class="round" class:on={searching} aria-pressed={searching} onclick={() => { searching = !searching; if (!searching) filters.query = ""; }} title={t("البحث في ألوان اللوحة")} aria-label={t("البحث في ألوان اللوحة")}><Icon name="search" size={17} /></button>
    <button class="round" onclick={(e) => sendColors(source(palette.colors), anchorOf(e))} disabled={!palette.colors.length} title={t("استخدام في أداة أخرى")} aria-label={t("استخدام في أداة أخرى")} aria-haspopup="menu"><Icon name="send" size={17} /></button>
    <button class="round" onclick={(e) => exportPalette(anchorOf(e))} title={t("تصدير اللوحة")} aria-label={t("تصدير اللوحة")} aria-haspopup="menu"><Icon name="download" size={17} /></button>
    <button class="round" onclick={tools} title={t("خيارات اللوحة")} aria-label={t("خيارات اللوحة")} aria-haspopup="menu"><Icon name="dots" size={17} /></button>
  </div>
</div>

<div class="filters">
  {#if searching || filters.query}
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field search" dir="auto" bind:value={filters.query} placeholder={t("ابحث بالاسم أو HEX")} autofocus aria-label={t("البحث في ألوان اللوحة")} onkeydown={(e) => { if (e.key === "Escape" && !filters.query) searching = false; }} />
  {/if}
  <label class="fav"><input class="tick" type="checkbox" bind:checked={filters.favorites} /><span>{t("المفضلة فقط")}</span></label>
  <Select label="ترتيب الألوان" options={ORDERS} value={filters.sort} onchange={(i) => { filters.sort = i; filters.pageIndex = 0; }} />
  {#if view !== "deck"}<Select label="محاكاة عمى الألوان" options={VISIONS} value={filters.simulation} onchange={(i) => (filters.simulation = i)} />{/if}
  <span class="muted code count" title={t("عدد ألوان اللوحة")}>{palette.colors.length} / 2048</span>
</div>
{#if view === "deck" && filtered.length}
  <DeckView items={filtered.map((c) => ({ id:c.id, hex: c.hex, name: displayName(c) }))} bind:index={() => card, selectCard} title={palette.name}>
    {#snippet actions()}
      {@const c = filtered[card]}
      {#if c}
        <button class="pill" onclick={() => app.copy(c.hex)}><Icon name="copy" size={16} />{t("نسخ اللون")}</button>
        <button class="pill" onclick={() => { app.edit([{ op: "setColor", hex: c.hex }]); app.page = 0; }}><Icon name="color-picker" size={16} />{t("فتح في منتقي الألوان")}</button>
        <button class="round" onclick={(e) => swatchMenu(c, e)} aria-haspopup="menu" title={t("خيارات اللون")} aria-label={t("خيارات اللون")}><Icon name="dots" size={16} /></button>
      {/if}
    {/snippet}
  </DeckView>
{:else}
<section class="glass pane">
  {#if palette.colors.length === 0}
    <div class="empty">
      <Icon name="palette" size={34} />
      <h2>{t("ابدأ لوحتك الأولى")}</h2>
      <p class="muted">{t("أضف اللون الحالي، أو احفظ ألواناً متناسقة من منتقي الألوان.")}</p>
    </div>
  {:else if filtered.length === 0}
    <p class="muted empty">{t("لا توجد ألوان مطابقة. جرّب بحثاً آخر.")}</p>
  {:else}
    <div class="pager">
      {#if selected.size}
        <span class="muted">{t("المحدد: ")}<span class="code">{selected.size}</span></span>
        <button class="pill" onclick={() => app.copy(picked.map((c) => c.hex).join("\n"), true)}>{t("نسخ المحدد")}</button>
        <button class="pill" onclick={(e) => sendColors(source(picked), anchorOf(e))} aria-haspopup="menu"><Icon name="send" size={16} />{t("استخدام المحدد في…")}</button>
        <button class="pill" onclick={(e) => movePicked([...selected], anchorOf(e))} aria-haspopup="menu">{t("نقل المحدد")}</button>
        <button class="pill" onclick={() => remove([...selected])}>{t("حذف المحدد")}</button>
        <button class="pill" onclick={() => (selected = new Set())}>{t("إلغاء التحديد")}</button>
      {:else}
        <button class="pill" onclick={() => (selected = new Set(shown.map((c) => c.id)))}>{t("تحديد كل المعروض")}</button>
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
            <button class="round on-color on-swatch" onclick={(e) => swatchMenu(c,e)} title={t("خيارات اللون")} aria-label={t("خيارات اللون")}><Icon name="dots" size={15} /></button>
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
{/if}

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    align-items: center;
  }
  .group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .which {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    --tall: 64px;
    min-height: var(--tall);
    padding: 10px 18px;
    text-align: start;
    cursor: pointer;
  }
  .who {
    flex: 1;
    min-width: 0;
    display: grid;
  }
  .who strong {
    font-size: var(--text-lead);
    font-weight: 600;
    line-height: 1.7;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .who .muted {
    font-size: var(--text-caption);
    line-height: 1.7;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .colors {
    flex: none;
    display: flex;
    border-radius: 9px;
    overflow: hidden;
  }
  .colors i {
    width: 13px;
    height: 32px;
  }
  .views,
  .picking,
  .turn {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .turn {
    justify-content: center;
    gap: 14px;
  }
  .picking .pill {
    flex: 1;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 16px;
    border-radius: 999px;
    border: 1px solid var(--accent-stroke);
    font-size: var(--text-control);
    font-weight: 500;
    cursor: pointer;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px;
  }
  .tiles.rows {
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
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
