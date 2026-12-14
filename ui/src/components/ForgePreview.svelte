<script lang="ts">
  // The theme on a realistic interface: navigation, cards, buttons and their states, form fields
  // (focused, in error, disabled), badges, messages, a small chart and text in the other reading
  // direction. Every color is one of the theme's roles, as a CSS variable, so the preview is exactly
  // what an export gives. It is a picture of an interface, not one: nothing in it can be clicked or
  // focused, and assistive technology reads its caption instead of a dozen buttons that do nothing.
  // Each part names the roles it is drawn in (data-uses); the role under the pointer or keyboard in
  // the roles list (`spot`) rings every part that uses it, so a role is seen where it lives.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { themeVars } from "../lib/forge";
  import type { ThemeToken } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { roles, mode, spot = "" }: { roles: Record<string, ThemeToken>; mode: string; spot?: string } = $props();
  const vars = $derived(themeVars(roles));
  const id = `preview-${Math.random().toString(36).slice(2, 8)}`;

  const THIS_YEAR = [38, 52, 46, 61, 70, 84];
  const LAST_YEAR = [30, 41, 44, 48, 55, 62];
  const locale = $derived(app.language === "ar" ? "ar" : "en");
  const months = $derived(THIS_YEAR.map((_, i) => new Date(2026, i, 1).toLocaleDateString(locale, { month: "short" })));
  const revenue = $derived((48200).toLocaleString(locale));
  // The card in the other reading direction: Arabic beside an English interface, and English beside
  // an Arabic one, so a theme is seen working both ways.
  const other = $derived(
    app.language === "ar"
      ? { dir: "ltr" as const, lang: "en", title: "Project summary", body: "72% of tasks are done. The next review is on Sunday.", meta: "72% complete", go: "Continue", more: "Details" }
      : { dir: "rtl" as const, lang: "ar", title: "ملخص المشروع", body: "اكتمل ٧٢٪ من المهام، والمراجعة التالية يوم الأحد.", meta: "٧٢٪ مكتمل", go: "متابعة", more: "التفاصيل" },
  );
</script>

<figure class="preview" aria-labelledby={id} style={vars} style:color-scheme={mode} data-mode={mode} data-spot={spot || undefined}>
  <figcaption class="sr" {id}>{t("معاينة السمة في الوضع {0}: شريط تنقل وبطاقات وأزرار بحالاتها وحقول نموذج ورسائل ورسم بياني ونص بالاتجاه الآخر.", t(mode === "dark" ? "داكن" : "فاتح"))}</figcaption>
  <div class="ui" aria-hidden="true" data-specimen data-uses="background">
    <div class="nav" data-uses="surface border">
      <span class="brand" data-uses="text"><span class="mark" data-uses="primary"></span>{t("أطلس")}</span>
      <span class="links">
        <span class="link current" data-uses="text primary">{t("نظرة عامة")}</span>
        <span class="link" data-uses="muted">{t("المشاريع")}</span>
        <span class="link" data-uses="muted">{t("التقارير")}</span>
      </span>
      <span class="search" data-uses="background border muted"><Icon name="search" size={13} />{t("بحث")}</span>
      <span class="avatar" data-uses="accent onAccent">{t("رن")}</span>
    </div>

    <div class="content">
      <div class="intro">
        <span class="kicker" data-uses="muted">{t("الربع الثالث")}</span>
        <span class="heading" data-uses="text">{t("أداء الفريق")}</span>
        <span class="lead" data-uses="muted">{t("ارتفعت الإيرادات 12٪ منذ الربع الماضي، وتأخرت مهمتان.")}</span>
        <span class="buttons">
          <span class="btn primary" data-uses="primary onPrimary">{t("تقرير جديد")}</span>
          <span class="btn outline" data-uses="primary">{t("مشاركة")}</span>
          <span class="btn ghost" data-uses="primary">{t("التفاصيل")}</span>
        </span>
      </div>

      <div class="cards">
        <div class="card" data-uses="surface border">
          <span class="card-head">
            <span class="card-title" data-uses="text">{t("الإيرادات")}</span>
            <span class="badge success" data-uses="success"><Icon name="arrow-up" size={11} />12%</span>
          </span>
          <span class="number" data-uses="text">{revenue}</span>
          <svg class="chart" viewBox="0 0 240 120" data-uses="primary accent border muted">
            {#each [8, 30, 52, 74, 96] as y}<line class="grid" x1="0" x2="240" y1={y} y2={y} />{/each}
            {#each THIS_YEAR as value, i}
              <rect class="last" x={i * 40 + 8} y={96 - LAST_YEAR[i]} width="11" height={LAST_YEAR[i]} rx="2" />
              <rect class="this" x={i * 40 + 21} y={96 - value} width="11" height={value} rx="2" />
              <text class="axis" x={i * 40 + 20} y="114" text-anchor="middle">{months[i]}</text>
            {/each}
          </svg>
          <span class="legend" data-uses="muted">
            <span><i class="dot this"></i>{t("هذا العام")}</span>
            <span><i class="dot last"></i>{t("العام الماضي")}</span>
          </span>
        </div>

        <div class="card form" data-uses="surface border">
          <span class="card-title" data-uses="text">{t("الحساب")}</span>
          <span class="label" data-uses="text">{t("البريد الإلكتروني")}</span>
          <span class="input" data-uses="background border"><bdi>name@example.com</bdi></span>
          <span class="label" data-uses="text">{t("الفريق")} <small data-uses="muted">{t("عند التركيز")}</small></span>
          <span class="input focused" data-uses="background focus">{t("التصميم")}<i class="caret"></i></span>
          <span class="label" data-uses="text">{t("الموقع")} <small data-uses="muted">{t("فيه خطأ")}</small></span>
          <span class="input invalid" data-uses="background danger"><bdi>example</bdi></span>
          <span class="error" data-uses="danger"><Icon name="alert-triangle" size={13} />{t("أدخل عنواناً كاملاً، مثل https://example.com")}</span>
          <span class="label" data-uses="text">{t("الخطة")} <small data-uses="muted">{t("معطّل")}</small></span>
          <span class="input disabled" data-uses="surface border muted">{t("مجانية")}</span>
        </div>

        <div class="card" data-uses="surface border">
          <span class="card-title" data-uses="text">{t("حالات الأزرار")}</span>
          <span class="states">
            <span class="state"><span class="btn primary" data-uses="primary onPrimary">{t("حفظ")}</span><small data-uses="muted">{t("عادي")}</small></span>
            <span class="state"><span class="btn primary hover" data-uses="primary onPrimary text">{t("حفظ")}</span><small data-uses="muted">{t("عند المرور")}</small></span>
            <span class="state"><span class="btn primary focus" data-uses="primary onPrimary focus">{t("حفظ")}</span><small data-uses="muted">{t("عند التركيز")}</small></span>
            <span class="state"><span class="btn primary disabled" data-uses="primary onPrimary surface">{t("حفظ")}</span><small data-uses="muted">{t("معطّل")}</small></span>
          </span>
          <span class="card-title sub" data-uses="text">{t("الشارات")}</span>
          <span class="badges">
            <span class="badge success" data-uses="success"><Icon name="check" size={11} />{t("نشط")}</span>
            <span class="badge warning" data-uses="warning"><Icon name="clock" size={11} />{t("قيد المراجعة")}</span>
            <span class="badge danger" data-uses="danger"><Icon name="alert-triangle" size={11} />{t("متأخر")}</span>
            <span class="badge accent" data-uses="accent onAccent">{t("جديد")}</span>
            <span class="badge neutral" data-uses="muted border">{t("مسودة")}</span>
          </span>
        </div>

        <div class="card" data-uses="surface border">
          <span class="card-title" data-uses="text">{t("الرسائل")}</span>
          <span class="message success" data-uses="success"><Icon name="circle-check" size={16} /><span><b>{t("حُفظت التغييرات")}</b>{t("يراها فريقك الآن.")}</span></span>
          <span class="message warning" data-uses="warning"><Icon name="alert-triangle" size={16} /><span><b>{t("تنتهي التجربة بعد 3 أيام")}</b>{t("أضف وسيلة دفع لتستمر.")}</span></span>
          <span class="message danger" data-uses="danger"><Icon name="x" size={16} /><span><b>{t("تعذّر الدفع")}</b>{t("تحقق من بيانات البطاقة.")}</span></span>
        </div>

        <div class="card other" dir={other.dir} lang={other.lang} data-uses="surface border">
          <span class="card-title" data-uses="text">{other.title}</span>
          <span class="body" data-uses="muted">{other.body}</span>
          <span class="progress" data-uses="border primary"><span></span></span>
          <span class="meta" data-uses="muted">{other.meta}</span>
          <span class="buttons">
            <span class="btn primary" data-uses="primary onPrimary">{other.go}</span>
            <span class="btn ghost" data-uses="primary">{other.more}</span>
          </span>
        </div>
      </div>
    </div>
  </div>
</figure>

<style>
  .preview {
    margin: 0;
    border-radius: var(--radius-pane);
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line), var(--glass-shadow-small, 0 8px 24px rgb(0 0 0 / 0.12));
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  /* Only the theme's colors from here on. */
  .ui {
    position: relative;
    background: var(--t-background);
    color: var(--t-text);
    font-size: 13px;
    line-height: 1.5;
    user-select: none;
  }
  .nav {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 16px;
    background: var(--t-surface);
    border-bottom: 1px solid var(--t-border);
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
  }
  .mark {
    width: 18px;
    height: 18px;
    border-radius: 6px;
    background: var(--t-primary);
  }
  .links {
    display: flex;
    gap: 12px;
  }
  .link {
    color: var(--t-muted);
    padding-block: 4px;
    border-bottom: 2px solid transparent;
  }
  .link.current {
    color: var(--t-text);
    font-weight: 600;
    border-bottom-color: var(--t-primary);
  }
  .search {
    margin-inline-start: auto;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-width: 110px;
    padding: 4px 10px;
    border-radius: 8px;
    border: 1px solid var(--t-border);
    background: var(--t-background);
    color: var(--t-muted);
  }
  .avatar {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 999px;
    background: var(--t-accent);
    color: var(--t-on-accent);
    font-size: 11px;
    font-weight: 700;
  }
  .content {
    padding: 18px 16px 16px;
    display: grid;
    gap: 16px;
  }
  .intro {
    display: grid;
    gap: 4px;
    justify-items: start;
  }
  .kicker {
    color: var(--t-muted);
    font-size: 12px;
    font-weight: 600;
  }
  .heading {
    font-size: 20px;
    font-weight: 700;
    line-height: 1.3;
  }
  .lead {
    color: var(--t-muted);
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 8px;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    min-height: 30px;
    padding: 0 14px;
    border-radius: 8px;
    font-weight: 600;
    white-space: nowrap;
  }
  .btn.primary {
    background: var(--t-primary);
    color: var(--t-on-primary);
  }
  .btn.primary.hover {
    background: color-mix(in oklab, var(--t-primary) 86%, var(--t-text));
  }
  .btn.primary.focus {
    outline: 2px solid var(--t-focus);
    outline-offset: 2px;
  }
  .btn.primary.disabled {
    background: color-mix(in oklab, var(--t-primary) 32%, var(--t-surface));
    color: color-mix(in oklab, var(--t-on-primary) 55%, var(--t-surface));
  }
  .btn.outline {
    border: 1px solid var(--t-primary);
    color: var(--t-primary);
  }
  .btn.ghost {
    color: var(--t-primary);
    text-decoration: underline;
    text-underline-offset: 3px;
    padding-inline: 4px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
  }
  .card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 14px;
    border-radius: 12px;
    background: var(--t-surface);
    border: 1px solid var(--t-border);
    min-width: 0;
  }
  .card-head {
    align-self: stretch;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .card-title {
    font-weight: 700;
  }
  .card-title.sub {
    margin-top: 6px;
  }
  .number {
    font-size: 22px;
    font-weight: 700;
    line-height: 1.2;
  }
  .chart {
    align-self: stretch;
    width: 100%;
    height: auto;
  }
  .chart .grid {
    stroke: var(--t-border);
    stroke-width: 1;
  }
  .chart .this {
    fill: var(--t-primary);
  }
  .chart .last {
    fill: var(--t-accent);
  }
  .chart .axis {
    fill: var(--t-muted);
    font-size: 10px;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    color: var(--t-muted);
    font-size: 12px;
  }
  .legend span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 3px;
  }
  .dot.this {
    background: var(--t-primary);
  }
  .dot.last {
    background: var(--t-accent);
  }
  .form {
    align-items: stretch;
  }
  .label {
    font-size: 12px;
    font-weight: 600;
    margin-top: 2px;
  }
  .label small {
    font-weight: 400;
    color: var(--t-muted);
  }
  .input {
    display: flex;
    align-items: center;
    min-height: 30px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid var(--t-border);
    background: var(--t-background);
  }
  .input.focused {
    border-color: var(--t-focus);
    outline: 2px solid var(--t-focus);
    outline-offset: 1px;
  }
  .caret {
    width: 1px;
    height: 15px;
    margin-inline-start: 2px;
    background: var(--t-text);
  }
  .input.invalid {
    border: 2px solid var(--t-danger);
  }
  .error {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--t-danger);
    font-size: 12px;
  }
  .input.disabled {
    background: var(--t-surface);
    color: var(--t-muted);
    border-style: dashed;
  }
  .states {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px 8px;
    align-self: stretch;
  }
  .state {
    display: grid;
    justify-items: start;
    gap: 4px;
  }
  .state small {
    color: var(--t-muted);
    font-size: 11px;
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 8px;
    border-radius: 999px;
    border: 1px solid currentColor;
    background: var(--t-surface);
    font-size: 11px;
    font-weight: 600;
  }
  .badge.success,
  .message.success :global(.icon),
  .message.success b {
    color: var(--t-success);
  }
  .badge.warning,
  .message.warning :global(.icon),
  .message.warning b {
    color: var(--t-warning);
  }
  .badge.danger,
  .message.danger :global(.icon),
  .message.danger b {
    color: var(--t-danger);
  }
  .badge.accent {
    background: var(--t-accent);
    color: var(--t-on-accent);
    border-color: var(--t-accent);
  }
  .badge.neutral {
    color: var(--t-muted);
    border-color: var(--t-border);
  }
  .message {
    align-self: stretch;
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--t-border);
    border-inline-start: 3px solid;
    background: var(--t-surface);
    font-size: 12px;
  }
  .message.success {
    border-inline-start-color: var(--t-success);
  }
  .message.warning {
    border-inline-start-color: var(--t-warning);
  }
  .message.danger {
    border-inline-start-color: var(--t-danger);
  }
  .message span {
    display: grid;
  }
  .message b {
    font-weight: 700;
  }
  .other .body {
    color: var(--t-muted);
  }
  .progress {
    align-self: stretch;
    height: 6px;
    border-radius: 999px;
    background: var(--t-border);
    overflow: hidden;
  }
  .progress span {
    display: block;
    width: 72%;
    height: 100%;
    border-radius: inherit;
    background: var(--t-primary);
  }
  .meta {
    color: var(--t-muted);
    font-size: 12px;
  }

  /* Where a role lives: every part drawn in it gets a ring of black inside brand yellow, which reads
     on any color the theme can have, light or dark. Words keep their shape: text gets a small radius. */
  .kicker,
  .heading,
  .lead,
  .card-title,
  .number,
  .label,
  .label small,
  .state small,
  .error,
  .legend,
  .meta,
  .body,
  .brand {
    border-radius: 4px;
  }
  .preview [data-uses] {
    transition: box-shadow var(--dur-hover) var(--ease-out);
  }
  .preview[data-spot="surface"] [data-uses~="surface"],
  .preview[data-spot="border"] [data-uses~="border"],
  .preview[data-spot="text"] [data-uses~="text"],
  .preview[data-spot="muted"] [data-uses~="muted"],
  .preview[data-spot="primary"] [data-uses~="primary"],
  .preview[data-spot="onPrimary"] [data-uses~="onPrimary"],
  .preview[data-spot="accent"] [data-uses~="accent"],
  .preview[data-spot="onAccent"] [data-uses~="onAccent"],
  .preview[data-spot="focus"] [data-uses~="focus"],
  .preview[data-spot="success"] [data-uses~="success"],
  .preview[data-spot="warning"] [data-uses~="warning"],
  .preview[data-spot="danger"] [data-uses~="danger"] {
    box-shadow:
      0 0 0 2px #111111,
      0 0 0 4px #fff000;
  }
  /* The page itself: a ring inside its edge, drawn over the parts that sit on it. */
  .ui::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: var(--radius-pane);
    pointer-events: none;
    box-shadow:
      inset 0 0 0 3px #fff000,
      inset 0 0 0 5px #111111;
    opacity: 0;
    transition: opacity var(--dur-hover) var(--ease-out);
  }
  .preview[data-spot="background"] .ui::after {
    opacity: 1;
  }
  /* The bar runs edge to edge, where an outer ring would be cut off: its ring is drawn inside. */
  .preview[data-spot="surface"] .nav,
  .preview[data-spot="border"] .nav {
    box-shadow:
      inset 0 0 0 2px #fff000,
      inset 0 0 0 4px #111111;
  }
</style>
