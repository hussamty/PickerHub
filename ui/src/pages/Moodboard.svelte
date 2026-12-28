<script lang="ts">
  // Moodboards: pictures, colors, palettes, gradients and notes in one place, and the palette they come down
  // to. Everything on a board can go on to the other tools, and everything there can come here.
  import { onMount, tick, untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { app, type MenuItem } from "../lib/app.svelte";
  import { anchorOf, newPalette, openGradient, sendColors, useInContrast } from "../lib/actions";
  import { backdrop } from "../lib/backdrop.svelte";
  import { MAX_NOTE, SIZES, SIZE_NAMES, boardColors, moved, nextSize, type BoardItem } from "../lib/boards";
  import { boards } from "../lib/boards.svelte";
  import { boardPng } from "../lib/board-picture";
  import { t } from "../lib/i18n";
  import { images } from "../lib/images.svelte";
  import { ipc } from "../lib/ipc";
  import { PICTURES } from "../lib/pictures";
  import { projects } from "../lib/projects.svelte";
  import BoardTile from "../components/BoardTile.svelte";
  import Dock from "../components/Dock.svelte";
  import Icon from "../components/Icon.svelte";
  import Select from "../components/Select.svelte";

  const board = $derived(boards.current);
  let grid = $state<HTMLElement>();
  let picker: HTMLInputElement;
  let writing = $state("");
  // While something is dragged the order is only shown; it is saved where it is let go.
  let order = $state.raw<BoardItem[] | null>(null);
  let lifted = $state("");
  const items = $derived(order ?? board?.items ?? []);
  const colors = $derived(boardColors(board?.items ?? []));

  onMount(() => boards.again());
  $effect(() => {
    const files = boards.pending;
    if (!files.length) return;
    boards.pending = [];
    untrack(() => boards.addPictures(files));
  });

  function label(item: BoardItem): string {
    const kinds: Record<string, string> = { picture: "صورة", color: "لون", palette: "لوحة ألوان", gradient: "تدرج", note: "ملاحظة" };
    const name = item.kind === "picture" ? item.picture?.name : item.kind === "gradient" ? item.gradient?.name : item.kind === "color" ? item.colors?.[0] : item.text;
    return t(kinds[item.kind] ?? "عنصر من إصدار أحدث") + (name ? `: ${name.slice(0, 60)}` : "");
  }
  async function make() {
    const name = await app.prompt("لوحة إلهام جديدة", "", "اسم لوحة الإلهام");
    if (name) await boards.make(name);
  }
  async function manage(e: MouseEvent) {
    if (!board) return;
    const anchor = anchorOf(e);
    const i = await app.choose(board.name, ["إعادة التسمية", { label: "إضافة إلى مشروع…", hint: board.collection }, "تصدير كصورة", "حذف لوحة الإلهام"], anchor);
    if (i === 0) {
      const name = await app.prompt("إعادة التسمية", board.name);
      if (name) await boards.save({ ...board, name });
    } else if (i === 1) await projects.choose("board", board.id, board.name, board.collection ?? "", anchor);
    else if (i === 2) await picture();
    else if (i === 3) await app.edit([{ op: "deleteBoard", id: board.id }], "حُذفت {0}", { args: [board.name] });
  }
  const send = (e: MouseEvent) => sendColors({ name: board!.name, colors: colors.map((c) => ({ hex: c.hex, share: c.share })) }, anchorOf(e));
  async function picture() {
    if (!board || !grid) return;
    try {
      if (await ipc.exportPng(board.name, await boardPng(grid, board.items))) app.toast("حُفظ الملف");
    } catch (e) { app.fail(e); }
  }
  async function add(e: MouseEvent) {
    const p = app.palette!;
    const gradients = app.ws!.gradients;
    const list: [MenuItem, () => unknown][] = [
      ["صور من الجهاز…", () => picker.click()],
      ...(app.phone ? [] : [["لصق صورة", () => boards.paste()] as [MenuItem, () => unknown]]),
      [{ label: t("اللون الحالي {0}", app.ws!.color), raw: true, colors: [app.ws!.color] }, () => boards.add([{ kind: "color", size: "small", colors: [app.ws!.color], text: "" }])],
      ...(p.colors.length ? [[{ label: p.name, raw: true, colors: p.colors.slice(0, 5).map((c) => c.hex) }, () => boards.add([{ kind: "palette", size: "wide", colors: p.colors.slice(0, 12).map((c) => c.hex), text: p.name }])] as [MenuItem, () => unknown]] : []),
      ...(gradients.length ? [["تدرج محفوظ…", async () => {
        const i = await app.choose("تدرج محفوظ…", gradients.slice(0, 40).map((g) => ({ label: g.name, raw: true, colors: g.stops.map((s) => s.hex) })));
        if (i != null) boards.add([{ kind: "gradient", size: "wide", gradient: gradients[i] }]);
      }] as [MenuItem, () => unknown]] : []),
      ["ملاحظة", async () => { if (await boards.add([{ kind: "note", size: "small", text: "" }])) writing = boards.current!.items.at(-1)!.id; }],
    ];
    const i = await app.choose("ماذا تضيف؟", list.map(([l]) => l), anchorOf(e));
    if (i != null) await list[i][1]();
  }
  async function menu(item: BoardItem, e: MouseEvent) {
    const list: [MenuItem, () => unknown][] = [];
    const p = item.picture;
    if (item.kind === "picture" && p) {
      const shades = (p.colors ?? []).map((c) => ({ hex: c.hex, share: c.percent }));
      const name = p.name ?? t("صورة");
      list.push(
        ["استخراج ألوانها", async () => { images.pending = await boards.file(p); app.page = 3; }],
        ["اختبار نص فوقها", async () => { backdrop.show(name, await boards.file(p)); app.page = 2; }],
      );
      if (shades.length) list.push(["استخدام ألوانها في…", () => sendColors({ name, colors: shades })]);
    } else if (item.kind === "color" && item.colors) {
      const hex = item.colors[0];
      list.push(["نسخ اللون", () => app.copy(hex)], ["فتح في منتقي الألوان", () => { app.edit([{ op: "setColor", hex }]); app.page = 0; }], ["استخدام كلون للنص", () => useInContrast(hex, "fg")], ["استخدام كلون للخلفية", () => useInContrast(hex, "bg")]);
    } else if (item.kind === "palette" && item.colors) list.push(["استخدام في…", () => sendColors({ name: item.text || board!.name, colors: item.colors!.map((hex) => ({ hex })) })]);
    else if (item.kind === "gradient" && item.gradient) list.push(["فتح في تدرج الألوان", () => openGradient($state.snapshot(item.gradient!) as typeof item.gradient & {})]);
    else if (item.kind === "note") list.push(["تعديل الملاحظة", () => (writing = item.id)]);
    if (app.phone) list.push(["تغيير الحجم", async () => {
      const i = await app.choose("تغيير الحجم", SIZES.map((size) => ({ label: SIZE_NAMES[size], on: size === item.size })));
      if (i != null) await boards.change(item, { size: SIZES[i] });
    }]);
    const at = board!.items.findIndex((i) => i.id === item.id);
    if (at > 0) list.push(["نقل إلى الموضع السابق", () => shift(item, -1)]);
    if (at < board!.items.length - 1) list.push(["نقل إلى الموضع التالي", () => shift(item, 1)]);
    list.push(["حذف من اللوحة", () => boards.remove(item)]);
    const i = await app.choose(label(item), list.map(([l]) => l), anchorOf(e));
    if (i != null) try { await list[i][1](); } catch (error) { app.fail(error); }
  }
  async function shift(item: BoardItem, by: number) {
    const from = board!.items.findIndex((i) => i.id === item.id);
    const to = from + by;
    if (to < 0 || to >= board!.items.length) return;
    await boards.save({ ...board!, items: moved(board!.items, from, to) });
    await tick();
    grid?.querySelector<HTMLElement>(`[data-id="${item.id}"]`)?.focus({ preventScroll: false });
  }
  function key(item: BoardItem, e: KeyboardEvent) {
    const rtl = app.language === "ar";
    const step = { ArrowLeft: rtl ? 1 : -1, ArrowRight: rtl ? -1 : 1, ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (step && (e.ctrlKey || e.metaKey)) { e.preventDefault(); shift(item, step); }
    else if (step) {
      const all = [...grid!.querySelectorAll<HTMLElement>(".tile")];
      const next = all[all.findIndex((x) => x.dataset.id === item.id) + step];
      if (next) { e.preventDefault(); next.focus(); }
    } else if (e.key === "Delete" || e.key === "Backspace") { e.preventDefault(); boards.remove(item); }
    else if (e.key === "Enter") { e.preventDefault(); if (item.kind === "note") writing = item.id; else grid!.querySelector<HTMLElement>(`[data-id="${item.id}"] [aria-haspopup]`)?.click(); }
  }

  // Dragging: a press that moves six pixels lifts the tile, and the others make room as it passes them.
  let press: { id: string; x: number; y: number } | null = null;
  function lift(item: BoardItem, e: PointerEvent) {
    if (e.button !== 0 || writing === item.id) return;
    press = { id: item.id, x: e.clientX, y: e.clientY };
    const move = (m: PointerEvent) => {
      if (!press) return;
      if (!lifted) {
        if (Math.hypot(m.clientX - press.x, m.clientY - press.y) < 6 || m.pointerType === "touch") return;
        lifted = press.id;
        order = [...board!.items];
      }
      m.preventDefault();
      const over = document.elementsFromPoint(m.clientX, m.clientY).map((x) => x.closest<HTMLElement>(".tile")).find((x) => x && x.dataset.id !== lifted);
      if (!over || !order) return;
      const from = order.findIndex((i) => i.id === lifted), to = order.findIndex((i) => i.id === over.dataset.id);
      const r = over.getBoundingClientRect();
      // Past the middle of the other tile, so two tiles of different sizes don't trade places back and forth.
      const after = m.clientY > r.top + r.height * 0.5 || (app.language === "ar" ? m.clientX < r.left + r.width / 2 : m.clientX > r.left + r.width / 2);
      if (to >= 0 && from !== to && (to < from) !== after) order = moved(order, from, to);
    };
    const drop = async () => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", drop);
      removeEventListener("pointercancel", cancel);
      press = null;
      const next = order;
      lifted = "";
      if (next && next.map((i) => i.id).join() !== board!.items.map((i) => i.id).join()) await boards.save({ ...board!, items: next });
      order = null;
    };
    const cancel = () => { order = null; drop(); };
    addEventListener("pointermove", move);
    addEventListener("pointerup", drop);
    addEventListener("pointercancel", cancel);
  }
  async function write(item: BoardItem, text: string | null) {
    if (writing !== item.id) return;
    writing = "";
    const next = text?.trim().slice(0, MAX_NOTE) ?? item.text ?? "";
    if (!next) await boards.remove(item);
    else if (next !== item.text) await boards.change(item, { text: next });
  }
</script>

<svelte:window onpaste={(e) => { if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) { e.preventDefault(); const files = [...(e.clipboardData?.files ?? [])]; if (files.length) boards.addPictures(files); else boards.paste(); } }} />

<input class="files" type="file" accept={PICTURES} multiple bind:this={picker} tabindex="-1" aria-hidden="true" onchange={(e) => { boards.addPictures([...(e.currentTarget.files ?? [])]); e.currentTarget.value = ""; }} />

{#snippet busy()}{#if boards.adding}<span class="muted" role="status">{t("جارٍ إضافة الصور: {0}", boards.adding)}</span>{/if}{/snippet}
{#if app.compact}
  {#if board}
    <div class="bar one">
      <Select options={boards.list.map((b) => b.name)} raw value={boards.list.findIndex((b) => b.id === board.id)} onchange={(i) => (boards.id = boards.list[i].id)} label={t("لوحة الإلهام")} grow />
      <button class="round" onclick={make} title={t("لوحة إلهام جديدة")} aria-label={t("لوحة إلهام جديدة")}><Icon name="plus" size={17} /></button>
    </div>
  {/if}
  {@render busy()}
{:else}
<div class="bar">
  {#if board}<Select options={boards.list.map((b) => b.name)} raw value={boards.list.findIndex((b) => b.id === board.id)} onchange={(i) => (boards.id = boards.list[i].id)} label={t("لوحة الإلهام")} width={220} />{/if}
  <button class="round" onclick={make} title={t("لوحة إلهام جديدة")} aria-label={t("لوحة إلهام جديدة")}><Icon name="plus" size={17} /></button>
  <button class="pill pill-accent" onclick={add} aria-haspopup="menu"><Icon name="photo" size={16} />{t("إضافة")}</button>
  {@render busy()}
  {#if board}<button class="round end" onclick={manage} aria-haspopup="menu" title={t("خيارات لوحة الإلهام")} aria-label={t("خيارات لوحة الإلهام")}><Icon name="dots" size={17} /></button>{/if}
</div>
{/if}

{#if board && colors.length}
  <section class="glass card sum" aria-label={t("ألوان لوحة الإلهام")}>
    {#if !app.compact}<b>{t("ألوانها")}</b>{/if}
    <div class="colors">{#each colors as c (c.hex)}<button style:background={c.hex} style:flex={Math.max(8, Math.sqrt(c.share) * 6)} onclick={() => app.copy(c.hex)} title={t("نسخ {0}", c.hex)} aria-label={t("نسخ {0}", c.hex)}></button>{/each}</div>
    <button class="pill" onclick={() => newPalette(board.name, colors.map((c) => c.hex))}>{t("حفظ كلوحة")}</button>
    {#if !app.compact}<button class="round" onclick={send} aria-haspopup="menu" title={t("استخدام في…")} aria-label={t("استخدام في…")}><Icon name="send" size={16} /></button>{/if}
  </section>
{/if}

{#if items.length}
  <ul class="grid" class:dragging={!!lifted} bind:this={grid} aria-label={board?.name}>
    {#each items as item (item.id)}
      <li class={item.size} animate:flip={{ duration: app.motion ? 180 : 0 }}>
        <BoardTile {item} label={label(item)} lifted={lifted === item.id} editing={writing === item.id} onmenu={(e) => menu(item, e)} onsize={() => boards.change(item, { size: nextSize(item.size) })} onkey={(e) => key(item, e)} onlift={(e) => lift(item, e)} ontext={(text) => write(item, text)} />
      </li>
    {/each}
  </ul>
  <p class="muted hint desk">{t("اسحب عنصراً لنقله، أو استخدم Ctrl مع الأسهم.")}</p>
{:else}
  <section class="glass card empty">
    <Icon name="layout-board" size={36} />
    <h2>{t("اجمع ما يلهمك في مكان واحد")}</h2>
    <p class="muted">{t(app.phone ? "أضف صوراً وألواناً وتدرجات وملاحظات. تُحفظ على هاتفك فقط." : "أفلت صوراً هنا أو الصقها، وأضف إليها ألواناً وتدرجات وملاحظات. تُحفظ على جهازك فقط.")}</p>
    <div class="starts">
      <button class="pill" class:pill-accent={!app.compact} onclick={() => picker.click()}><Icon name="upload" size={16} />{t("اختيار صور")}</button>
      <button class="pill desk" onclick={() => boards.paste()}><Icon name="copy" size={16} />{t("لصق صورة")}</button>
    </div>
  </section>
{/if}

{#if app.compact}
  <Dock
    before={board ? { icon: "send", label: t("استخدام في…"), run: send, disabled: !colors.length, menu: true } : undefined}
    main={{ icon: "plus", label: t("إضافة"), run: add, menu: true }}
    after={board ? { icon: "dots", label: t("خيارات"), run: manage, menu: true } : undefined}
  />
{/if}

<style>
  .files {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
    pointer-events: none;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    position: relative;
    z-index: 3;
  }
  .end {
    margin-inline-start: auto;
  }
  .one {
    flex-wrap: nowrap;
  }
  :global(:root.compact) .sum {
    flex-wrap: nowrap;
    gap: 10px;
    padding: 8px;
  }
  :global(:root.compact) .colors {
    flex-basis: 0;
    height: 44px;
  }
  :global(:root.compact) .grid {
    gap: 10px;
  }
  :global(:root.compact) .empty {
    padding: 44px 20px;
  }
  .sum {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
    padding: 12px 18px;
  }
  .sum b {
    font-weight: 600;
  }
  .colors {
    flex: 1 1 200px;
    display: flex;
    height: 40px;
    border-radius: 13px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .colors button {
    min-width: 0;
  }
  .grid {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(158px, 1fr));
    grid-auto-rows: 158px;
    grid-auto-flow: dense;
    gap: 14px;
  }
  li {
    display: grid;
    min-width: 0;
    min-height: 0;
  }
  li.wide,
  li.large {
    grid-column: span 2;
  }
  li.tall,
  li.large {
    grid-row: span 2;
  }
  li > :global(.tile) {
    grid-column: 1;
    grid-row: 1;
  }
  .hint {
    margin: 0;
    font-size: var(--text-caption);
  }
  .empty {
    display: grid;
    justify-items: center;
    gap: 12px;
    padding: 64px 28px;
    text-align: center;
  }
  .empty h2 {
    margin: 0;
    font-size: var(--text-feature);
    font-weight: 600;
  }
  .empty p {
    margin: 0;
    max-width: 52ch;
  }
  .starts {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    margin-top: 8px;
  }
</style>
