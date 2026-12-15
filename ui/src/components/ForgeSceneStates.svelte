<script lang="ts">
  // Every component of the samples in each of its states at once, drawn at rest: what hovering,
  // pressing, focusing, disabling or an error would show, side by side, so no state has to be found
  // by hand. Nothing here is a control; it is a sheet to read.
  import { tr } from "../lib/i18n";
  import Icon from "./Icon.svelte";

  let { language }: { language: string } = $props();
  const tx = (text: string, ...args: (string | number)[]) => tr(language, text, ...args);
  const uid = $props.id();
  const share = $derived(new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 0 }));

  const STATES = [
    { name: "عادي", is: "" },
    { name: "عند التمرير", is: "is-hover" },
    { name: "عند الضغط", is: "is-active" },
    { name: "عند التركيز", is: "is-focus" },
    { name: "معطّل", is: "is-disabled" },
  ];
  const BUTTONS = [
    { name: "أساسي", kind: "primary", label: "حفظ", uses: "primary onPrimary", bg: "primary" },
    { name: "ثانوي", kind: "secondary", label: "إلغاء", uses: "border text", bg: "" },
    { name: "بلا خلفية", kind: "quiet", label: "لاحقاً", uses: "text", bg: "" },
    { name: "خطر", kind: "danger", label: "حذف", uses: "danger background", bg: "danger" },
  ];
  const FIELDS = [
    { name: "فارغ", is: "", value: "", uses: "background border muted" },
    { name: "عند التركيز", is: "is-focus", value: "", uses: "background focus muted" },
    { name: "معبّأ", is: "", value: "noor@atlas.example", uses: "background border text" },
    { name: "خطأ", is: "is-invalid", value: "noor@atlas", uses: "background danger text" },
    { name: "معطّل", is: "is-disabled", value: "", uses: "surface border muted" },
  ];
  const ALERTS = [
    { tone: "info", icon: "info-circle", title: "تحديث جاهز", body: "أعد التشغيل لتستخدم الإصدار الجديد.", uses: "primary text" },
    { tone: "success", icon: "circle-check", title: "حُفظت التغييرات", body: "يراها الفريق الآن.", uses: "success text" },
    { tone: "warning", icon: "clock", title: "تنتهي التجربة بعد ٣ أيام", body: "أضف طريقة دفع لتستمر.", uses: "warning text" },
    { tone: "danger", icon: "alert-triangle", title: "تعذّر الدفع", body: "تحقق من بيانات البطاقة وحاول مجدداً.", uses: "danger text" },
  ];
  const BADGES = [
    { kind: "neutral", label: "مسودة", uses: "background border text", bg: "background" },
    { kind: "solid", label: "جديد", uses: "primary onPrimary", bg: "primary" },
    { kind: "accent", label: "مميز", uses: "accent onAccent", bg: "accent" },
    { kind: "success", label: "نشط", uses: "success", bg: "" },
    { kind: "warning", label: "قيد المراجعة", uses: "warning", bg: "" },
    { kind: "danger", label: "متأخر", uses: "danger", bg: "" },
  ];
  /** A disabled control shows its page's colors, whatever its kind. */
  const usesIn = (uses: string, is: string) => (is === "is-disabled" ? "surface border muted" : is === "is-focus" ? uses + " focus" : uses);
</script>

<div class="states" data-bg="background" data-uses="background">
  <div class="card wide" role="group" data-bg="surface" data-uses="surface border" aria-labelledby="{uid}-buttons">
    <h4 id="{uid}-buttons" data-uses="text">{tx("الأزرار")}</h4>
    <!-- Narrow frames scroll the table sideways; the keyboard reaches it too (WCAG 2.1.1). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="table-wrap" role="group" tabindex="0" aria-labelledby="{uid}-buttons">
      <table class="grid-table">
        <thead>
          <tr>
            <td></td>
            {#each STATES as s (s.name)}<th scope="col" data-uses="muted">{tx(s.name)}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each BUTTONS as b (b.kind)}
            <tr>
              <th scope="row" data-uses="muted">{tx(b.name)}</th>
              {#each STATES as s (s.name)}
                <td>
                  <span class="btn {b.kind} {s.is}" data-bg={s.is === "is-disabled" ? "surface" : b.bg || undefined} data-uses={usesIn(b.uses, s.is)}>{tx(b.label)}</span>
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>

  <div class="card" role="group" data-bg="surface" data-uses="surface border" aria-labelledby="{uid}-fields">
    <h4 id="{uid}-fields" data-uses="text">{tx("الحقول")}</h4>
    <dl class="rows">
      {#each FIELDS as f (f.name)}
        <div class="row">
          <dt class="sub" data-uses="muted">{tx(f.name)}</dt>
          <dd>
            <span class="input {f.is}" data-bg={f.is === "is-disabled" ? "surface" : "background"} data-uses={f.uses}>
              {#if f.value}<span dir="ltr">{f.value}</span>{:else}<span class="sub" dir="ltr">name@example.com</span>{/if}
            </span>
            {#if f.is === "is-invalid"}<span class="hint error" data-uses="danger">{tx("أدخل عنوان بريد صالحاً.")}</span>{/if}
          </dd>
        </div>
      {/each}
    </dl>
  </div>

  <div class="card" role="group" data-bg="surface" data-uses="surface border" aria-labelledby="{uid}-choices">
    <h4 id="{uid}-choices" data-uses="text">{tx("الاختيارات")}</h4>
    <dl class="rows">
      <div class="row">
        <dt class="sub" data-uses="muted">{tx("مربع اختيار")}</dt>
        <dd class="across">
          <span class="choice-row"><span class="box" data-uses="muted"></span>{tx("غير محدد")}</span>
          <span class="choice-row"><span class="box is-on" data-uses="primary onPrimary"></span>{tx("محدد")}</span>
          <span class="choice-row"><span class="box is-on is-focus" data-uses="primary onPrimary focus"></span>{tx("عند التركيز")}</span>
          <span class="choice-row"><span class="box is-disabled" data-uses="muted"></span>{tx("معطّل")}</span>
        </dd>
      </div>
      <div class="row">
        <dt class="sub" data-uses="muted">{tx("زر اختيار")}</dt>
        <dd class="across">
          <span class="choice-row"><span class="dot" data-uses="muted"></span>{tx("غير محدد")}</span>
          <span class="choice-row"><span class="dot is-on" data-uses="primary"></span>{tx("محدد")}</span>
          <span class="choice-row"><span class="dot is-on is-focus" data-uses="primary focus"></span>{tx("عند التركيز")}</span>
        </dd>
      </div>
      <div class="row">
        <dt class="sub" data-uses="muted">{tx("مفتاح")}</dt>
        <dd class="across">
          <span class="choice-row"><span class="knob" data-uses="muted background"></span>{tx("مطفأ")}</span>
          <span class="choice-row"><span class="knob is-on" data-uses="primary onPrimary"></span>{tx("مفعّل")}</span>
          <span class="choice-row"><span class="knob is-on is-disabled" data-uses="primary onPrimary"></span>{tx("معطّل")}</span>
        </dd>
      </div>
    </dl>
  </div>

  <div class="card wide" role="group" data-bg="surface" data-uses="surface border" aria-labelledby="{uid}-messages">
    <h4 id="{uid}-messages" data-uses="text">{tx("الرسائل والشارات")}</h4>
    <div class="alerts">
      {#each ALERTS as a (a.tone)}
        <p class="alert {a.tone}" data-uses="{a.uses} border">
          <Icon name={a.icon} size={18} />
          <strong>{tx(a.title)}</strong>
          <span>{tx(a.body)}</span>
        </p>
      {/each}
    </div>
    <div class="badges">
      {#each BADGES as b (b.kind)}
        <span class="badge {b.kind}" data-bg={b.bg || undefined} data-uses={b.uses}>{tx(b.label)}</span>
      {/each}
    </div>
  </div>

  <div class="card wide" role="group" data-bg="surface" data-uses="surface border" aria-labelledby="{uid}-more">
    <h4 id="{uid}-more" data-uses="text">{tx("الروابط والتحميل")}</h4>
    <div class="misc">
      <div class="cell">
        <span class="sub" data-uses="muted">{tx("رابط")}</span>
        <span class="links">
          <span class="link" data-uses="primary">{tx("عادي")}</span>
          <span class="link is-hover" data-uses="primary">{tx("عند التمرير")}</span>
          <span class="link is-focus" data-uses="primary focus">{tx("عند التركيز")}</span>
        </span>
      </div>
      <div class="cell">
        <span class="sub" data-uses="muted">{tx("تلميح")}</span>
        <span class="tip" data-bg="text" data-uses="text background">{tx("نُسخ الرابط")}</span>
      </div>
      <div class="cell">
        <span class="sub" data-uses="muted">{tx("زر يحفظ")}</span>
        <span class="btn primary busy" data-bg="primary" data-uses="primary onPrimary"><Icon name="loader-2" size={16} />{tx("جارٍ الحفظ")}</span>
      </div>
      <div class="cell">
        <span class="sub" data-uses="muted">{tx("جارٍ الرفع، {0}", share.format(0.64))}</span>
        <span class="meter" data-uses="border primary"><i></i></span>
      </div>
      <div class="cell">
        <span class="sub" data-uses="muted">{tx("جارٍ التحميل")}</span>
        <span class="skeleton" data-uses="border" aria-hidden="true"><i></i><i></i><i></i></span>
      </div>
    </div>
  </div>
</div>

<style>
  .states {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-content: start;
    gap: 16px;
    min-block-size: 100%;
    padding: 20px 20px 28px;
  }
  .card {
    display: grid;
    align-content: start;
    gap: 14px;
    padding: 18px 20px 20px;
    min-inline-size: 0;
  }
  .wide {
    grid-column: 1 / -1;
  }
  h4 {
    font-size: var(--text-title);
    font-weight: 650;
    line-height: 1.35;
  }
  /* Nothing here can be pressed: the sheet shows the states, it does not have them. */
  .states :global(:is(.btn, .link)) {
    cursor: default;
  }
  .table-wrap {
    overflow-x: auto;
  }
  .grid-table {
    border-collapse: separate;
    border-spacing: 0 10px;
    inline-size: 100%;
    margin-block: -10px;
  }
  .grid-table th {
    padding: 0 12px 0 0;
    padding-inline: 0 12px;
    text-align: start;
    font-size: var(--text-label);
    font-weight: 550;
    color: var(--t-muted);
    white-space: nowrap;
  }
  .grid-table thead th {
    font-size: var(--text-caption);
  }
  .grid-table td {
    padding-inline-end: 12px;
  }
  .rows {
    display: grid;
    gap: 12px;
    margin: 0;
  }
  .row {
    display: grid;
    grid-template-columns: 7.5em minmax(0, 1fr);
    align-items: center;
    gap: 12px;
  }
  dt {
    font-size: var(--text-label);
    font-weight: 550;
  }
  dd {
    display: grid;
    gap: 4px;
    margin: 0;
    min-inline-size: 0;
  }
  .across {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
  }
  .input span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
    text-align: start;
  }
  .alerts {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  /* An announcement in the primary color: the samples have no information role of their own. */
  .info {
    color: var(--t-primary);
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .misc {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 18px 24px;
  }
  .cell {
    display: grid;
    align-content: start;
    justify-items: start;
    gap: 10px;
  }
  .cell > .sub {
    font-size: var(--text-label);
    font-weight: 550;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }
  .cell .meter {
    inline-size: 100%;
  }
  .cell .meter i {
    inline-size: 64%;
  }
  .skeleton {
    display: grid;
    gap: 7px;
    inline-size: 100%;
  }
  .skeleton i {
    display: block;
    block-size: 10px;
    border-radius: 6px;
    background: var(--t-border);
  }
  .skeleton i:nth-child(2) {
    inline-size: 82%;
  }
  .skeleton i:nth-child(3) {
    inline-size: 56%;
  }
  @container (max-width: 640px) {
    .states {
      grid-template-columns: minmax(0, 1fr);
      padding-inline: 14px;
    }
    .alerts {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 420px) {
    .row {
      grid-template-columns: minmax(0, 1fr);
      gap: 6px;
    }
  }
</style>
