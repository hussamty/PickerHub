<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { MODE_NAMES, themeVars } from "../lib/forge";
  import type { ThemeToken } from "../lib/types";
  import Icon from "./Icon.svelte";

  interface SampleState {
    month: number;
    lastYear: boolean;
    email: string;
    digest: boolean;
    submitted: boolean;
    quantity: number;
    added: boolean;
    large: boolean;
    saved: boolean;
  }
  let { roles, mode, screen, state = $bindable() }: {
    roles: Record<string, ThemeToken>; mode: string; screen: number; state: SampleState;
  } = $props();

  const sales = [34200, 52100, 40700, 58600, 62800, 74200];
  const previous = [26800, 39100, 44700, 38600, 47200, 52400];
  const months = $derived(sales.map((_, i) => new Date(2026, i, 1).toLocaleDateString(app.language, { month: "short" })));
  const money = (amount: number) => amount.toLocaleString(app.language, { style: "currency", currency: "USD", maximumFractionDigits: 0 });
  const valid = $derived(/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(state.email.trim()));
  const status = $derived(state.submitted ? (valid ? "success" : "danger") : "warning");
  const arabic = { title: "ملخص المشروع", body: "اكتمل ٧٢٪ من المهام، والمراجعة التالية يوم الأحد.", meta: "٧٢٪ مكتمل" };
  const english = { title: "Project summary", body: "72% of tasks are done. The next review is on Sunday.", meta: "72% complete" };
</script>

<figure class="demo" data-specimen style={themeVars(roles)} style:color-scheme={mode} aria-label={t("معاينة الوضع {0}", t(MODE_NAMES[mode]))}>
  {#if screen === 0}
    <div class="dash">
      <header>
        <strong class="brand"><Icon name="contrast-2" size={24} />{t("أطلس")}</strong>
        <span>{t("التقارير")}</span>
        <span class="avatar">{t("رن")}</span>
      </header>
      <div class="chart">
        <div class="row">
          <h3>{t("الإيرادات")} <span class="sub">{months[state.month]}</span></h3>
          <button class="outline" aria-pressed={state.lastYear} onclick={() => state.lastYear = !state.lastYear}>
            <Icon name={state.lastYear ? "check" : "plus"} size={16} />{t("العام الماضي")}
          </button>
        </div>
        <div class="metrics" aria-live="polite">
          <strong class="current"><bdi>{money(sales[state.month])}</bdi></strong>
          {#if state.lastYear}<span class="prior"><i></i><bdi>{money(previous[state.month])}</bdi></span>{/if}
        </div>
        <div class="bars" role="group" aria-label={t("الإيرادات الشهرية")}>
          {#each months as month, i}
            <button aria-pressed={state.month === i} aria-label={month + " " + money(sales[i])} onclick={() => state.month = i} title={money(sales[i])}>
              <span class="bars-pair">
                {#if state.lastYear}<i style:height={previous[i] / 800 + "%"}></i>{/if}
                <i class="now" style:height={sales[i] / 800 + "%"}></i>
              </span>
              <span>{month}</span>
            </button>
          {/each}
        </div>
      </div>
    </div>
  {:else if screen === 1}
    <form novalidate onsubmit={(e) => { e.preventDefault(); state.submitted = true; }}>
      <h3>{t("إشعارات الفريق")}</h3>
      <label class="email">
        {t("البريد الإلكتروني")}
        <input type="email" dir="ltr" autocomplete="off" placeholder="name@example.com" bind:value={state.email} oninput={() => state.submitted = false}
          aria-invalid={status === "danger"} aria-describedby="notice-{mode}" />
      </label>
      <label class="switch">
        <input type="checkbox" bind:checked={state.digest} onchange={() => state.submitted = false} />
        {t("ملخص أسبوعي للمشاريع")}
      </label>
      <p id="notice-{mode}" class="notice {status}" role="status">
        <Icon name={status === "success" ? "circle-check" : "alert-triangle"} size={18} />
        {status === "success" ? t("حُفظت التغييرات") : status === "danger" ? t("أدخل عنوان بريد صالحاً.") : t("لم تُحفظ التغييرات.")}
      </p>
      <button class="primary" type="submit" disabled={status === "success"}>{t("حفظ")}</button>
    </form>
  {:else if screen === 2}
    <div class="shop">
      <svg viewBox="0 0 320 320" aria-hidden="true">
        <rect width="320" height="320" fill="var(--t-surface)" />
        <g transform="rotate(-12 160 160)">
          <rect x="80" y="49" width="175" height="240" rx="5" fill="var(--t-border)" />
          <rect x="75" y="45" width="175" height="240" rx="5" fill="var(--t-text)" />
          <rect x="80" y="272" width="168" height="10" rx="3" fill="var(--t-background)" />
          <rect x="75" y="38" width="175" height="235" rx="5" fill="var(--t-primary)" />
          <circle cx="163" cy="147" r="65" fill="var(--t-accent)" />
          {#each [0, 1, 2, 3, 4, 5, 6, 7, 8] as i}
            <path d="M107 148Q163 72 219 148" transform="translate(0 {i * 7})" fill="none" stroke="var(--t-on-accent)" stroke-width="3" />
          {/each}
          <path d="M85 38V273" stroke="var(--t-on-primary)" opacity=".5" />
          <path d="M230 38V273" stroke="var(--t-text)" stroke-width="8" />
        </g>
      </svg>
      <div class="product">
        <div class="product-name">
          <h3>{t("دفتر الرسم")}</h3>
          <span class="tag">{t("جديد")}</span>
        </div>
        <p class="sub">{t("غلاف صلب وورق غير مسطّر، ١٦٠ صفحة.")}</p>
        <strong class="price" aria-live="polite">{money(state.quantity * 24)}</strong>
        <div class="quantity">
          <button aria-label={t("إنقاص الكمية")} disabled={state.quantity === 1} onclick={() => { state.quantity--; state.added = false; }}><Icon name="minus" /></button>
          <span>{state.quantity}</span>
          <button aria-label={t("زيادة الكمية")} disabled={state.quantity === 9} onclick={() => { state.quantity++; state.added = false; }}><Icon name="plus" /></button>
        </div>
        <button class="primary" aria-pressed={state.added} onclick={() => state.added = !state.added}>
          {#if state.added}<Icon name="check" />{/if}
          {state.added ? t("إزالة من السلة") : t("إضافة إلى السلة")}
        </button>
      </div>
    </div>
  {:else}
    <div class="reader" class:large={state.large}>
      <div class="row">
        <button class="outline" aria-pressed={state.large} onclick={() => state.large = !state.large}><strong>Aa</strong>{t("نص أكبر")}</button>
        <button class="primary" aria-pressed={state.saved} onclick={() => state.saved = !state.saved}>
          <Icon name={state.saved ? "check" : "plus"} size={16} />{state.saved ? t("أُضيف إلى المحفوظات") : t("حفظ للقراءة")}
        </button>
      </div>
      {#each [app.language === "ar", app.language !== "ar"] as ar, i}
        {@const copy = ar ? arabic : english}
        <article class:other={i === 1} dir={ar ? "rtl" : "ltr"} lang={ar ? "ar" : "en"}>
          <h3>{copy.title}</h3>
          <p>{copy.body}</p>
          <div class="progress"><i></i></div>
          <span class="sub">{copy.meta}</span>
        </article>
      {/each}
    </div>
  {/if}
</figure>

<style>
  .demo {
    container-type: inline-size;
    display: grid;
    background: var(--t-background);
    color: var(--t-text);
    border-radius: 20px;
    overflow: hidden;
    font-size: var(--text-body);
    min-height: 390px;
    --focus: var(--t-focus);
    box-shadow: inset 0 0 0 1px var(--t-border);
  }
  .demo :is(button,input) { transition: background-color var(--dur-hover), transform var(--dur-press); }
  button, .avatar, .tag, .notice, .switch, .brand, .prior { display: inline-flex; align-items: center; gap: 8px; }
  button { justify-content: center; min-height: 40px; border-radius: 9px; padding: 8px 14px; cursor: pointer; font-weight: 600; font-size: var(--text-control); }
  button:enabled:hover { background: color-mix(in srgb, var(--t-primary) 12%, var(--t-surface)); color: var(--t-text); }
  button:enabled:active { transform: scale(.98); }
  button:disabled { cursor: default; background: var(--t-surface); color: var(--t-muted); }
  .primary { color: var(--t-on-primary); background: var(--t-primary); }
  .primary:enabled:hover { background: color-mix(in srgb, var(--t-primary) 88%, var(--t-on-primary)); color: var(--t-on-primary); }
  .outline { border: 1px solid var(--t-border); }
  .outline[aria-pressed="true"], .tag, .avatar { background: var(--t-accent); color: var(--t-on-accent); }
  h3 { font-size: var(--text-feature); line-height: 1.4; font-weight: 700; }
  .sub, header { color: var(--t-muted); }
  h3 .sub { font-size: var(--text-body); font-weight: 500; margin-inline-start: 6px; }
  .row, header, .metrics { display: flex; gap: 12px; align-items: center; flex-wrap: wrap; }
  .row { justify-content: space-between; }
  header { padding: 14px 5%; gap: 24px; background: var(--t-surface); border-bottom: 1px solid var(--t-border); }
  .brand { font-size: var(--text-heading); color: var(--t-text); }
  .avatar { margin-inline-start: auto; width: 36px; height: 36px; border-radius: 50%; justify-content: center; font-weight: 700; }
  .chart { padding: 24px 5%; }
  .metrics { margin-block: 6px 16px; font-variant-numeric: tabular-nums; }
  .metrics strong { font-size: 32px; }
  .current { display: inline-flex; align-items: center; gap: 10px; }
  .current::before { content: ""; width: 14px; height: 14px; border-radius: 3px; background: var(--t-primary); }
  .prior i { width: 12px; height: 12px; border-radius: 3px; background: var(--t-accent); }
  .bars { display: grid; grid-template-columns: repeat(6, minmax(0,1fr)); gap: 6px; }
  .bars button { padding: 6px 0; display: grid; grid-template-columns: 1fr; gap: 8px; font-weight: 500; border: 1px solid transparent; }
  .bars button[aria-pressed="true"] { background: var(--t-surface); border-color: var(--t-primary); font-weight: 700; }
  .bars-pair { height: 160px; display: flex; align-items: end; justify-content: center; gap: 6%; }
  .bars i { width: min(33%, 36px); background: var(--t-accent); border-radius: 5px 5px 0 0; }
  .bars i.now { background: var(--t-primary); }
  form, .shop, .reader { align-self: center; justify-self: center; display: grid; width: min(90%, 800px); gap: 20px; margin-block: 32px; }
  form { width: min(90%, 460px); padding: 26px; border-radius: 16px; background: var(--t-surface); border: 1px solid var(--t-border); }
  .email { display: grid; gap: 8px; font-weight: 600; }
  input[type=email] { width: 100%; min-width: 0; color: var(--t-text); caret-color: var(--t-primary); background: var(--t-background); border: 1px solid var(--t-border); border-radius: 8px; padding: 12px; font-weight: 400; user-select: text; }
  input[type=email]::placeholder { color: var(--t-muted); }
  input[type=email]:focus { outline: 2px solid var(--t-focus); outline-offset: 2px; }
  input[aria-invalid="true"] { border-color: var(--t-danger); }
  .switch { cursor: pointer; }
  input[type=checkbox] { accent-color: var(--t-primary); width: 18px; height: 18px; cursor: pointer; }
  .notice { font-weight: 550; }
  .success { color: var(--t-success); }
  .danger { color: var(--t-danger); }
  .warning { color: var(--t-warning); }
  .shop { grid-template-columns: 1fr 1fr; gap: 6%; }
  .shop svg { width: 100%; border-radius: 16px; align-self: center; }
  .product { align-self: center; display: grid; justify-items: start; gap: 14px; }
  .product-name { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  .tag { padding: 4px 10px; font-size: var(--text-label); border-radius: 6px; font-weight: 600; }
  .quantity { display: flex; gap: 8px; align-items: center; border: 1px solid var(--t-border); border-radius: 10px; }
  .price { font-size: var(--text-heading); }
  .reader { width: min(90%, 640px); }
  article { padding-block: 16px; border-top: 1px solid var(--t-border); display: grid; gap: 8px; font-size: var(--text-lead); line-height: 1.8; }
  article:lang(ar) { font-family: var(--font-arabic); }
  article:lang(en) { font-family: var(--font-sans); }
  .large article { font-size: var(--text-heading); }
  .progress { height: 6px; border-radius: 4px; background: var(--t-border); overflow: hidden; }
  .progress i { display: block; width: 72%; height: 100%; background: var(--t-primary); }
  @media (max-height: 725px) {
    .demo { min-height: 288px; }
    .shop, .reader, form { margin-block: 18px; }
    .product { gap: 8px; }
    .bars-pair { height: 104px; }
  }
  @container (min-width: 360px) and (max-width: 460px) {
    .shop { grid-template-columns: 34% 1fr; gap: 5%; }
    .product { gap: 8px; }
    .product h3 { font-size: var(--text-heading); }
  }
  @container (max-width: 359px) {
    .shop { grid-template-columns: 1fr; gap: 18px; }
    .shop svg { max-height: 156px; }
    .product { gap: 10px; }
  }
  @container (max-width: 560px) {
    .bars { gap: 2px; }
    .bars button { font-size: var(--text-caption); }
    .metrics strong { font-size: var(--text-feature); }
    form { padding: 18px; }
  }
</style>
