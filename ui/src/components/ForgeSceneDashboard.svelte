<script lang="ts">
  // The dashboard sample: a project tool's overview. Its sections scroll into view, its search
  // filters the projects (down to an empty result), the bell opens the notifications, and the month
  // chosen in the chart sets the figures above it. Sample data, kept in memory only.
  import { tr } from "../lib/i18n";
  import type { SampleState } from "../lib/forge";
  import Icon from "./Icon.svelte";

  let { language, sample = $bindable() }: { language: string; sample: SampleState } = $props();
  const tx = (text: string, ...args: (string | number)[]) => tr(language, text, ...args);
  const uid = $props.id();

  const sales = [34200, 52100, 40700, 58600, 62800, 74200];
  const previous = [26800, 39100, 44700, 38600, 47200, 52400];
  const orders = [412, 538, 471, 602, 655, 731];
  const conversion = [2.9, 3.4, 3.1, 3.6, 3.4, 3.8];
  /** The conversion rate the sample team aims for, in percent. */
  const GOAL = 3.5;
  const SECTIONS = ["نظرة عامة", "الإيرادات", "المشاريع"];
  const PROJECTS = [
    { name: "تحديث الهوية", owner: "نور عزيز", status: "success", label: "على المسار", done: 72 },
    { name: "تطبيق الدفع", owner: "عمر صالح", status: "warning", label: "يحتاج مراجعة", done: 45 },
    { name: "مركز المساعدة", owner: "لينا حداد", status: "danger", label: "متأخر", done: 28 },
    { name: "تقرير الربع الثالث", owner: "يوسف كريم", status: "neutral", label: "مكتمل", done: 100 },
  ];
  const NOTES = [
    { text: "طلبت لينا مراجعة مركز المساعدة.", when: "قبل ٥ دقائق" },
    { text: "اكتمل تقرير الربع الثالث.", when: "أمس" },
  ];
  const ICONS: Record<string, string> = { success: "circle-check", warning: "clock", danger: "alert-triangle", neutral: "check" };

  const date = (month: number, options: Intl.DateTimeFormatOptions) => new Date(2026, month, 1).toLocaleDateString(language, options);
  const months = $derived(sales.map((_, i) => date(i, { month: "long" })));
  const short = $derived(sales.map((_, i) => date(i, { month: "short" })));
  const money = $derived(new Intl.NumberFormat(language, { style: "currency", currency: "USD", maximumFractionDigits: 0 }));
  const compact = $derived(new Intl.NumberFormat(language, { style: "currency", currency: "USD", notation: "compact", maximumFractionDigits: 0 }));
  const count = $derived(new Intl.NumberFormat(language));
  const change = $derived(new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 1, signDisplay: "exceptZero" }));
  const rate = $derived(new Intl.NumberFormat(language, { style: "percent", minimumFractionDigits: 1, maximumFractionDigits: 1 }));
  const share = $derived(new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 0 }));

  const m = $derived(sample.month);
  const average = (i: number) => sales[i] / orders[i];
  const TREND_ICONS: Record<string, string> = { success: "trending-up", danger: "trending-down", neutral: "minus" };
  /** A month-on-month change: its words, and the state it shows (up, down or none). */
  function moved(now: number, before: number | undefined) {
    const d = before ? (now - before) / before : 0;
    const tone = d > 0 ? "success" : d < 0 ? "danger" : "neutral";
    return { tone, icon: TREND_ICONS[tone], badge: change.format(d) };
  }
  const kpis = $derived([
    { label: "الطلبات", value: count.format(orders[m]), ...moved(orders[m], orders[m - 1]) },
    { label: "متوسط الطلب", value: money.format(average(m)), ...moved(average(m), m > 0 ? average(m - 1) : undefined) },
    conversion[m] < GOAL
      ? { label: "معدل التحويل", value: rate.format(conversion[m] / 100), tone: "warning", icon: "alert-triangle", badge: tx("أقل من الهدف") }
      : { label: "معدل التحويل", value: rate.format(conversion[m] / 100), tone: "success", icon: "circle-check", badge: tx("فوق الهدف") },
  ]);
  const rows = $derived.by(() => {
    const q = sample.query.trim().toLowerCase();
    return PROJECTS.map((p, i) => ({ ...p, i })).filter((p) => !q || tx(p.name).toLowerCase().includes(q) || tx(p.owner).toLowerCase().includes(q));
  });

  // A section chosen in the navigation scrolls this pane's frame to it (never the page around it).
  let sections: HTMLElement[] = $state([]);
  $effect(() => {
    const target = sections[sample.section];
    const screen = target?.closest<HTMLElement>(".screen");
    if (!target || !screen) return;
    screen.scrollTop = sample.section === 0 ? 0 : target.offsetTop - 16;
  });
  let bell = $state<HTMLButtonElement>();
  function closeNotes(e: KeyboardEvent) {
    if (e.key !== "Escape" || !sample.notes) return;
    e.preventDefault();
    sample.notes = false;
    bell?.focus();
  }
</script>

<div class="dash" data-bg="background" data-uses="background">
  <header class="bar" data-bg="surface" data-uses="surface border">
    <strong class="brand" data-uses="text"><Icon name="contrast-2" size={22} />{tx("أطلس")}</strong>
    <div class="sections" role="group" aria-label={tx("أقسام أطلس")}>
      {#each SECTIONS as section, i}
        <button class="section" aria-current={sample.section === i ? "true" : undefined} data-uses={sample.section === i ? "text primary" : "muted"} onclick={() => (sample.section = i)}>{tx(section)}</button>
      {/each}
    </div>
    <label class="input search" data-bg="background" data-uses="background border muted">
      <Icon name="search" size={16} />
      <input type="search" bind:value={sample.query} placeholder={tx("ابحث في المشاريع")} aria-label={tx("ابحث في المشاريع")} autocomplete="off" spellcheck="false" />
    </label>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="anchor" onkeydown={closeNotes}>
      <button
        class="btn quiet icon"
        bind:this={bell}
        data-uses="text"
        aria-label={sample.unread ? tx("الإشعارات، {0} غير مقروءة", count.format(sample.unread)) : tx("الإشعارات")}
        aria-expanded={sample.notes}
        aria-controls="{uid}-notes"
        onclick={() => (sample.notes = !sample.notes)}
      >
        <Icon name="bell" size={19} />
        {#if sample.unread}<span class="count num" data-bg="primary" data-uses="primary onPrimary" aria-hidden="true">{count.format(sample.unread)}</span>{/if}
      </button>
      {#if sample.notes}
        <div class="pop" id="{uid}-notes" data-bg="surface" data-uses="surface border">
          <div class="pop-head">
            <strong data-uses="text">{tx("الإشعارات")}</strong>
            {#if sample.unread}<button class="link" data-uses="primary" onclick={() => (sample.unread = 0)}>{tx("تعليم الكل كمقروء")}</button>{/if}
          </div>
          <ul>
            {#each NOTES as note, i}
              <li>
                <span class="mark" class:on={i < sample.unread} data-uses={i < sample.unread ? "primary" : undefined}></span>
                <span class="note">
                  <span data-uses="text">{tx(note.text)}{#if i < sample.unread}<span class="sr-only"> {tx("غير مقروء")}</span>{/if}</span>
                  <span class="sub" data-uses="muted">{tx(note.when)}</span>
                </span>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>
    <span class="avatar" data-bg="accent" data-uses="accent onAccent" aria-hidden="true">{tx("رن")}</span>
  </header>

  <div class="page">
    <div class="head" bind:this={sections[0]}>
      <h3 data-uses="text">{tx("نظرة عامة")}</h3>
      <p class="sub" data-uses="muted">{date(m, { month: "long", year: "numeric" })}</p>
    </div>

    <div class="kpis">
      {#each kpis as k (k.label)}
        <div class="card kpi" data-bg="surface" data-uses="surface border">
          <span class="sub" data-uses="muted">{tx(k.label)}</span>
          <strong class="value num" data-uses="text"><bdi>{k.value}</bdi></strong>
          <span class="badge {k.tone}" data-uses={k.tone === "neutral" ? "background border text" : k.tone}>
            <Icon name={k.icon} size={14} />
            <bdi>{k.badge}</bdi>
          </span>
        </div>
      {/each}
    </div>

    <div class="card chart" role="group" data-bg="surface" data-uses="surface border" bind:this={sections[1]} aria-labelledby="{uid}-revenue">
      <div class="row">
        <div class="title">
          <h4 id="{uid}-revenue" data-uses="text">{tx("الإيرادات")} <span class="sub" data-uses="muted">{months[m]}</span></h4>
          <div class="metrics" aria-live="polite">
            <span class="current" data-uses="text"><i data-uses="primary"></i><bdi class="num">{money.format(sales[m])}</bdi></span>
            {#if sample.lastYear}<span class="prior" data-uses="muted"><i data-uses="accent"></i><bdi class="num">{money.format(previous[m])}</bdi></span>{/if}
          </div>
        </div>
        <button
          class="btn secondary small"
          aria-pressed={sample.lastYear}
          data-bg={sample.lastYear ? "accent" : undefined}
          data-uses={sample.lastYear ? "accent onAccent" : "border text"}
          onclick={() => (sample.lastYear = !sample.lastYear)}
        >
          <Icon name={sample.lastYear ? "check" : "plus"} size={16} />{tx("العام الماضي")}
        </button>
      </div>
      <div class="plot">
        <div class="axis" aria-hidden="true">
          {#each [80000, 60000, 40000, 20000, 0] as v}<span class="sub num" data-uses="muted">{compact.format(v)}</span>{/each}
        </div>
        <div class="bars" role="group" aria-label={tx("الإيرادات الشهرية")} data-uses="border">
          {#each short as month, i}
            <button
              aria-pressed={sample.month === i}
              aria-label="{months[i]} {money.format(sales[i])}"
              title={money.format(sales[i])}
              data-bg={sample.month === i ? "background" : undefined}
              data-uses={sample.month === i ? "background primary" : undefined}
              onclick={() => (sample.month = i)}
            >
              <span class="pair">
                {#if sample.lastYear}<i class="then" data-uses="accent" style:height="{previous[i] / 800}%"></i>{/if}
                <i class="now" data-uses="primary" style:height="{sales[i] / 800}%"></i>
              </span>
              <span class="month" data-uses={sample.month === i ? "text" : "muted"}>{month}</span>
            </button>
          {/each}
        </div>
      </div>
    </div>

    <div class="card projects" role="group" data-bg="surface" data-uses="surface border" bind:this={sections[2]} aria-labelledby="{uid}-projects">
      <div class="row">
        <h4 id="{uid}-projects" data-uses="text">{tx("المشاريع")}</h4>
        <span class="sub num" data-uses="muted">{tx("{0} من {1}", count.format(rows.length), count.format(PROJECTS.length))}</span>
      </div>
      {#if rows.length}
        <table class="list">
          <thead>
            <tr data-uses="border muted">
              <th scope="col">{tx("المشروع")}</th>
              <th scope="col" class="owner">{tx("المسؤول")}</th>
              <th scope="col">{tx("حالة المشروع")}</th>
              <th scope="col" class="done">{tx("التقدم")}</th>
            </tr>
          </thead>
          <tbody>
            {#each rows as p (p.i)}
              <tr class:picked={sample.project === p.i} data-uses={sample.project === p.i ? "primary border" : "border"}>
                <td>
                  <button class="pick" aria-pressed={sample.project === p.i} data-uses="text" onclick={() => (sample.project = sample.project === p.i ? -1 : p.i)}>{tx(p.name)}</button>
                </td>
                <td class="owner" data-uses="muted">{tx(p.owner)}</td>
                <td>
                  <span class="badge {p.status}" data-uses={p.status === "neutral" ? "background border text" : p.status}><Icon name={ICONS[p.status]} size={14} />{tx(p.label)}</span>
                </td>
                <td class="done">
                  <span class="progress">
                    <span class="meter" data-uses="border primary" aria-hidden="true"><i style:width="{p.done}%"></i></span>
                    <span class="sub num" data-uses="muted">{share.format(p.done / 100)}</span>
                  </span>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <div class="empty">
          <span class="empty-icon" data-uses="muted"><Icon name="search" size={22} /></span>
          <p data-uses="text">{tx("لا مشاريع تطابق «{0}».", sample.query.trim())}</p>
          <button class="link" data-uses="primary" onclick={() => (sample.query = "")}>{tx("مسح البحث")}</button>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .dash {
    min-block-size: 100%;
    background: var(--t-background);
  }
  /* The app bar: brand, sections, search, notifications and the account. */
  .bar {
    position: sticky;
    z-index: 2;
    top: 0;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 10px 20px;
    background: var(--t-surface);
    border-block-end: 1px solid var(--t-border);
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: var(--text-title);
    font-weight: 700;
    white-space: nowrap;
  }
  .sections {
    display: flex;
    gap: 4px;
  }
  .section {
    position: relative;
    padding: 8px 10px;
    border-radius: 8px;
    color: var(--t-muted);
    font-weight: 550;
    font-size: var(--text-control);
    white-space: nowrap;
  }
  .section:hover {
    color: var(--t-text);
    background: color-mix(in srgb, var(--t-text) 6%, transparent);
  }
  .section[aria-current] {
    color: var(--t-text);
    font-weight: 650;
  }
  .section[aria-current]::after {
    content: "";
    position: absolute;
    inset-inline: 10px;
    inset-block-end: -11px;
    block-size: 2px;
    border-radius: 2px;
    background: var(--t-primary);
  }
  .search {
    flex: 1 1 160px;
    max-inline-size: 280px;
    min-block-size: 36px;
    margin-inline-start: auto;
  }
  .search input {
    block-size: 34px;
  }
  .search input::-webkit-search-cancel-button,
  .search input::-webkit-search-decoration {
    appearance: none;
  }
  .anchor {
    position: relative;
  }
  .count {
    position: absolute;
    inset-block-start: 3px;
    inset-inline-end: 3px;
    display: grid;
    place-items: center;
    min-inline-size: 17px;
    block-size: 17px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--t-primary);
    color: var(--t-on-primary);
    font-size: 11px;
    font-weight: 700;
    line-height: 1;
  }
  .pop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px 6px;
  }
  .pop-head .link {
    font-size: var(--text-label);
  }
  .pop ul {
    list-style: none;
    padding: 0;
    display: grid;
  }
  .pop li {
    display: grid;
    grid-template-columns: 8px minmax(0, 1fr);
    gap: 10px;
    padding: 10px;
    border-radius: 10px;
  }
  .pop li:hover {
    background: color-mix(in srgb, var(--t-text) 5%, transparent);
  }
  .mark {
    inline-size: 8px;
    block-size: 8px;
    margin-block-start: 8px;
    border-radius: 50%;
  }
  .mark.on {
    background: var(--t-primary);
  }
  .note {
    display: grid;
    gap: 2px;
    font-size: var(--text-label);
  }

  /* The page. */
  .page {
    display: grid;
    gap: 16px;
    padding: 22px 20px 28px;
  }
  .head {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  h3 {
    font-size: var(--text-feature);
    font-weight: 700;
    line-height: 1.25;
  }
  h4 {
    font-size: var(--text-title);
    font-weight: 650;
    line-height: 1.35;
  }
  h4 .sub {
    font-size: var(--text-body);
    font-weight: 500;
    margin-inline-start: 6px;
  }
  .kpis {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }
  .kpi {
    display: grid;
    justify-items: start;
    gap: 6px;
    padding: 16px;
  }
  .kpi .sub {
    font-size: var(--text-label);
    font-weight: 550;
  }
  .value {
    font-size: var(--text-feature);
    font-weight: 700;
    line-height: 1.2;
  }
  .chart,
  .projects {
    display: grid;
    gap: 14px;
    padding: 18px 20px 20px;
  }
  .row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
  }
  .title {
    display: grid;
    gap: 6px;
  }
  .metrics {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 16px;
  }
  .metrics span {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .current {
    font-size: var(--text-display);
    font-weight: 700;
    line-height: 1.2;
  }
  .prior {
    color: var(--t-muted);
    font-weight: 550;
  }
  .metrics i {
    inline-size: 12px;
    block-size: 12px;
    border-radius: 3px;
  }
  .current i {
    background: var(--t-primary);
  }
  .prior i {
    background: var(--t-accent);
  }
  /* The chart: the scale at the reading start, gridlines behind the bars. */
  .plot {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 10px;
  }
  .axis {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    block-size: 188px;
    margin-block-start: -4px;
    font-size: var(--text-caption);
    text-align: end;
  }
  .bars {
    position: relative;
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 6px;
  }
  .bars::before {
    content: "";
    position: absolute;
    inset-inline: 0;
    inset-block-start: 6px;
    block-size: 181px;
    background: linear-gradient(var(--t-border) 1px, transparent 1px) 0 0 / 100% 25%;
    border-block-end: 1px solid var(--t-border);
    pointer-events: none;
  }
  .bars button {
    position: relative;
    display: grid;
    gap: 8px;
    padding: 6px 0 4px;
    border-radius: 10px;
    border: 1px solid transparent;
    transition:
      background-color var(--dur-hover) var(--ease-out),
      border-color var(--dur-hover) var(--ease-out);
  }
  .bars button:hover {
    background: color-mix(in srgb, var(--t-text) 5%, transparent);
  }
  .bars button[aria-pressed="true"] {
    background: var(--t-background);
    border-color: var(--t-primary);
  }
  .pair {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 6%;
    block-size: 180px;
  }
  .pair i {
    inline-size: min(32%, 30px);
    border-radius: 5px 5px 2px 2px;
  }
  .then {
    background: var(--t-accent);
  }
  .now {
    background: var(--t-primary);
  }
  .month {
    color: var(--t-muted);
    font-size: var(--text-label);
    font-weight: 550;
  }
  [aria-pressed="true"] .month {
    color: var(--t-text);
    font-weight: 700;
  }
  /* The projects table. */
  .list {
    inline-size: 100%;
    border-collapse: separate;
    border-spacing: 0;
    font-size: var(--text-label);
  }
  th {
    padding: 8px 10px;
    text-align: start;
    font-weight: 600;
    color: var(--t-muted);
    border-block-end: 1px solid var(--t-border);
    white-space: nowrap;
  }
  td {
    padding: 10px;
    border-block-end: 1px solid var(--t-border);
    vertical-align: middle;
  }
  tbody tr:last-child td {
    border-block-end: 0;
  }
  tbody tr:hover td {
    background: color-mix(in srgb, var(--t-text) 4%, transparent);
  }
  tr.picked td {
    background: color-mix(in srgb, var(--t-primary) 9%, var(--t-surface));
  }
  tr.picked td:first-child {
    position: relative;
  }
  tr.picked td:first-child::before {
    content: "";
    position: absolute;
    inset-block: 0;
    inset-inline-start: 0;
    inline-size: 3px;
    background: var(--t-primary);
  }
  .pick {
    font-weight: 650;
    text-align: start;
    border-radius: 6px;
  }
  .pick:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .owner {
    color: var(--t-muted);
    white-space: nowrap;
  }
  .progress {
    display: grid;
    grid-template-columns: minmax(48px, 1fr) 3.2em;
    align-items: center;
    gap: 8px;
  }
  .progress .sub {
    text-align: end;
  }
  .empty {
    display: grid;
    justify-items: center;
    gap: 8px;
    padding: 28px 12px;
    text-align: center;
  }
  .empty-icon {
    display: grid;
    place-items: center;
    inline-size: 44px;
    block-size: 44px;
    border-radius: 50%;
    color: var(--t-muted);
    background: var(--t-background);
  }

  @container (max-width: 720px) {
    .sections {
      display: none;
    }
  }
  @container (max-width: 560px) {
    .bar {
      gap: 10px;
      padding-inline: 14px;
    }
    .page {
      padding-inline: 14px;
    }
    .kpis {
      grid-template-columns: minmax(0, 1fr);
    }
    .kpi {
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
    }
    .kpi .sub {
      grid-column: 1 / -1;
    }
    .owner {
      display: none;
    }
    .axis {
      display: none;
    }
    .plot {
      grid-template-columns: minmax(0, 1fr);
    }
    .bars {
      gap: 2px;
    }
    .current {
      font-size: var(--text-feature);
    }
  }
  @container (max-width: 420px) {
    .brand {
      font-size: 0;
      gap: 0;
    }
    .done {
      display: none;
    }
    .chart,
    .projects {
      padding: 16px 14px;
    }
  }
</style>
