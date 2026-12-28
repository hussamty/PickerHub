<script lang="ts">
  // One palette, whole: its poster and name in its own colors, the five colors to copy, lock or change,
  // what to do with it, how it looks on real work, and what goes on what. The five colors are the same in
  // light and dark; only ground and ink change places (src/palette_engine.rs).
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { app } from "../lib/app.svelte";
  import { drawArt } from "../lib/art";
  import { MOOD_LABELS, collection, words } from "../lib/collection.svelte";
  import { ratioText } from "../lib/contrast";
  import { checkContrast, exportColors, makeTheme, openGradient, sendColors, anchorOf, type Source } from "../lib/actions";
  import { gradientFrom } from "../lib/gradient";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import { pageSteps } from "../lib/page-steps.svelte";
  import { posterPng } from "../lib/poster";
  import { PARTS, studio, type Tuning } from "../lib/studio.svelte";
  import type { Five, PaletteFacts } from "../lib/types";
  import Choice from "./Choice.svelte";
  import ColorPopover from "./ColorPopover.svelte";
  import Dock from "./Dock.svelte";
  import Icon from "./Icon.svelte";
  import PaletteScene, { SCENES, SCENE_LABELS } from "./PaletteScene.svelte";

  let { when = "", children }: { /** The day it belongs to, in words. */ when?: string; /** What comes after it on the page. */ children?: Snippet } = $props();
  const p = $derived(studio.palette!);
  const view = $derived(studio.view);
  let dark = $state(app.theme === "dark");
  let scene = $state(0);
  let speech = $state(app.language === "en" ? 1 : 0);
  let editing = $state<{ part: number; anchor: DOMRect } | null>(null);
  let busy = $state(false);

  const steps = pageSteps(() => ({ id: p.id, ...studio.work }), (w) => studio.set({ from: w.from, tuning: w.tuning, locked: w.locked }));
  /** A press is a step of its own; only a drag's changes are joined into one. */
  const act = (what: () => unknown) => {
    steps.close();
    what();
  };
  let opened = studio.palette!.id;
  $effect.pre(() => {
    if (p.id === opened) return;
    opened = p.id;
    steps.reset(JSON.stringify({ id: p.id, ...studio.work }));
  });

  const scheme = $derived(view ? (dark ? view.dark : view.light) : null);
  const tones = $derived<Five>(dark ? [studio.colors[1], studio.colors[0], studio.colors[2], studio.colors[3], studio.colors[4]] : studio.colors);
  const name = $derived(words(p.name));
  const title = $derived(studio.changed ? t("{0} (معدّلة)", name) : name);
  const edition = $derived(collection.set?.editions.find((e) => e.id === p.edition));
  const SHARE = [2.1, 1.25, 2.1, 1.35, 1];
  const source = $derived<Source>({ name: title, colors: studio.colors.map((hex, i) => ({ hex, name: t(PARTS[i]), share: [38, 12, 30, 14, 6][i] })) });
  const added = $derived(studio.changed ? [] : PARTS.filter((_, i) => studio.made[i]).map((x) => t(x)));
  const saved = $derived(app.ws!.palettes.find((x) => x.colors.length === 5 && x.colors.every((c, i) => c.hex.toUpperCase() === studio.colors[i])));

  async function save() {
    if (saved) {
      app.paletteId = saved.id;
      app.page = 1;
      return;
    }
    if (!scheme || busy) return;
    busy = true;
    const colors = [...studio.colors];
    const done = await app.edit([{ op: "addPalette", name: title.slice(0, 100), colors }], "حُفظت اللوحة {0}", { args: [title], color: colors[2] });
    const made = app.ws!.palettes.at(-1);
    if (done && made) {
      const [background, text, primary, accent] = colors;
      await app.edit([{ op: "setRoles", id: made.id, roles: { background, text, primary, accent } }]);
      collection.like(p, 2);
    }
    busy = false;
  }
  async function theme() {
    if (await makeTheme(source)) collection.like(p, 3);
  }
  const gradient = () => openGradient(gradientFrom(title, [studio.colors[2], studio.colors[3], studio.colors[4]]));
  async function share(e: Event) {
    const anchor = anchorOf(e);
    const i = await app.choose("تصدير", ["ملصق للمشاركة (PNG)", "ألوان بصيغة أخرى…", "نسخ كل الألوان"], anchor);
    if (i === 0) {
      try {
        const png = await posterPng(p.art, p.id, studio.colors, view!.on, title, studio.changed ? " " : words(p.note) || " ", dark);
        if (await ipc.exportPng(title, png)) app.toast("حُفظ الملف");
      } catch (err) { app.fail(err); }
    } else if (i === 1) await exportColors(title, source.colors.map((c) => [c.name!, c.hex]), anchor);
    else if (i === 2) app.copy(studio.colors.join("\n"), true);
  }
  /** The user's own brand color takes the lead, and the rest is found around it. */
  const brand = $derived(app.ws!.brandLocks.primary ?? Object.values(app.ws!.brandLocks)[0]);
  function useBrand() {
    const base = [...studio.colors] as Five;
    base[2] = brand;
    studio.shuffle([false, false, true, false, false], base);
  }
  const SLIDERS: [keyof Tuning, string, string, string][] = [
    ["warmth", "الدفء", "أبرد", "أدفأ"],
    ["depth", "درجة الإضاءة", "أفتح", "أغمق"],
    ["energy", "قوة الألوان", "أهدأ", "أقوى"],
  ];
  const GROUPS: [PaletteFacts["pairs"][number]["use"], string, string][] = [
    ["text", "لكل النصوص", "4.5:1 أو أكثر"],
    ["large", "للنص الكبير والأيقونات", "3:1 أو أكثر"],
    ["decoration", "متجاورة فقط، بلا نص", "أقل من 3:1"],
  ];
  const VISION = { protan: "عمى الأحمر", deutan: "عمى الأخضر", tritan: "عمى الأزرق" };
  /** Shades the engine made around the five: for links, and outlines where a fill would fade. */
  const derived_ = $derived.by(() => {
    if (!scheme) return [];
    const out: { hex: string; text: string }[] = [];
    if (scheme.linkDerived) out.push({ hex: scheme.link, text: t("للروابط والنص الصغير باللون الرئيسي") });
    scheme.fills.forEach((f, i) => f.border && out.push({ hex: f.border, text: t("إطار حول أزرار {0} لأن لونها قريب من الخلفية", t(PARTS[i + 2])) }));
    return out;
  });
</script>

<section class="studio" style:--g={tones[0]} style:--i={tones[1]} style:--l={tones[2]} style:--on={view?.on[2]} style:--quiet={scheme?.muted}>
  <div class="hero">
    {#key p.id}<div class="art" in:fade={{ duration: app.motion ? 260 : 0 }} aria-hidden="true"><svg viewBox="0 0 640 520" preserveAspectRatio="xMidYMid slice">{@html drawArt(p.art, tones, p.id, 640, 520)}</svg></div>{/key}
    <div class="words">
      <p class="meta">{when}{when && edition ? " · " : ""}{edition ? words(edition.name) : ""}</p>
      <h2>{title}</h2>
      {#if words(p.note)}<p class="note">{words(p.note)}</p>{/if}
      {#if added.length}<p class="note">{t("أضفنا: {0}. ليس في لوحتك لون يصلح لذلك.", added.join(app.language === "ar" ? "، " : ", "))}</p>{/if}
      <p class="moods">{#each p.moods as mood (mood)}<span>{t(MOOD_LABELS[mood])}</span>{/each}</p>
      {#if !app.compact}<div class="go">
        <button class="cta" onclick={save} disabled={busy}><Icon name={saved ? "check" : "bookmark"} size={17} />{t(saved ? "محفوظة: افتحها" : "حفظ اللوحة")}</button>
        <button onclick={theme}><Icon name="wand" size={17} />{t("إنشاء مظهر")}</button>
      </div>{/if}
    </div>
  </div>

  <div class="five">
    {#each studio.colors as hex, i (i)}
      <div class="bar" style:flex={SHARE[i]} style:background={hex} style:color={view?.on[i]}>
        <button class="copy" onclick={() => app.copy(hex)} title={t("نسخ {0}", hex)} aria-label={t("نسخ {0}", `${t(PARTS[i])} ${hex}`)}><span>{t(PARTS[i])}</span><b dir="ltr">{hex}</b></button>
        <div class="tools">
          <button onclick={() => act(() => studio.lock(i))} aria-pressed={studio.work.locked[i]} title={t(studio.work.locked[i] ? "فتح القفل" : "قفل اللون")} aria-label={t(studio.work.locked[i] ? "فتح القفل" : "قفل اللون") + ": " + t(PARTS[i])}><Icon name={studio.work.locked[i] ? "lock" : "lock-open"} size={16} /></button>
          <button onclick={(e) => { steps.close(); editing = { part: i, anchor: anchorOf(e) }; }} title={t("تغيير اللون")} aria-label={t("تغيير اللون") + ": " + t(PARTS[i])}><Icon name="pencil" size={16} /></button>
        </div>
      </div>
    {/each}
  </div>

  {#if !app.compact}<div class="actions">
    <button class="pill" onclick={gradient}>{t("إنشاء تدرج")}</button>
    <button class="pill" onclick={() => checkContrast(source)}><Icon name="contrast-2" size={16} />{t("فحص التباين")}</button>
    <button class="pill" onclick={share}><Icon name="download" size={16} />{t("تصدير")}</button>
    <button class="round" onclick={(e) => sendColors(source, anchorOf(e))} title={t("استخدام في…")} aria-label={t("استخدام في…")}><Icon name="send" size={17} /></button>
  </div>{/if}
</section>

<section class="glass card tune" aria-label={t("عدّلها كما تحب")}>
  <div class="mix">
    <button class="pill" class:pill-accent={!app.compact} onclick={() => act(() => studio.shuffle())}><Icon name="arrows-shuffle" size={17} />{t("اقتراح ألوان أخرى")}</button>
    {#if brand}<button class="pill" onclick={() => act(useBrand)}><i class="chip" style:background={brand}></i>{t("ابدأ من لون أختاره")}</button>{/if}
    <button class="pill" onclick={() => act(() => studio.reset())} disabled={!studio.changed && !studio.work.locked.some(Boolean)}><Icon name="restore" size={16} />{t("العودة إلى الأصل")}</button>
  </div>
  {#each SLIDERS as [key, label, less, more] (key)}
    <label class="slide"><b>{t(label)}</b><span>{t(less)}</span>
      <input type="range" min="-1" max="1" step="0.05" value={studio.work.tuning[key]} aria-label={t(label)} aria-valuetext={studio.work.tuning[key] === 0 ? t("كما هي") : `${t(studio.work.tuning[key] < 0 ? less : more)} ${Math.round(Math.abs(studio.work.tuning[key]) * 100)}%`}
        oninput={(e) => studio.tune({ [key]: Math.abs(+e.currentTarget.value) < 0.04 ? 0 : +e.currentTarget.value })} onpointerdown={() => steps.close()} ondblclick={() => studio.tune({ [key]: 0 })} />
      <span>{t(more)}</span></label>
  {/each}
</section>

<section class="work">
  <div class="bar-top">
    <h3>{t("كيف تبدو في التصميم")}</h3>
    <Choice options={SCENES.map((s) => SCENE_LABELS[s])} value={scene} onchange={(i) => (scene = i)} label={t("نوع التصميم")} />
    <div class="end">
      <Choice options={["فاتح", "داكن"]} value={dark ? 1 : 0} onchange={(i) => (dark = i === 1)} label={t("فاتح أو داكن")} />
      <Choice options={["ع", "EN"]} value={speech} raw onchange={(i) => (speech = i)} label={t("لغة المعاينة")} />
    </div>
  </div>
  {#if scheme}
    <div class="frame">
      <PaletteScene kind={SCENES[scene]} {scheme} colors={studio.colors} art={p.art} seed={p.id} name={speech ? p.name.en : p.name.ar} lang={speech ? "en" : "ar"} label={t("معاينة: {0}", t(SCENE_LABELS[SCENES[scene]]))} />
    </div>
  {/if}
</section>

{#if view}
  <section class="glass card facts">
    <h3>{t("أي لون يناسب أي خلفية")}</h3>
    <div class="groups">
      {#each GROUPS as [use, label, need] (use)}
        {@const list = view.facts.pairs.filter((x) => x.use === use)}
        <div>
          <p><b>{t(label)}</b> <span>{t(need)}</span></p>
          <ul>
            {#each list as pair (pair.a + "-" + pair.b)}
              <li><button onclick={() => checkContrast({ name: title, colors: [{ hex: studio.colors[pair.b] }, { hex: studio.colors[pair.a] }] })} title={t("فتح في فحص التباين")} aria-label={`${t(PARTS[pair.a])} + ${t(PARTS[pair.b])}: ${ratioText(pair.ratio)}`}><i style:background={studio.colors[pair.a]} style:color={studio.colors[pair.b]}>{app.language === "ar" ? "أب" : "Aa"}</i><i style:background={studio.colors[pair.b]} style:color={studio.colors[pair.a]}>{app.language === "ar" ? "أب" : "Aa"}</i><span dir="ltr">{ratioText(pair.ratio, 1)}</span></button></li>
            {:else}<li class="none">{t("لا شيء")}</li>{/each}
          </ul>
        </div>
      {/each}
    </div>
    <div class="care">
      <div>
        <p><b>{t("مع عمى الألوان")}</b></p>
        {#each view.facts.alike as x (x.vision + x.a + x.b)}
          <p class="row"><i style:background={studio.colors[x.a]}></i><i style:background={studio.colors[x.b]}></i>{t("يصعب التمييز بين {0} و{1} مع {2}. اكتب اسم كل لون أو اترك فراغاً بينهما.", t(PARTS[x.a]), t(PARTS[x.b]), t(VISION[x.vision]))}</p>
        {:else}<p class="row"><Icon name="circle-check" size={17} />{t("يسهل التمييز بين الألوان الخمسة مع كل الأنواع.")}</p>{/each}
      </div>
      <div>
        <p><b>{t("درجات إضافية")}</b> <span>{t(dark ? "في الداكن" : "في الفاتح")}</span></p>
        {#each derived_ as d (d.hex + d.text)}
          <button class="row" onclick={() => app.copy(d.hex)} title={t("نسخ {0}", d.hex)}><i style:background={d.hex}></i><code dir="ltr">{d.hex}</code><span>{d.text}</span></button>
        {:else}<p class="row"><Icon name="circle-check" size={17} />{t("لا حاجة إلى شيء: كل لون واضح كما هو.")}</p>{/each}
      </div>
    </div>
  </section>
{/if}

{@render children?.()}

{#if app.compact}
  <Dock
    before={{ icon: "send", label: t("استخدام في…"), run: (e) => sendColors(source, anchorOf(e)), menu: true }}
    main={{ icon: saved ? "check" : "bookmark", label: t(saved ? "محفوظة: افتحها" : "حفظ اللوحة"), run: save, disabled: busy }}
    after={{ icon: "download", label: t("تصدير"), run: share, menu: true }}
  />
{/if}

{#if editing}
  <ColorPopover hex={studio.colors[editing.part]} label={t(PARTS[editing.part])} anchor={editing.anchor} oninput={(hex) => studio.recolor(editing!.part, hex)} onchange={(hex) => studio.recolor(editing!.part, hex)} onclose={() => (editing = null)} />
{/if}

<style>
  .studio {
    border-radius: 28px;
    overflow: hidden;
    background: var(--g);
    color: var(--i);
    box-shadow: 0 0 0 1px var(--line), var(--glass-shadow-small);
  }
  .hero {
    display: grid;
    grid-template-columns: minmax(0, 1.22fr) minmax(0, 1fr);
    min-height: 380px;
  }
  .art {
    grid-area: 1 / 1;
    min-height: 0;
    position: relative;
  }
  .art svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .words {
    grid-area: 1 / 2;
    padding: 34px 34px 30px;
    display: flex;
    flex-direction: column;
  }
  .meta,
  .note {
    color: var(--quiet);
  }
  .meta {
    font-size: var(--text-label);
    font-weight: 600;
  }
  h2 {
    margin: auto 0 12px;
    padding-top: 22px;
    font-size: clamp(32px, 4.3vw, 56px);
    font-weight: 700;
    line-height: 1.04;
    letter-spacing: -0.035em;
    text-wrap: balance;
  }
  :global(:lang(ar)) h2 {
    letter-spacing: 0;
    line-height: 1.28;
    font-size: clamp(29px, 3.8vw, 48px);
  }
  .note {
    font-size: var(--text-title);
    line-height: 1.5;
    max-width: 30em;
    text-wrap: pretty;
  }
  .moods {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 14px;
    font-size: var(--text-caption);
    font-weight: 600;
  }
  .moods span {
    padding: 3px 11px;
    border-radius: 99px;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--i) 40%, transparent);
  }
  .go {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 24px;
  }
  .go button {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    min-height: 46px;
    padding: 0 20px;
    border-radius: 99px;
    font-size: var(--text-body);
    font-weight: 700;
    color: var(--i);
    box-shadow: inset 0 0 0 1.5px var(--i);
    transition: transform var(--dur-press) var(--ease-out);
  }
  .go .cta {
    background: var(--i);
    color: var(--g);
  }
  .go button:active {
    transform: scale(0.97);
  }
  .go button:focus-visible,
  .bar button:focus-visible {
    outline: 3px solid currentColor;
    outline-offset: 2px;
  }
  .go .cta:focus-visible {
    outline-color: var(--i);
  }
  .five {
    display: flex;
  }
  .bar {
    min-width: 116px;
    height: 118px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 6px;
    transition: background-color 180ms var(--ease-out);
  }
  .bar:first-child {
    border-top: 1px solid color-mix(in srgb, currentColor 14%, transparent);
  }
  .copy {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: start;
    padding: 9px 12px 0;
    border-radius: 14px;
    text-align: start;
    font-size: var(--text-caption);
    font-weight: 600;
  }
  .copy b {
    font-family: var(--font-mono);
    font-size: 15px;
    font-weight: 700;
  }
  .copy:hover b {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .tools {
    display: flex;
    gap: 2px;
    padding: 0 4px 2px;
  }
  .tools button {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
  }
  .tools button:hover {
    background: color-mix(in srgb, currentColor 14%, transparent);
  }
  .tools [aria-pressed="true"] {
    background: color-mix(in srgb, currentColor 20%, transparent);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    padding: 14px 16px;
    background: var(--canvas);
    color: var(--ink);
  }
  .card {
    margin-top: 18px;
    padding: 20px 22px;
  }
  .tune {
    display: grid;
    grid-template-columns: auto repeat(3, minmax(0, 1fr));
    gap: 14px 26px;
    align-items: center;
  }
  .mix {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .chip {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    box-shadow: 0 0 0 1px var(--line);
  }
  .slide {
    grid-column: span 1;
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 2px 10px;
    align-items: center;
    font-size: var(--text-caption);
    color: var(--muted);
  }
  .tune {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .slide b {
    grid-column: 1 / -1;
    font-size: var(--text-label);
    font-weight: 600;
    color: var(--ink);
  }
  .slide input {
    width: 100%;
    min-width: 0;
  }
  .work {
    margin-top: 28px;
  }
  .bar-top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 18px;
    margin-bottom: 14px;
  }
  .end {
    margin-inline-start: auto;
    display: flex;
    gap: 10px;
  }
  h3 {
    font-size: var(--text-heading);
    font-weight: 600;
  }
  .frame {
    border-radius: 26px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .facts {
    margin-top: 26px;
  }
  .groups {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 20px;
    margin-top: 14px;
  }
  .groups p,
  .care p {
    font-size: var(--text-label);
    color: var(--muted);
  }
  .groups p b,
  .care p b {
    color: var(--ink);
    font-weight: 600;
  }
  .groups ul {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 10px;
  }
  .groups button {
    display: grid;
    grid-template-columns: 38px 38px;
    border-radius: 13px;
    font-size: var(--text-caption);
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .groups i {
    display: grid;
    place-items: center;
    height: 38px;
    font-style: normal;
    font-weight: 700;
    font-size: 15px;
  }
  .groups button span {
    grid-column: 1 / -1;
    padding: 3px 0 4px;
    text-align: center;
    font-family: var(--font-mono);
    background: var(--tint);
  }
  .none {
    font-size: var(--text-label);
    color: var(--muted);
  }
  .care {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 20px;
    margin-top: 20px;
    padding-top: 18px;
    border-top: 1px solid var(--line);
  }
  .care .row {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-top: 9px;
    font-size: var(--text-label);
    color: var(--ink);
    text-align: start;
  }
  .care i {
    width: 24px;
    height: 24px;
    flex: none;
    border-radius: 8px;
    box-shadow: 0 0 0 1px var(--line);
  }
  .care p.row i + i {
    margin-inline-start: -14px;
  }
  @media (max-width: 1020px) {
    .hero {
      min-height: 340px;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    }
    .words {
      padding: 26px 26px 24px;
    }
  }
  /* One column: a lower poster, and what to do with the palette in the dock. */
  :global(:root.compact) .card {
    margin-top: 0;
    padding: 18px;
  }
  :global(:root.compact) .work {
    margin-top: 10px;
  }
  @media (max-width: 760px) {
    .hero {
      grid-template-columns: 1fr;
      min-height: 0;
    }
    .art {
      height: 208px;
    }
    .words {
      padding: 18px 20px 20px;
    }
    h2 {
      margin: 2px 0 8px;
      padding-top: 0;
    }
    .words {
      grid-area: 2 / 1;
    }
    .five {
      flex-direction: column;
    }
    .bar {
      flex: none !important;
      height: 74px;
      flex-direction: row;
      align-items: center;
    }
    .tune,
    .groups,
    .care {
      grid-template-columns: 1fr;
    }
    .end {
      margin: 0;
    }
  }
</style>
