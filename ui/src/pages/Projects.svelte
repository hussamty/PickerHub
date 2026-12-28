<script lang="ts">
  // Projects: everything one piece of work needs, together. The list shows each by its own poster; inside one,
  // each thing opens where it is worked on, and the whole goes out as one file.
  import { app, type MenuItem } from "../lib/app.svelte";
  import { anchorOf } from "../lib/actions";
  import { artUrl } from "../lib/art";
  import type { Board } from "../lib/boards";
  import { boards } from "../lib/boards.svelte";
  import { openGradient, openRoles } from "../lib/actions";
  import { forge } from "../lib/forge.svelte";
  import { fold } from "../lib/gallery";
  import { gradientCss } from "../lib/gradient";
  import { t } from "../lib/i18n";
  import { KINDS, KIND_LABELS, fontsIn, lead, type Kind, type Project } from "../lib/projects";
  import { projects } from "../lib/projects.svelte";
  import { pageLevel } from "../lib/page-level.svelte";
  import { BOARD_PAGE, FORGE_PAGE } from "../lib/tools";
  import type { ThemeDocument } from "../lib/types";
  import Dock from "../components/Dock.svelte";
  import Icon from "../components/Icon.svelte";
  import ProjectAdd from "../components/ProjectAdd.svelte";
  import ThemeCard from "../components/ThemeCard.svelte";

  let query = $state("");
  let adding = $state<Kind | null>(null);
  const p = $derived(projects.current);
  const inside = $derived(p ? KINDS.reduce((n, k) => n + has(p, k), 0) : 0);
  /** In a narrow window things leave a project in a step of its own, from its menu: a cross on every card is too easily
   *  touched. A mouse finds each card's own by pointing at it. */
  let removing = $state(false);
  const stay = () => (removing = false);
  const leave = () => {
    stay();
    projects.open = "";
  };
  $effect(() => { if (!inside) stay(); });
  pageLevel(() => (p ? { title: p.name, back: removing ? stay : leave } : null));
  const shown = $derived(projects.list.filter((x) => fold(x.name).includes(fold(query.trim()))));
  const has = (x: Project, kind: Kind) => ({ palette: x.palettes, theme: x.themes, gradient: x.gradients, board: x.boards })[kind].length;
  /** How much of each kind, in words; the cards show the same with icons. */
  const counts = (x: Project) => KINDS.filter((k) => has(x, k)).map((k) => `${t(KIND_LABELS[k])}: ${has(x, k)}`).join(" · ");
  const missing = $derived(p ? KINDS.filter((k) => !has(p, k)) : []);
  const fonts = $derived(p ? fontsIn(p) : []);
  /** Each kind's icon, and what a project without one is offered. */
  const ABOUT: Record<Kind, [icon: string, add: string, why: string]> = {
    palette: ["palette", "أضف لوحة ألوان", "الألوان التي يقوم عليها العمل"],
    theme: ["wand", "أضف مظهراً", "ألوان الواجهة الفاتحة والداكنة، بعد فحص وضوحها"],
    gradient: ["color-swatch", "أضف تدرجاً", "الخلفيات والأغلفة"],
    board: ["layout-board", "أضف لوحة إلهام", "الصور والأفكار التي بدأ منها"],
  };

  /** The palette whose roles a theme holds: the two go in and out of a project together. */
  const owner = (d: ThemeDocument) => app.ws!.palettes.find((x) => x.theme === d.id);
  function openTheme(d: ThemeDocument, panel = 0) {
    const palette = owner(d);
    if (palette && !panel) return openRoles(palette);
    forge.open(d.id, d.source.natural);
    forge.panel = panel;
    app.page = FORGE_PAGE;
  }
  function openBoard(b: Board) {
    boards.id = b.id;
    app.page = BOARD_PAGE;
  }
  /** Up to four things that say what a moodboard is about: its pictures, then its colors. */
  const glimpse = (b: Board) => [...b.items.filter((i) => i.picture), ...b.items.filter((i) => i.colors?.length)].slice(0, 4);
  async function more(e: MouseEvent) {
    const now = p!;
    const list: [MenuItem, () => unknown][] = [["إعادة التسمية", () => projects.rename(now)]];
    if (app.compact && inside) list.push(["إزالة عناصر من المشروع", () => (removing = true)]);
    list.push(["حذف المشروع وإبقاء محتواه", () => projects.remove(now, false)], [{ label: "حذف المشروع ومحتواه", danger: true }, () => projects.remove(now, true)]);
    const i = await app.choose(now.name, list.map(([row]) => row), anchorOf(e));
    if (i != null) list[i][1]();
  }
</script>

{#snippet amounts(x: Project)}<span class="sr-only">{counts(x)}</span>{#each KINDS.filter((k) => has(x, k)) as kind (kind)}<span aria-hidden="true" title={t(KIND_LABELS[kind])}><Icon name={ABOUT[kind][0]} size={15} />{has(x, kind)}</span>{/each}{/snippet}
{#snippet out(kind: Kind, id: string, name: string)}
  <button class="out over" onclick={() => projects.put([{ kind, id }], "", name)} title={t("إزالة من المشروع")} aria-label={t("إزالة من المشروع") + ": " + name}><Icon name="x" size={15} /></button>
{/snippet}

{#if p}
  {@const cover = projects.cover(p)}
  {#if !app.compact}<div class="bar">
    <button class="round" onclick={leave} title={t("كل المشاريع")} aria-label={t("كل المشاريع")}><Icon name="chevron-left" class="flip-rtl" /></button>
    <button class="pill" onclick={() => (adding = missing[0] ?? "palette")}><Icon name="plus" size={16} />{t("إضافة")}</button>
    <button class="pill pill-accent" onclick={() => projects.export(p)}><Icon name="download" size={16} />{t("تصدير المشروع")}</button>
    <button class="round end" onclick={more} aria-haspopup="menu" title={t("خيارات المشروع")} aria-label={t("خيارات المشروع")}><Icon name="dots" size={17} /></button>
  </div>{/if}
  <section class="hero" style:background={cover?.five[0]} style:color={cover?.five[1]} aria-label={p.name}>
    <div class="words">
      {#if !app.compact}<h2 dir="auto">{p.name}</h2>{/if}
      <p class:kinds={app.compact}>{#if app.compact && counts(p)}{@render amounts(p)}{:else}{counts(p) || t("المشروع فارغ")}{/if}</p>
    </div>
    {#if cover}<img src={artUrl(cover.art, cover.five, p.name, 720, 300)} alt="" />{/if}
  </section>

  <ul class="cards" class:removing aria-label={t("محتوى المشروع")}>
    {#each p.palettes as x (x.id)}
      <li>
        <button class="thing glass" onclick={() => { app.paletteId = x.id; app.page = 1; }}>
          <span class="colors" aria-hidden="true">{#each x.colors.slice(0, 8) as c (c.id)}<i style:background={c.hex}></i>{/each}</span>
          <span class="about"><strong dir="auto">{x.name}</strong><span class="muted">{t("لوحة ألوان")} · {t("الألوان: {0}", x.colors.length)}</span></span>
        </button>
        {@render out("palette", x.id, x.name)}
      </li>
    {/each}
    {#each p.themes as d (d.id)}<li><ThemeCard theme={d} onclick={() => openTheme(d)} />{#if !owner(d)}{@render out("theme", d.id, d.name)}{/if}</li>{/each}
    {#each p.gradients as g (g.id)}
      <li>
        <button class="thing glass" onclick={() => openGradient($state.snapshot(g))}>
          <span class="colors" aria-hidden="true" style:background={gradientCss(g)}></span>
          <span class="about"><strong dir="auto">{g.name}</strong><span class="muted">{t("تدرج")}</span></span>
        </button>
        {@render out("gradient", g.id, g.name)}
      </li>
    {/each}
    {#each p.boards as b (b.id)}
      {@const parts = glimpse(b)}
      <li>
        <button class="thing glass" onclick={() => openBoard(b)}>
          <span class="glimpse n{parts.length}" aria-hidden="true">
            {#each parts as item (item.id)}
              {#if item.picture}{@const url = boards.url(item.picture.file)}{#if url && url !== "missing"}<img src={url} alt="" />{:else}<i></i>{/if}
              {:else}<i style:background={item.colors![0]}></i>{/if}
            {:else}<Icon name="layout-board" size={30} />{/each}
          </span>
          <span class="about"><strong dir="auto">{b.name}</strong><span class="muted">{t("لوحة إلهام")} · {t("العناصر: {0}", b.items.length)}</span></span>
        </button>
        {@render out("board", b.id, b.name)}
      </li>
    {/each}
    {#each missing as kind (kind)}
      <li><button class="blank" onclick={() => (adding = kind)}><Icon name={ABOUT[kind][0]} size={24} /><strong>{t(ABOUT[kind][1])}</strong><span class="muted">{t(ABOUT[kind][2])}</span></button></li>
    {/each}
  </ul>
  {#if fonts.length}
    <section aria-labelledby="project-fonts">
      <h3 id="project-fonts">{t("الخطوط")}</h3>
      <ul class="fonts glass">
        {#each fonts as f (f.family)}
          {@const from = p.themes.find((d) => d.name === f.uses[0].theme)}
          <li><button onclick={() => from && openTheme(from, 3)}><strong dir="auto">{f.family}</strong><span class="muted" dir="auto">{f.styles.join(t("، "))}</span><span class="muted">{t("في المظهر {0}", f.uses[0].theme)}</span></button></li>
        {/each}
      </ul>
    </section>
  {/if}
  {#if adding}<ProjectAdd project={p} kind={adding} onclose={() => (adding = null)} />{/if}
  {#if app.compact && removing}
    <Dock main={{ icon: "check", label: t("تم"), run: stay }}>
      {#snippet lead()}<p class="ask">{t("اضغط × على ما تريد إزالته. يبقى محفوظاً في مكتبتك.")}</p>{/snippet}
    </Dock>
  {:else if app.compact}
    <Dock
      before={{ icon: "download", label: t("تصدير"), run: () => projects.export(p), disabled: !inside }}
      main={{ icon: "plus", label: t("إضافة"), run: () => (adding = missing[0] ?? "palette"), menu: true }}
      after={{ icon: "dots", label: t("خيارات"), run: more, menu: true }}
    />
  {/if}
{:else}
  <div class="bar">
    {#if !app.compact}
      <button class="pill pill-accent" onclick={() => projects.make()}><Icon name="plus" size={16} />{t("مشروع جديد")}</button>
      <button class="pill" onclick={() => projects.import()}><Icon name="upload" size={16} />{t("فتح مشروع…")}</button>
    {/if}
    {#if projects.list.length > 6}<input class="field search" type="search" bind:value={query} placeholder={t("بحث بالاسم")} aria-label={t("بحث بالاسم")} maxlength="80" />{/if}
  </div>
  {#if projects.list.length}
    <ul class="wall">
      {#each shown as x (x.name)}
        {@const cover = projects.cover(x)}
        <li>
          <button class="project" onclick={() => (projects.open = x.name)}>
            <span class="art">{#if cover}<img src={artUrl(cover.art, cover.five, x.name, 640, 400)} alt="" />{:else}<Icon name="folder" size={34} />{/if}</span>
            <span class="strip" aria-hidden="true">{#each lead(x) as hex, i (i)}<i style:background={hex}></i>{/each}</span>
            <strong dir="auto">{x.name}</strong>
            <span class="muted kinds">{@render amounts(x)}</span>
          </button>
        </li>
      {/each}
    </ul>
    {#if !shown.length}<p class="muted">{t("لا شيء بهذا الاسم.")}</p>{/if}
  {:else}
    <section class="glass empty">
      <Icon name="folder" size={36} />
      <h2>{t("اجمع كل ما يخص العمل في مكان واحد")}</h2>
      <p class="muted">{t("لوحات ألوانه ومظاهره وتدرجاته وخطوطه ولوحات إلهامه. وعند الانتهاء، صدّره كله في ملف واحد.")}</p>
      {#if !app.compact}<button class="pill pill-accent" onclick={() => projects.make()}><Icon name="plus" size={16} />{t("مشروع جديد")}</button>{/if}
    </section>
  {/if}
  {#if app.compact}
    <Dock
      before={{ icon: "upload", label: t("فتح ملف"), run: () => projects.import() }}
      main={{ icon: "plus", label: t("مشروع جديد"), run: () => projects.make() }}
    />
  {/if}
{/if}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .end {
    margin-inline-start: auto;
  }
  .search {
    flex: 0 1 260px;
  }
  /* A bar with nothing in it takes no room. */
  .bar:not(:has(> *)) {
    display: none;
  }
  :global(:root.compact) .search {
    flex: 1;
  }
  :global(:root.compact) .wall,
  :global(:root.compact) .cards {
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 20px 12px;
  }
  :global(:root.compact) .cards {
    gap: 12px;
  }
  :global(:root.compact) .hero {
    grid-template-columns: 1fr;
    min-height: 0;
    border-radius: 20px;
  }
  :global(:root.compact) .words {
    padding: 10px 16px;
  }
  :global(:root.compact) .hero p {
    margin: 0;
  }
  :global(:root.compact) .empty {
    padding: 44px 20px;
  }
  :global(:root.compact) .blank {
    min-height: 128px;
    padding: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    position: relative;
    min-width: 0;
  }
  button {
    text-align: start;
  }
  h3 {
    margin: 6px 0 12px;
    font-size: var(--text-title);
    font-weight: 600;
  }
  strong {
    font-weight: 600;
  }
  strong,
  .about .muted,
  .project .muted {
    display: block;
    line-height: 1.66;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .muted {
    font-size: var(--text-label);
  }
  /* All projects: each by its poster, as in the palette gallery. */
  .wall {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 250px), 1fr));
    gap: 26px 20px;
  }
  .project {
    display: block;
    width: 100%;
    cursor: pointer;
    border-radius: 20px;
  }
  .art {
    display: grid;
    place-items: center;
    aspect-ratio: 8 / 5;
    border-radius: 20px;
    overflow: hidden;
    background: var(--tint);
    box-shadow: 0 0 0 1px var(--line);
    transition: transform var(--dur-hover) var(--ease-out), box-shadow var(--dur-hover) var(--ease-out);
  }
  .project:hover .art {
    transform: translateY(-3px);
    box-shadow: 0 0 0 1px var(--line), var(--glass-shadow);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .strip {
    display: flex;
    height: 9px;
    margin: 10px 1px 8px;
    border-radius: 5px;
    overflow: hidden;
  }
  .strip i {
    flex: 1;
  }
  .project strong {
    font-size: var(--text-title);
  }
  .kinds,
  .kinds > span {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .hero .kinds {
    gap: 16px;
  }
  .project .kinds {
    display: flex;
    gap: 14px;
    margin-top: 2px;
  }
  /* One project, in its own colors. */
  .hero {
    display: grid;
    grid-template-columns: 1fr minmax(0, 46%);
    min-height: 190px;
    border-radius: 24px;
    overflow: hidden;
    background: var(--tint);
    box-shadow: 0 0 0 1px var(--line);
  }
  .words {
    align-self: end;
    padding: 26px 30px;
    min-width: 0;
  }
  .hero h2 {
    margin: 0;
    font-size: clamp(26px, 4vw, 42px);
    font-weight: 700;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  .hero p {
    margin: 6px 0 0;
    font-size: var(--text-label);
  }
  .hero img {
    width: 100%;
    height: 100%;
    max-height: 300px;
    object-fit: cover;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 230px), 1fr));
    gap: 16px;
  }
  .cards > li {
    display: grid;
  }
  .thing {
    display: flex;
    flex-direction: column;
    width: 100%;
    overflow: hidden;
    cursor: pointer;
    border-radius: 18px;
    transition: border-color var(--dur-hover);
  }
  .thing:hover {
    border-color: var(--ink);
  }
  .colors,
  .glimpse {
    display: flex;
    flex: 1 1 116px;
    background: var(--tint);
  }
  .colors i {
    flex: 1;
  }
  .glimpse {
    display: grid;
    height: 116px;
    place-items: center;
    gap: 2px;
    overflow: hidden;
    color: var(--muted);
  }
  .n2,
  .n3,
  .n4 {
    grid-template-columns: 1fr 1fr;
  }
  .n3,
  .n4 {
    grid-template-rows: 1fr 1fr;
  }
  .n3 > :first-child {
    grid-row: span 2;
  }
  .glimpse > :is(img, i) {
    width: 100%;
    height: 100%;
    min-height: 0;
    object-fit: cover;
    background: var(--tint-strong);
  }
  .about {
    display: block;
    padding: 12px 16px 14px;
  }
  .out {
    position: absolute;
    top: 8px;
    inset-inline-end: 8px;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: #111;
    color: #fff;
    cursor: pointer;
    /* Out of sight it takes no press either: a laptop's touch screen would find it there. */
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--dur-hover) var(--ease-out);
  }
  .out:focus-visible,
  .removing .out {
    opacity: 1;
    pointer-events: auto;
  }
  @media (hover: hover) {
    li:hover > .out {
      opacity: 1;
      pointer-events: auto;
    }
  }
  /* Nothing to point with: a narrow page has its step for this, a wide one room for the crosses. */
  @media (hover: none) {
    .out {
      opacity: 1;
      pointer-events: auto;
    }
    :global(:root.compact) .cards:not(.removing) .out {
      display: none;
    }
  }
  .ask {
    margin: 0;
    font-size: var(--text-label);
    text-align: center;
  }
  .fonts button {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
    width: 100%;
    min-height: 50px;
    padding: 12px 18px;
    cursor: pointer;
  }
  .fonts li + li {
    border-top: 1px solid var(--line);
  }
  .fonts strong {
    font-size: var(--text-title);
  }
  .fonts .muted:last-child {
    margin-inline-start: auto;
  }
  .blank {
    display: grid;
    justify-items: start;
    gap: 4px;
    align-content: center;
    width: 100%;
    min-height: 150px;
    padding: 16px 18px;
    border-radius: 18px;
    border: 1.5px dashed var(--glass-control-line);
    cursor: pointer;
    transition: border-color var(--dur-hover), background-color var(--dur-hover);
  }
  .blank:hover {
    border-color: var(--ink);
    background: var(--tint);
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
    margin: 0 0 8px;
    max-width: 56ch;
    line-height: 1.7;
  }
  @media (max-width: 700px) {
    .hero {
      grid-template-columns: 1fr;
    }
    .hero img {
      height: 130px;
      order: -1;
    }
  }
</style>
