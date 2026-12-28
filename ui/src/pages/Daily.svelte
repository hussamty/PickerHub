<script lang="ts">
  // Palette of the day. Today's palette is the same for everyone and changes at midnight; every other one
  // is open in the gallery, all the time. The palettes and the choice of the day come from Rust
  // (src/collection.rs), and what is done to a palette here lives in lib/studio.svelte.ts.
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { app } from "../lib/app.svelte";
  import { collection, localDate, words } from "../lib/collection.svelte";
  import { sendColors, anchorOf } from "../lib/actions";
  import { NO_FILTERS, type Filters } from "../lib/gallery";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import { pageLevel } from "../lib/page-level.svelte";
  import { studio } from "../lib/studio.svelte";
  import type { CollectionPalette, Discovery, PaletteScheme } from "../lib/types";
  import Choice from "../components/Choice.svelte";
  import DailyStage, { type Card } from "../components/DailyStage.svelte";
  import Gallery from "../components/Gallery.svelte";
  import Icon from "../components/Icon.svelte";
  import PaletteStudio from "../components/PaletteStudio.svelte";
  import PosterCard from "../components/PosterCard.svelte";
  import Sheet from "../components/Sheet.svelte";

  let archive = $state(false);
  let top: HTMLElement;
  let stage = $state<DailyStage | null>(null);
  const today = $derived(collection.days.length ? collection.get(collection.days[0]) : undefined);
  const dayId = $derived(`day-${collection.today}`);
  const seen = $derived(app.ws!.discoveries.some((d) => d.id === dayId));
  // The envelope is there for those who like it, once a day, until it is opened.
  let opened = $state("");
  const sealed = $derived((app.preview || app.ws!.dailyEnvelope === true) && !seen && opened !== collection.today);
  const locale = $derived(app.language === "ar" ? "ar-EG-u-nu-latn" : "en-GB");
  const long = $derived(collection.today ? new Date(collection.today + "T12:00").toLocaleDateString(locale, { weekday: "long", day: "numeric", month: "long" }) : "");
  const weekday = (back: number) => (back === 0 ? t("اليوم") : back === 1 ? t("أمس") : new Date(localDate(back) + "T12:00").toLocaleDateString(locale, { weekday: "long" }));

  onMount(() => {
    collection.load();
    // The day turns at midnight, also on a computer that was asleep.
    const tick = setInterval(() => collection.load(), 30_000);
    const wake = () => document.visibilityState === "visible" && collection.load();
    document.addEventListener("visibilitychange", wake);
    return () => { clearInterval(tick); document.removeEventListener("visibilitychange", wake); };
  });
  $effect(() => {
    if (!today || sealed) return;
    if (app.daily.place === "today") studio.open(today);
    if (!seen) keep(today);
  });
  $effect(() => {
    if (app.daily.place === "one" && app.daily.id && collection.set && studio.palette?.id !== app.daily.id) {
      const p = collection.get(app.daily.id);
      if (p) studio.open(p); else app.daily.place = "today";
    }
  });

  const roles = (s: PaletteScheme) => ({ background: s.background, surface: s.surface, primary: s.fills[0].hex, accent: s.fills[1].hex, text: s.text, muted: s.muted, border: s.line });
  let keeping = "";
  /** Today's palette joins the archive, in a form earlier versions can show too. */
  async function keep(p: CollectionPalette) {
    if (keeping === dayId) return;
    keeping = dayId;
    try {
      const view = await ipc.paletteView(p.colors);
      const discovery: Discovery = { id: dayId, name: p.name.ar, english: p.name.en, createdAt: new Date().toISOString().replace(/\.\d+Z$/, "Z"), light: roles(view.light), dark: roles(view.dark), colors: [...p.colors], palette: p.id };
      await app.edit([{ op: "archive", discovery }]);
    } catch { keeping = ""; }
  }
  async function open(p: CollectionPalette) {
    app.daily.place = p.id === today?.id ? "today" : "one";
    app.daily.id = p.id;
    app.daily.from = undefined;
    studio.open(p);
    requestAnimationFrame(() => top.closest("main")?.scrollTo({ top: 0, behavior: app.motion ? "smooth" : "auto" }));
  }
  /** One palette leads back to the gallery, or to the tool that sent it here. */
  function leave() {
    const { from } = app.daily;
    app.daily.from = undefined;
    app.daily.place = from === undefined ? "gallery" : "today";
    if (from !== undefined) app.page = from;
  }
  pageLevel(() => (app.daily.place === "one" && studio.palette ? { title: words(studio.palette.name), back: leave } : null));
  const savedKeys = $derived(new Set(app.ws!.palettes.map((p) => p.colors.map((c) => c.hex.toUpperCase()).join())));
  async function save(p: CollectionPalette) {
    if (savedKeys.has(p.colors.join())) return;
    if (await app.edit([{ op: "addPalette", name: words(p.name), colors: [...p.colors] }], "حُفظت اللوحة {0}", { args: [words(p.name)], color: p.colors[2] })) collection.like(p, 2);
  }
  async function reveal(): Promise<Card[] | null> {
    if (!today) return null;
    const names = await ipc.names([...today.colors]);
    return today.colors.map((hex, i) => ({ hex, ink: today!.on[i], label: t(["الخلفية", "النص", "اللون الرئيسي", "اللون المساعد", "اللون المميّز"][i]), code: hex, name: app.language === "en" ? names[i].english : names[i].name }));
  }
  const forYou = $derived(collection.forYou(6));
  const old = (d: Discovery) => d.colors ?? [d.light.background, d.light.text, d.light.primary, d.light.accent, d.light.surface].filter(Boolean);
</script>

<div class="top" class:bare={app.compact && app.daily.place === "one"} bind:this={top}>
  {#if app.compact}
    {#if app.daily.place !== "one"}<Choice wide options={["اليوم", "المعرض"]} value={app.daily.place === "gallery" ? 1 : 0} onchange={(i) => (app.daily.place = i ? "gallery" : "today")} label="طريقة العرض" />{/if}
  {:else if app.daily.place === "one"}
    <button class="pill" onclick={() => (app.daily.place = "gallery")}><Icon name="chevron-left" size={16} class="flip" />{t("المعرض")}</button>
    <button class="pill" onclick={() => (app.daily.place = "today")}>{t("اليوم")}</button>
  {:else}
    <Choice options={["اليوم", "المعرض"]} value={app.daily.place === "gallery" ? 1 : 0} onchange={(i) => (app.daily.place = i ? "gallery" : "today")} label={t("طريقة العرض")} />
  {/if}
</div>

{#if !collection.set || !today}
  <div class="wait" aria-busy="true"></div>
{:else if app.daily.place === "gallery"}
  <Gallery filters={app.daily.filters} onfilter={(f: Filters) => (app.daily.filters = f)} onopen={open} onsave={save} onarchive={app.ws!.discoveries.length ? () => (archive = true) : undefined} />
{:else if app.daily.place === "today" && sealed}
  <div class="envelope" out:fade={{ duration: app.motion ? 220 : 0 }}>
    <DailyStage bind:this={stage} sealed serial={(new Date(collection.today + "T12:00").getTime() / 864e5) % 100 | 0} onopen={reveal} oncopy={(c) => app.copy(c.hex)} ondone={() => setTimeout(() => (opened = collection.today), app.motion ? 900 : 0)} />
    <button class="pill pill-accent open" onclick={() => stage?.open()}><Icon name="mail-opened" size={17} />{t("افتح لوحة اليوم")}</button>
  </div>
{:else if studio.palette}
  <PaletteStudio when={app.daily.place === "today" ? long : ""}>
  {#if app.daily.place === "today"}
    {#if collection.weekly && app.ws!.weeklyPalettes === undefined}
      <section class="glass card offer">
        <div>
          <b>{t("سبع لوحات جديدة كل أسبوع؟")}</b>
          <p>{t("ملف واحد صغير موقّع من صفحة المشروع على GitHub. لا حساب ولا معرّف، ولا يُرسل شيء عنك أو عن مكتبتك. يرى GitHub عنوان جهازك على الإنترنت كما في أي تنزيل.")}</p>
        </div>
        <button class="pill pill-accent" onclick={() => collection.setWeekly(true)}>{t("نعم، أريدها")}</button>
        <button class="pill" onclick={() => collection.setWeekly(false)}>{t("لا، شكراً")}</button>
      </section>
    {/if}
    <section class="row-of">
      <h3>{t("هذا الأسبوع")}</h3>
      <div class="week">{#each collection.days as id, back (id + back)}{@const p = collection.get(id)}{#if p}<PosterCard palette={p} caption={weekday(back)} current={back === 0} saved={savedKeys.has(p.colors.join())} onopen={() => open(p)} onsave={() => save(p)} />{/if}{/each}</div>
    </section>
  {/if}
  {#if forYou.length}
    <section class="row-of">
      <h3>{t("لك")}</h3>
      <p class="muted">{t("بحسب ما حفظته واستعملته. يبقى هذا على جهازك.")}</p>
      <div class="week six">{#each forYou as p (p.id)}<PosterCard palette={p} saved={savedKeys.has(p.colors.join())} onopen={() => open(p)} onsave={() => save(p)} />{/each}</div>
    </section>
  {/if}
  <button class="pill all" onclick={() => { app.daily.filters = NO_FILTERS; app.daily.place = "gallery"; top.closest("main")?.scrollTo({ top: 0 }); }}><Icon name="layout-grid" size={17} />{t("كل اللوحات ({0})", collection.set.palettes.length)}</button>
  </PaletteStudio>
{/if}

{#if archive}
  <Sheet title={t("لوحات الأيام السابقة")} onclose={() => (archive = false)} width={560} height={560}>
    <ul class="archive">
      {#each app.ws!.discoveries as d (d.id)}
        {@const p = d.palette ? collection.get(d.palette) : undefined}
        <li>
          <button onclick={(e) => { if (p) { archive = false; open(p); } else sendColors({ name: app.language === "en" ? (d.english ?? d.name) : d.name, colors: old(d).map((hex) => ({ hex })) }, anchorOf(e)); }}>
            <span class="colors">{#each old(d) as hex, i (i)}<i style:background={hex}></i>{/each}</span>
            <b>{app.language === "en" ? (d.english ?? d.name) : d.name}</b>
            <span class="muted">{new Date(d.createdAt).toLocaleDateString(locale, { day: "numeric", month: "short", year: "numeric" })}</span>
          </button>
        </li>
      {/each}
    </ul>
  </Sheet>
{/if}

<style>
  .top {
    display: flex;
    gap: 10px;
    margin-bottom: -4px;
  }
  .top.bare {
    display: none;
  }
  .top :global(.flip:dir(rtl)) {
    transform: scaleX(-1);
  }
  .wait {
    height: 460px;
    border-radius: 28px;
    background: var(--tint);
  }
  .envelope {
    display: grid;
    justify-items: center;
    gap: 6px;
    padding: 30px 0 60px;
  }
  .envelope :global(.stage) {
    width: 100%;
  }
  .offer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    margin-top: 26px;
    padding: 18px 22px;
  }
  .offer div {
    flex: 1 1 340px;
  }
  .offer p {
    font-size: var(--text-label);
    color: var(--muted);
    text-wrap: pretty;
  }
  .row-of {
    margin-top: 34px;
  }
  h3 {
    font-size: var(--text-heading);
    font-weight: 600;
  }
  .row-of p {
    font-size: var(--text-label);
  }
  .week {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 14px;
    margin-top: 14px;
    /* Room for the ring around today's poster. */
    padding: 6px;
    margin-inline: -6px;
  }
  .six {
    grid-template-columns: repeat(6, minmax(0, 1fr));
  }
  .all {
    display: flex;
    margin: 30px auto 0;
  }
  .archive button {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 14px;
    width: 100%;
    min-height: 52px;
    padding: 6px 10px;
    border-radius: 14px;
    text-align: start;
    font-size: var(--text-body);
  }
  .archive button:hover {
    background: var(--tint);
  }
  .archive b {
    font-weight: 600;
  }
  .colors {
    display: flex;
    width: 128px;
    height: 34px;
    border-radius: 9px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .colors i {
    flex: 1;
  }
  :global(:root.compact) .row-of {
    margin-top: 12px;
  }
  :global(:root.compact) .all {
    margin: 4px auto 6px;
  }
  @media (max-width: 900px) {
    .week {
      grid-template-columns: repeat(7, 132px);
      overflow-x: auto;
      scroll-snap-type: x proximity;
      scrollbar-width: none;
    }
    .week::-webkit-scrollbar {
      display: none;
    }
    .six {
      grid-template-columns: repeat(6, 132px);
    }
  }
</style>
