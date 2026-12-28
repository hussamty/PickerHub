<script lang="ts" module>
  export const SCENES = ["web", "app", "poster", "chart", "brand"] as const;
  export type SceneKind = (typeof SCENES)[number];
  export const SCENE_LABELS: Record<SceneKind, string> = { web: "موقع", app: "تطبيق هاتف", poster: "ملصقات", chart: "رسوم بيانية", brand: "هوية بصرية" };

  // What the scenes say, in each language. They are pictures of designs, so this isn't interface text.
  const COPY = {
    en: {
      brand: "Sahel", nav: ["Cities", "People", "Journal"], subscribe: "Subscribe", issue: "Issue 12", title: "Small cities, loud colors", lead: "Twelve places where people still paint their own doors.", read: "Read the issue", all: "All stories", listen: "Listen instead",
      cards: [["The door painters", "Photo essay, 9 min"], ["Weekend map", "Free download"], ["12", "cities, one coast"]],
      hello: "Good morning", week: "This week", km: "18.4", unit: "km", walks: [["Harbour loop", "6.2"], ["Old market", "3.8"], ["Night walk", "2.5"]], days: ["M", "T", "W", "T", "F", "S", "S"], slower: "Take the slower way home", start: "Start walking", goal: "of your goal", keep: "Two short walks to go",
      night: "Night market", when: "Friday 12 March", from: "from 6 pm", place: "Harbour square", free: "Free entry", days2: "3 days", music: "Music, food and print",
      visits: "Visits by month", thousands: "in thousands", months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun"], series: ["Site", "App"], sources: "Where they come from", parts: ["Search", "Friends", "Posts"], total: "Total visits", up: "12% more than spring", hours: "Busiest hours",
      studio: "Travel and design studio", person: "Noor Haddad", role: "Art direction", open: "Handle with color", season: "Spring", mail: "hello@sahel.example",
    },
    ar: {
      brand: "ساحل", nav: ["مدن", "ناس", "المجلة"], subscribe: "اشترك", issue: "العدد 12", title: "مدن صغيرة بألوان عالية", lead: "اثنا عشر مكاناً ما زال أهلها يدهنون أبوابهم بأيديهم.", read: "اقرأ العدد", all: "كل القصص", listen: "أو استمع إليه",
      cards: [["دهّانو الأبواب", "قصة مصورة، 9 دقائق"], ["خريطة نهاية الأسبوع", "تنزيل مجاني"], ["12", "مدينة وساحل واحد"]],
      hello: "صباح الخير", week: "هذا الأسبوع", km: "18.4", unit: "كم", walks: [["جولة المرفأ", "6.2"], ["السوق القديم", "3.8"], ["مشية ليلية", "2.5"]], days: ["ن", "ث", "ر", "خ", "ج", "س", "ح"], slower: "عد إلى البيت من الطريق الأطول", start: "ابدأ المشي", goal: "من هدفك", keep: "بقيت مشيتان قصيرتان",
      night: "سوق الليل", when: "الجمعة 12 مارس", from: "من السادسة مساءً", place: "ساحة المرفأ", free: "الدخول مجاني", days2: "3 أيام", music: "موسيقى وطعام وطباعة",
      visits: "الزيارات شهرياً", thousands: "بالآلاف", months: ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو"], series: ["الموقع", "التطبيق"], sources: "من أين يأتون", parts: ["البحث", "الأصدقاء", "المنشورات"], total: "كل الزيارات", up: "أكثر من الربيع بنسبة 12%", hours: "أكثر الساعات ازدحاماً",
      studio: "استوديو سفر وتصميم", person: "نور حداد", role: "إخراج فني", open: "يُفتح بلطف", season: "ربيع", mail: "hello@sahel.example",
    },
  };
  const WEEK = [0.42, 0.7, 0.3, 0.86, 0.58, 1, 0.24];
  const MONTHS: [number, number][] = [[34, 18], [41, 26], [38, 31], [52, 38], [61, 47], [68, 59]];
  const SHARE = [48, 31, 21];
  const HOURS = [12, 18, 15, 26, 34, 30, 46, 58, 49, 62, 55, 38];
</script>

<script lang="ts">
  // Five colors on real work: a website, a mobile app, posters, charts and a brand, in light or dark and in
  // either language. Each is one picture to a screen reader. Everything is sized in thousandths of the
  // scene's width, so it looks the same in a small preview and across the page.
  import { drawArt } from "../lib/art";
  import type { Five, PaletteScheme } from "../lib/types";
  let { kind, scheme, colors, art, seed, name, lang, label }: { kind: SceneKind; scheme: PaletteScheme; colors: Five; art: string; seed: string; /** The palette's name in `lang`. */ name: string; lang: "ar" | "en"; label: string } = $props();
  const c = $derived(COPY[lang]);
  /** The picture follows the mode: ground and ink change places with it. */
  const tones = $derived<Five>(scheme.dark ? [colors[1], colors[0], colors[2], colors[3], colors[4]] : colors);
  const vars = $derived(
    [
      `--bg:${scheme.background};--surface:${scheme.surface};--text:${scheme.text};--quiet:${scheme.muted};--rule:${scheme.line};--link:${scheme.link}`,
      ...scheme.fills.map((f) => `--${f.part}:${f.hex};--on-${f.part}:${f.on};--edge-${f.part}:${f.border ?? "transparent"}`),
    ].join(";"),
  );
  const picture = (w: number, h: number, which = art, id = seed) => `<svg viewBox="0 0 ${w} ${h}" preserveAspectRatio="xMidYMid slice">${drawArt(which, tones, id, w, h)}</svg>`;
  /** A slice of a ring, drawn as a stroke, with a gap of the ground between slices. */
  const ring = $derived.by(() => {
    let at = 0;
    return SHARE.map((v, k) => {
      const from = at;
      at += v;
      return { part: scheme.fills[k], dash: `${v - 1.2} ${100 - v + 1.2}`, offset: 25 - from };
    });
  });
  const most = Math.max(...MONTHS.flat());
  const hours = $derived(HOURS.map((v, k) => `${(k / (HOURS.length - 1)) * 100} ${100 - (v / 70) * 100}`));
</script>

<div class="scene {kind}" role="img" aria-label={label} style={vars} dir={lang === "ar" ? "rtl" : "ltr"} {lang}>
  <div class="stage" aria-hidden="true">
    {#if kind === "web"}
      <header><b class="mark"><i></i>{c.brand}</b>{#each c.nav as n (n)}<span>{n}</span>{/each}<em>{c.subscribe}</em></header>
      <div class="hero">
        <div class="words">
          <span class="chip">{c.issue}</span>
          <h3>{c.title}</h3>
          <p>{c.lead}</p>
          <div class="row"><span class="btn go">{c.read}</span><span class="btn">{c.all}</span><span class="link">{c.listen}</span></div>
        </div>
        <div class="art">{@html picture(460, 380)}</div>
      </div>
      <div class="three">
        <div class="card a"><b>{c.cards[0][0]}</b><span>{c.cards[0][1]}</span></div>
        <div class="card b"><b>{c.cards[1][0]}</b><span>{c.cards[1][1]}</span></div>
        <div class="card d"><b class="big">{c.cards[2][0]}</b><span>{c.cards[2][1]}</span></div>
      </div>
    {:else if kind === "app"}
      <div class="phone">
        <div class="top"><b>{c.hello}</b><i class="face"></i></div>
        <div class="total"><span>{c.week}</span><strong>{c.km} <small>{c.unit}</small></strong>
          <div class="bars">{#each WEEK as v, k (k)}<i class:top-day={v === 1} style:height="{v * 100}%"></i>{/each}</div>
          <div class="days">{#each c.days as d, k (k)}<span>{d}</span>{/each}</div>
        </div>
        {#each c.walks as [title, km], k (title)}<div class="line"><i class="tile {['second', 'pop', 'lead'][k]}"></i><b>{title}</b><span>{km} {c.unit}</span></div>{/each}
        <div class="tabs"><i class="on"></i><i></i><i></i><i></i></div>
      </div>
      <div class="phone full">
        <div class="art">{@html picture(260, 270)}</div>
        <h4>{c.slower}</h4>
        <span class="btn">{c.start}</span>
      </div>
      <div class="phone">
        <div class="top"><b>{c.week}</b><i class="face alt"></i></div>
        <div class="dial"><svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="40" /><circle class="done" cx="50" cy="50" r="40" pathLength="100" stroke-dasharray="72 28" /></svg><div><strong>72%</strong><span>{c.goal}</span></div></div>
        <p>{c.keep}</p>
        <div class="two"><div class="mini s"><b>6.2</b><span>{c.unit}</span></div><div class="mini p"><b>3.8</b><span>{c.unit}</span></div></div>
        <span class="btn go">{c.start}</span>
      </div>
    {:else if kind === "poster"}
      <div class="sheet one"><div class="art">{@html picture(300, 330)}</div><h4>{name}</h4><p><span>{c.when}</span><span>{c.place}</span></p></div>
      <div class="sheet two"><span>{c.when}</span><h3>{c.night}</h3><i></i><p><b>{c.music}</b><span>{c.place}{lang === "ar" ? "، " : ", "}{c.from}</span></p></div>
      <div class="sheet three"><strong>12</strong><div class="strip">{@html picture(300, 130, "tiles", seed + "b")}</div><p><b>{c.days2}</b><span>{c.free}</span></p></div>
    {:else if kind === "chart"}
      <div class="pane wide">
        <div class="head"><b>{c.visits}</b><span>{c.thousands}</span><div class="keys">{#each c.series as s, k (s)}<span><i class={k ? "second" : "lead"}></i>{s}</span>{/each}</div></div>
        <div class="columns">
          {#each MONTHS as [a, b], k (k)}
            <div class="month"><div class="pair"><i class="lead" style:height="{(a / most) * 100}%">{#if k === MONTHS.length - 1}<span>{a}</span>{/if}</i><i class="second" style:height="{(b / most) * 100}%">{#if k === MONTHS.length - 1}<span>{b}</span>{/if}</i></div><span>{c.months[k]}</span></div>
          {/each}
        </div>
      </div>
      <div class="pane kpi"><span>{c.total}</span><strong>294</strong><em>{c.up}</em></div>
      <div class="pane share"><b>{c.sources}</b>
        <div class="donut"><svg viewBox="0 0 42 42">{#each ring as r (r.part.part)}{#if r.part.border}<circle cx="21" cy="21" r="15.9155" stroke={r.part.border} stroke-width="8" stroke-dasharray={r.dash} stroke-dashoffset={r.offset} />{/if}<circle cx="21" cy="21" r="15.9155" stroke={r.part.hex} stroke-width="7.2" stroke-dasharray={r.dash} stroke-dashoffset={r.offset} />{/each}</svg>
          <div>{#each c.parts as p, k (p)}<span><i class={scheme.fills[k].part}></i>{p}<b>{SHARE[k]}%</b></span>{/each}</div></div>
      </div>
      <div class="pane hours"><b>{c.hours}</b><svg viewBox="0 0 100 100" preserveAspectRatio="none"><path class="area" d="M0 100L{hours.join('L')}L100 100Z" /><path class="edge" d="M{hours.join('L')}" vector-effect="non-scaling-stroke" /></svg><div class="axis" dir="ltr"><span>8</span><span>12</span><span>16</span><span>20</span></div></div>
    {:else}
      <div class="paper letter"><b class="mark"><i></i>{c.brand}</b><u></u><u></u><u class="short"></u><span class="stamp"></span></div>
      <div class="paper card-back">{@html picture(420, 240)}</div>
      <div class="paper card-front"><b class="mark"><i></i>{c.brand}</b><div><strong>{c.person}</strong><span>{c.role}</span><span dir="ltr">{c.mail}</span></div></div>
      <div class="paper tag"><i class="hole"></i><h4>{c.season}</h4><div class="strip">{@html picture(150, 150, "fans", seed + "t")}</div><span>{c.open}</span></div>
      <div class="paper seal"><i></i><b>{c.brand}</b></div>
    {/if}
  </div>
</div>

<style>
  .scene {
    container-type: inline-size;
    width: 100%;
    aspect-ratio: 1000 / 620;
    border-radius: inherit;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
  }
  .stage {
    --u: calc(100cqw / 1000);
    position: relative;
    width: 100%;
    height: 100%;
    font-size: calc(var(--u) * 16);
    line-height: 1.35;
  }
  .stage :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
  }
  h3,
  h4,
  p {
    margin: 0;
  }
  b,
  strong,
  h3,
  h4 {
    font-weight: 700;
  }
  em,
  i,
  u {
    font-style: normal;
    text-decoration: none;
  }
  .mark {
    display: inline-flex;
    align-items: center;
    gap: calc(var(--u) * 9);
    font-size: calc(var(--u) * 22);
  }
  .mark i {
    width: calc(var(--u) * 24);
    height: calc(var(--u) * 24);
    border-radius: 50% 50% 50% 0;
    background: var(--lead);
    box-shadow: 0 0 0 calc(var(--u) * 1.5) var(--edge-lead);
  }
  .btn {
    display: inline-block;
    padding: calc(var(--u) * 11) calc(var(--u) * 22);
    border-radius: 99px;
    font-weight: 700;
    font-size: calc(var(--u) * 16);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--text);
  }
  .btn.go {
    background: var(--lead);
    color: var(--on-lead);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-lead);
  }
  .lead {
    background: var(--lead);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-lead);
  }
  .second {
    background: var(--second);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-second);
  }
  .pop {
    background: var(--pop);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-pop);
  }

  /* Website */
  .web .stage {
    padding: calc(var(--u) * 26) calc(var(--u) * 44) calc(var(--u) * 30);
    display: flex;
    flex-direction: column;
  }
  .web header {
    display: flex;
    align-items: center;
    gap: calc(var(--u) * 26);
    color: var(--quiet);
  }
  .web header .mark {
    color: var(--text);
    margin-inline-end: calc(var(--u) * 14);
  }
  .web header em {
    margin-inline-start: auto;
    padding: calc(var(--u) * 8) calc(var(--u) * 18);
    border-radius: 99px;
    background: var(--text);
    color: var(--bg);
    font-weight: 700;
    font-size: calc(var(--u) * 14);
  }
  .hero {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr calc(var(--u) * 400);
    gap: calc(var(--u) * 40);
    align-items: center;
  }
  .words h3 {
    margin: calc(var(--u) * 14) 0 calc(var(--u) * 12);
    font-size: calc(var(--u) * 54);
    line-height: 1.04;
    letter-spacing: -0.03em;
    text-wrap: balance;
  }
  .words p {
    max-width: 24em;
    font-size: calc(var(--u) * 19);
    color: var(--quiet);
  }
  .chip {
    display: inline-block;
    padding: calc(var(--u) * 4) calc(var(--u) * 13);
    border-radius: 99px;
    background: var(--pop);
    color: var(--on-pop);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-pop);
    font-weight: 700;
    font-size: calc(var(--u) * 13.5);
  }
  .row {
    display: flex;
    align-items: center;
    gap: calc(var(--u) * 12);
    margin-top: calc(var(--u) * 24);
    white-space: nowrap;
  }
  .link {
    color: var(--link);
    font-weight: 700;
    text-decoration: underline;
    text-underline-offset: 0.25em;
  }
  .web .art {
    height: calc(var(--u) * 330);
    border-radius: calc(var(--u) * 26);
    overflow: hidden;
  }
  .three {
    display: grid;
    grid-template-columns: 1.25fr 1.25fr 1fr;
    gap: calc(var(--u) * 16);
  }
  .card {
    height: calc(var(--u) * 104);
    padding: calc(var(--u) * 18) calc(var(--u) * 22);
    border-radius: calc(var(--u) * 20);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    font-size: calc(var(--u) * 14);
  }
  .card b {
    font-size: calc(var(--u) * 21);
    line-height: 1.2;
  }
  .card .big {
    font-size: calc(var(--u) * 44);
    line-height: 0.95;
  }
  .card.a {
    background: var(--second);
    color: var(--on-second);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-second);
  }
  .card.b {
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--rule);
  }
  .card.d {
    background: var(--lead);
    color: var(--on-lead);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-lead);
  }

  /* Mobile app */
  .app {
    background: var(--second);
  }
  .app .stage {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: calc(var(--u) * 34);
  }
  .phone {
    width: calc(var(--u) * 262);
    height: calc(var(--u) * 540);
    padding: calc(var(--u) * 24) calc(var(--u) * 20) calc(var(--u) * 20);
    border-radius: calc(var(--u) * 38);
    background: var(--bg);
    box-shadow: 0 calc(var(--u) * 18) calc(var(--u) * 44) rgb(0 0 0 / 0.22);
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 14);
  }
  .phone:nth-child(2) {
    margin-top: calc(var(--u) * 36);
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: calc(var(--u) * 21);
  }
  .face {
    width: calc(var(--u) * 34);
    height: calc(var(--u) * 34);
    border-radius: 50%;
    background: radial-gradient(circle at 50% 38%, var(--on-pop) 0 22%, transparent 23%), radial-gradient(circle at 50% 98%, var(--on-pop) 0 40%, transparent 41%), var(--pop);
  }
  .face.alt {
    background: radial-gradient(circle at 50% 38%, var(--on-second) 0 22%, transparent 23%), radial-gradient(circle at 50% 98%, var(--on-second) 0 40%, transparent 41%), var(--second);
  }
  .total {
    padding: calc(var(--u) * 16) calc(var(--u) * 16) calc(var(--u) * 11);
    border-radius: calc(var(--u) * 24);
    background: var(--lead);
    color: var(--on-lead);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-lead);
    font-size: calc(var(--u) * 14);
  }
  .total strong {
    display: block;
    font-size: calc(var(--u) * 42);
    line-height: 1.1;
    letter-spacing: -0.03em;
  }
  .total small {
    font-size: calc(var(--u) * 17);
    letter-spacing: 0;
  }
  .bars {
    display: flex;
    align-items: end;
    gap: calc(var(--u) * 7);
    height: calc(var(--u) * 74);
    margin-top: calc(var(--u) * 10);
  }
  .bars i {
    flex: 1;
    border-radius: calc(var(--u) * 6);
    background: color-mix(in srgb, var(--on-lead) 42%, var(--lead));
  }
  .bars .top-day {
    background: var(--on-lead);
  }
  .days {
    display: flex;
    gap: calc(var(--u) * 7);
    margin-top: calc(var(--u) * 5);
    font-size: calc(var(--u) * 11.5);
    text-align: center;
  }
  .days span {
    flex: 1;
  }
  .line {
    display: flex;
    align-items: center;
    gap: calc(var(--u) * 11);
    font-size: calc(var(--u) * 15);
  }
  .line span {
    margin-inline-start: auto;
    color: var(--quiet);
    font-size: calc(var(--u) * 13.5);
  }
  .tile {
    width: calc(var(--u) * 36);
    height: calc(var(--u) * 36);
    border-radius: calc(var(--u) * 11);
  }
  .tabs {
    margin-top: auto;
    display: flex;
    justify-content: space-between;
    padding: calc(var(--u) * 9) calc(var(--u) * 16);
    border-radius: 99px;
    background: var(--surface);
  }
  .tabs i {
    width: calc(var(--u) * 20);
    height: calc(var(--u) * 20);
    border-radius: 50%;
    box-shadow: inset 0 0 0 calc(var(--u) * 2) var(--quiet);
  }
  .tabs .on {
    width: calc(var(--u) * 44);
    border-radius: 99px;
    background: var(--text);
    box-shadow: none;
  }
  .phone.full {
    padding: 0 0 calc(var(--u) * 26);
    background: var(--lead);
    color: var(--on-lead);
    overflow: hidden;
  }
  .full .art {
    height: calc(var(--u) * 286);
    flex: none;
  }
  .full h4 {
    padding: calc(var(--u) * 10) calc(var(--u) * 24) 0;
    font-size: calc(var(--u) * 28);
    line-height: 1.16;
    letter-spacing: -0.02em;
  }
  .full .btn {
    margin: auto calc(var(--u) * 24) 0;
    text-align: center;
    background: var(--on-lead);
    color: var(--lead);
    box-shadow: none;
  }
  .dial {
    position: relative;
    width: calc(var(--u) * 196);
    height: calc(var(--u) * 196);
    margin: 0 auto;
  }
  .dial svg {
    transform: rotate(-90deg);
  }
  .dial circle {
    fill: none;
    stroke: var(--surface);
    stroke-width: 11;
  }
  .dial .done {
    stroke: var(--lead);
    stroke-linecap: round;
  }
  .dial div {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    text-align: center;
    color: var(--quiet);
    font-size: calc(var(--u) * 13.5);
  }
  .dial strong {
    font-size: calc(var(--u) * 42);
    line-height: 1.1;
    color: var(--text);
  }
  .phone p {
    text-align: center;
    color: var(--quiet);
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: calc(var(--u) * 10);
  }
  .mini {
    padding: calc(var(--u) * 13);
    border-radius: calc(var(--u) * 18);
    font-size: calc(var(--u) * 13);
  }
  .mini b {
    display: block;
    font-size: calc(var(--u) * 26);
    line-height: 1.1;
  }
  .mini.s {
    background: var(--second);
    color: var(--on-second);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-second);
  }
  .mini.p {
    background: var(--pop);
    color: var(--on-pop);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-pop);
  }
  .phone > .btn.go {
    margin-top: auto;
    text-align: center;
  }

  /* Posters */
  .poster {
    background: var(--surface);
  }
  .poster .stage {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: calc(var(--u) * 30);
  }
  .sheet {
    position: relative;
    width: calc(var(--u) * 286);
    height: calc(var(--u) * 440);
    padding: calc(var(--u) * 20);
    display: flex;
    flex-direction: column;
    box-shadow: 0 calc(var(--u) * 14) calc(var(--u) * 34) rgb(0 0 0 / 0.2);
    overflow: hidden;
  }
  .sheet p {
    margin-top: auto;
    display: flex;
    justify-content: space-between;
    gap: calc(var(--u) * 10);
    font-size: calc(var(--u) * 13.5);
  }
  .sheet.one {
    padding: 0;
    background: var(--bg);
  }
  .one .art {
    height: calc(var(--u) * 318);
  }
  .one h4 {
    padding: calc(var(--u) * 16) calc(var(--u) * 18) 0;
    font-size: calc(var(--u) * 29);
    line-height: 1.1;
    letter-spacing: -0.02em;
  }
  .one p {
    padding: 0 calc(var(--u) * 18) calc(var(--u) * 16);
    color: var(--quiet);
  }
  .sheet.two {
    height: calc(var(--u) * 500);
    background: var(--lead);
    color: var(--on-lead);
  }
  .two > span {
    font-weight: 700;
  }
  .two h3 {
    margin-top: calc(var(--u) * 14);
    font-size: calc(var(--u) * 74);
    line-height: 0.98;
    letter-spacing: -0.045em;
    overflow-wrap: anywhere;
  }
  .scene:lang(ar) .two h3 {
    line-height: 1.12;
    letter-spacing: 0;
  }
  .two i {
    position: absolute;
    inset-inline-end: calc(var(--u) * -46);
    bottom: calc(var(--u) * 74);
    width: calc(var(--u) * 210);
    height: calc(var(--u) * 210);
    border-radius: 50%;
    background: var(--second);
    box-shadow: calc(var(--u) * -78) calc(var(--u) * 34) 0 calc(var(--u) * -62) var(--pop);
  }
  .two p {
    position: relative;
    flex-direction: column;
    gap: 0;
  }
  .sheet.three {
    background: var(--text);
    color: var(--bg);
  }
  .three strong {
    font-size: calc(var(--u) * 218);
    line-height: 0.86;
    letter-spacing: -0.07em;
    color: var(--pop);
    margin-inline-start: calc(var(--u) * -8);
  }
  .poster .strip {
    height: calc(var(--u) * 128);
    margin: calc(var(--u) * 26) calc(var(--u) * -20) 0;
  }

  /* Charts */
  .chart {
    background: var(--surface);
  }
  .chart .stage {
    padding: calc(var(--u) * 26);
    display: grid;
    grid-template-columns: 1.75fr 1fr;
    grid-template-rows: 1fr 1fr;
    grid-template-areas: "wide kpi" "hours share";
    grid-template-rows: 1.35fr 1fr;
    gap: calc(var(--u) * 16);
  }
  .pane {
    min-width: 0;
    min-height: 0;
    padding: calc(var(--u) * 20) calc(var(--u) * 24);
    border-radius: calc(var(--u) * 22);
    background: var(--bg);
    display: flex;
    flex-direction: column;
  }
  .pane.wide {
    grid-area: wide;
  }
  .pane.hours {
    grid-area: hours;
  }
  .pane.share {
    grid-area: share;
  }
  .pane.kpi {
    grid-area: kpi;
    justify-content: center;
    background: var(--lead);
    color: var(--on-lead);
    box-shadow: inset 0 0 0 calc(var(--u) * 1.5) var(--edge-lead);
  }
  .kpi strong {
    font-size: calc(var(--u) * 104);
    line-height: 1;
    letter-spacing: -0.05em;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: calc(var(--u) * 10);
  }
  .head > span {
    color: var(--quiet);
    font-size: calc(var(--u) * 13.5);
  }
  .pane > b,
  .head b {
    font-size: calc(var(--u) * 18);
  }
  .keys {
    margin-inline-start: auto;
    display: flex;
    gap: calc(var(--u) * 16);
    font-size: calc(var(--u) * 14);
  }
  .keys span,
  .donut span {
    display: flex;
    align-items: center;
    gap: calc(var(--u) * 7);
  }
  .keys i,
  .donut span i {
    width: calc(var(--u) * 12);
    height: calc(var(--u) * 12);
    border-radius: calc(var(--u) * 4);
  }
  .columns {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: calc(var(--u) * 22);
    margin-top: calc(var(--u) * 26);
    text-align: center;
    color: var(--quiet);
    font-size: calc(var(--u) * 13);
  }
  .month {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 7);
  }
  .pair {
    flex: 1;
    display: flex;
    align-items: end;
    justify-content: center;
    gap: max(2px, calc(var(--u) * 3));
    border-bottom: 1px solid var(--rule);
  }
  .pair i {
    position: relative;
    width: calc(var(--u) * 24);
    border-radius: calc(var(--u) * 5) calc(var(--u) * 5) 0 0;
  }
  .pair span {
    position: absolute;
    inset-inline: calc(var(--u) * -8);
    bottom: calc(100% + var(--u) * 3);
    color: var(--text);
    font-weight: 700;
  }
  .donut {
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    gap: calc(var(--u) * 20);
    font-size: calc(var(--u) * 14);
  }
  .donut svg {
    width: calc(var(--u) * 124);
    height: calc(var(--u) * 124);
    flex: none;
    fill: none;
  }
  .donut div {
    flex: 1;
    display: grid;
    gap: calc(var(--u) * 8);
  }
  .donut b {
    margin-inline-start: auto;
  }
  .hours svg {
    flex: 1;
    min-height: 0;
    margin-top: calc(var(--u) * 10);
    border-bottom: 1px solid var(--rule);
  }
  .area {
    fill: color-mix(in srgb, var(--lead) 24%, var(--bg));
  }
  .edge {
    fill: none;
    stroke: var(--link);
    stroke-width: 2px;
  }
  .axis {
    display: flex;
    justify-content: space-between;
    margin-top: calc(var(--u) * 5);
    color: var(--quiet);
    font-size: calc(var(--u) * 13);
  }

  /* Brand */
  .brand {
    background: var(--second);
  }
  .paper {
    position: absolute;
    overflow: hidden;
    box-shadow: 0 calc(var(--u) * 12) calc(var(--u) * 30) rgb(0 0 0 / 0.2);
  }
  .letter {
    left: calc(var(--u) * 78);
    top: calc(var(--u) * 58);
    width: calc(var(--u) * 390);
    height: calc(var(--u) * 540);
    padding: calc(var(--u) * 36);
    background: var(--bg);
    transform: rotate(-4deg);
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 15);
  }
  .letter .mark {
    margin-bottom: calc(var(--u) * 54);
    font-size: calc(var(--u) * 30);
  }
  .letter u {
    height: calc(var(--u) * 7);
    border-radius: 9px;
    background: var(--rule);
  }
  .letter .short {
    width: 58%;
  }
  .stamp {
    margin-top: auto;
    width: calc(var(--u) * 58);
    height: calc(var(--u) * 58);
    border-radius: 50%;
    background: var(--pop);
  }
  .card-back,
  .card-front {
    width: calc(var(--u) * 384);
    height: calc(var(--u) * 222);
    border-radius: calc(var(--u) * 16);
  }
  .card-back {
    left: calc(var(--u) * 342);
    top: calc(var(--u) * 88);
    transform: rotate(5deg);
  }
  .card-front {
    left: calc(var(--u) * 300);
    top: calc(var(--u) * 322);
    padding: calc(var(--u) * 26);
    background: var(--lead);
    color: var(--on-lead);
    transform: rotate(-3deg);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    font-size: calc(var(--u) * 14.5);
  }
  .card-front .mark i {
    background: var(--on-lead);
    box-shadow: none;
  }
  .card-front div {
    display: grid;
  }
  .card-front span[dir] {
    text-align: start;
  }
  .scene:lang(ar) .card-front span[dir] {
    text-align: end;
  }
  .card-front strong {
    font-size: calc(var(--u) * 21);
  }
  .tag {
    left: calc(var(--u) * 762);
    top: calc(var(--u) * 76);
    width: calc(var(--u) * 168);
    height: calc(var(--u) * 354);
    padding: calc(var(--u) * 50) calc(var(--u) * 18) calc(var(--u) * 18);
    border-radius: calc(var(--u) * 84) calc(var(--u) * 84) calc(var(--u) * 14) calc(var(--u) * 14);
    background: var(--text);
    color: var(--bg);
    transform: rotate(3deg);
    display: flex;
    flex-direction: column;
    text-align: center;
    font-size: calc(var(--u) * 13);
  }
  .hole {
    position: absolute;
    top: calc(var(--u) * 20);
    left: calc(50% - var(--u) * 9);
    width: calc(var(--u) * 18);
    height: calc(var(--u) * 18);
    border-radius: 50%;
    background: var(--second);
  }
  .tag h4 {
    font-size: calc(var(--u) * 30);
    line-height: 1.2;
  }
  .tag .strip {
    flex: 1;
    min-height: 0;
    margin: calc(var(--u) * 14) calc(var(--u) * -18);
  }
  .seal {
    left: calc(var(--u) * 736);
    top: calc(var(--u) * 424);
    width: calc(var(--u) * 158);
    height: calc(var(--u) * 158);
    border-radius: 50%;
    background: var(--pop);
    color: var(--on-pop);
    transform: rotate(-10deg);
    display: grid;
    place-content: center;
    justify-items: center;
    font-size: calc(var(--u) * 25);
  }
  .seal i {
    width: calc(var(--u) * 38);
    height: calc(var(--u) * 38);
    border-radius: 50% 50% 50% 0;
    background: currentColor;
  }
  .scene:lang(ar) .words h3,
  .scene:lang(ar) .one h4,
  .scene:lang(ar) .full h4 {
    letter-spacing: 0;
    line-height: 1.25;
  }
  .scene:lang(ar) .words h3 {
    font-size: calc(var(--u) * 48);
  }
</style>
