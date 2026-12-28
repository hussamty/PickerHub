<script lang="ts">
  // The history as a deck of cards beside a sheet of every color.
  import { untrack } from "svelte";
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { addToPalette, anchorOf, sendColors, useInContrast } from "../lib/actions";
  import { inkForHex } from "../lib/color-tools";
  import { pageLevel } from "../lib/page-level.svelte";
  import { CAMERA_PAGE } from "../lib/tools";
  import type { NameRow } from "../lib/types";
  import ColorTile from "../components/ColorTile.svelte";
  import Dock from "../components/Dock.svelte";
  import Icon from "../components/Icon.svelte";
  import DeckView from "../components/DeckView.svelte";

  let index = $state(app.tools.historyIndex);
  let rows = $state<Record<string, NameRow>>({});
  let limit = $state(app.ws!.limit);
  // Asked again only when the history itself changes: every edit replaces the library snapshot.
  const historyKey = $derived(app.ws!.history.join());
  $effect(() => {
    void historyKey;
    untrack(() => ipc.names(app.ws!.history).then((r) => (rows = Object.fromEntries(r.map((x) => [x.hex, x])))).catch((e) => app.fail(e)));
  });
  const name = (hex: string) => (rows[hex] ? (app.language === "en" ? rows[hex].english : rows[hex].name) : hex);
  const items = $derived(app.ws!.history.map((hex) => ({ hex, name: name(hex) })));
  const top = $derived(app.ws!.history[index] ?? "");

  async function clear() {
    if (await app.edit([{ op: "clearHistory" }], "مُسح السجل ({0})", { args: [app.ws!.history.length] })) index = 0;
  }
  async function actions(e: MouseEvent) {
    const i = await app.choose(
      "خيارات اللون",
      ["نسخ رمز اللون", "استخدام كلون للنص", "استخدام كلون للخلفية"],
      (e.currentTarget as HTMLElement).getBoundingClientRect(),
    );
    if (i === 0) app.copy(top);
    if (i === 1) useInContrast(top, "fg");
    if (i === 2) useInContrast(top, "bg");
  }
  $effect(() => {
    app.tools.historyIndex = index;
  });

  // In a narrow window: every color in a grid, as in a palette. A long press chooses several.
  let choosing = $state(false);
  let chosen = $state<string[]>([]);
  const picked = $derived(items.filter((c) => chosen.includes(c.hex)));
  const stop = () => { choosing = false; chosen = []; };
  pageLevel(() => (choosing ? { title: t("المحدد: ") + picked.length, back: stop } : null));
  function press(hex: string) {
    if (!choosing) app.copy(hex);
    else chosen = chosen.includes(hex) ? chosen.filter((h) => h !== hex) : [...chosen, hex];
  }
  const forget = (hex: string) => app.edit([{ op: "forget", hex }], "حُذف {0}", { args: [name(hex)], color: hex });
  const open = (hex: string) => { app.edit([{ op: "setColor", hex }]); app.page = 0; };
  async function menu(hex: string, e: MouseEvent) {
    const anchor = anchorOf(e);
    const list: [string, () => unknown][] = [
      ["فتح في منتقي الألوان", () => open(hex)],
      ["إضافة إلى لوحة…", () => addToPalette([hex], anchor)],
      ["استخدام كلون للنص", () => useInContrast(hex, "fg")],
      ["استخدام كلون للخلفية", () => useInContrast(hex, "bg")],
      ["حذف من السجل", () => forget(hex)],
    ];
    const i = await app.choose(name(hex), list.map(([l]) => l), anchor);
    if (i != null) await list[i][1]();
  }
  async function more(e: MouseEvent) {
    const list: [string, () => unknown][] = [
      ["تحديد عدة ألوان", () => (choosing = true)],
      ["عدد الألوان المحفوظة", async () => {
        const n = parseInt((await app.prompt("عدد الألوان المحفوظة", String(app.ws!.limit), "من 1 إلى 256")) ?? "", 10);
        if (n) app.setting("limit", (limit = Math.max(1, Math.min(256, n))));
      }],
      ["مسح السجل", clear],
    ];
    const i = await app.choose("سجل الألوان", list.map(([l]) => l), anchorOf(e));
    if (i != null) await list[i][1]();
  }
  const send = (e: MouseEvent) => sendColors({ name: t("سجل الألوان"), colors: choosing ? picked : items }, anchorOf(e));
</script>

{#if app.ws!.history.length === 0}
  <section class="glass empty">
    <Icon name="history" size={36} />
    <h2>{t("سجلك يبدأ بلون")}</h2>
    <p class="muted">{t(app.phone ? "كل لون تنسخه أو تلتقطه يظهر هنا، فتعود إليه متى شئت." : "اضغط القطّارة لاختيار لون من شاشتك.")}</p>
  </section>
  {#if app.phone}<Dock before={{ icon: "photo", label: t("من صورة"), run: () => (app.page = 3) }} main={{ icon: "camera", label: t("الكاميرا"), run: () => (app.page = CAMERA_PAGE) }} />{/if}
{:else if app.compact}
  <div class="tiles">
    {#each items as c (c.hex)}
      <ColorTile hex={c.hex} name={c.name} ink={inkForHex(c.hex)} {choosing} chosen={chosen.includes(c.hex)} onpress={() => press(c.hex)} onmenu={(e) => menu(c.hex, e)} onhold={() => { choosing = true; if (!chosen.includes(c.hex)) chosen = [...chosen, c.hex]; }} />
    {/each}
  </div>
  {#if choosing}
    <Dock
      before={{ icon: "plus", label: t("إلى لوحة"), run: (e) => addToPalette(picked.map((c) => c.hex), anchorOf(e)), disabled: !picked.length, menu: true }}
      main={{ icon: "send", label: t("استخدام في…"), run: send, disabled: !picked.length, menu: true }}
      after={{ icon: "x", label: t("إلغاء"), run: stop }}
    />
  {:else}
    <Dock main={{ icon: "send", label: t("استخدام في…"), run: send, menu: true }} after={{ icon: "dots", label: t("خيارات"), run: more, menu: true }} />
  {/if}
{:else}
  <DeckView {items} bind:index title={t("كل الألوان")}>
    {#snippet actions()}
      <button class="round" onclick={() => app.copy(top)} title={t("نسخ اللون")} aria-label={t("نسخ اللون")}><Icon name="copy" size={16} /></button>
      <button class="round" onclick={() => open(top)} title={t("فتح في منتقي الألوان")} aria-label={t("فتح في منتقي الألوان")}><Icon name="color-picker" size={16} /></button>
      <button class="round" onclick={(e) => addToPalette([top], anchorOf(e))} aria-haspopup="menu" title={t("إضافة إلى لوحة")} aria-label={t("إضافة إلى لوحة")}><Icon name="plus" size={16} /></button>
      <button class="round" onclick={actions} title={t("خيارات اللون")} aria-label={t("خيارات اللون")}><Icon name="dots" size={16} /></button>
      <button class="round" onclick={() => forget(top)} title={t("حذف من السجل")} aria-label={t("حذف من السجل")}><Icon name="trash" size={16} /></button>
    {/snippet}
    {#snippet extra()}
      <button class="round" onclick={(e) => sendColors({ name: t("سجل الألوان"), colors: items }, anchorOf(e))} aria-haspopup="menu" title={t("استخدام ألوان السجل في…")} aria-label={t("استخدام ألوان السجل في…")}><Icon name="send" size={16} /></button>
      <button class="round" onclick={clear} title={t("مسح السجل")} aria-label={t("مسح السجل")}><Icon name="trash" size={16} /></button>
    {/snippet}
    {#snippet below()}
      <section class="glass limit">
        <span class="muted small">{t("عدد الألوان المحفوظة")}</span>
        <div class="row">
          <input class="field code" type="number" min="1" max="256" bind:value={limit} aria-label={t("عدد الألوان المحفوظة")} />
          <button class="pill" onclick={() => app.setting("limit", Math.max(1, Math.min(256, Math.round(limit))))}>{t("تطبيق")}</button>
        </div>
      </section>
    {/snippet}
  </DeckView>
{/if}

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: 6px;
    padding: 48px 24px;
    text-align: center;
  }
  .empty h2 {
    margin: 8px 0 0;
    font-size: var(--text-heading);
  }
  .empty p {
    margin: 0;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px;
    /* Room for the ring of a chosen color. */
    padding-top: 5px;
  }
  .limit {
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .row {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .row input {
    width: 150px;
  }
  .small {
    font-size: var(--text-label);
  }
</style>
