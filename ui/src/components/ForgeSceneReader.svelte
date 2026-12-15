<script lang="ts">
  // The bilingual sample: one project summary in the samples' language and again in the other, each
  // in its own reading direction and face, with a byline, a link that shows more, a quotation and the
  // project's progress. Larger type and Read later answer at once in both.
  import { tr } from "../lib/i18n";
  import type { SampleState } from "../lib/forge";
  import Icon from "./Icon.svelte";

  let { language, sample = $bindable() }: { language: string; sample: SampleState } = $props();
  const uid = $props.id();
  const languages = $derived(language === "ar" ? ["ar", "en"] : ["en", "ar"]);
  const share = (lang: string) => new Intl.NumberFormat(lang, { style: "percent", maximumFractionDigits: 0 }).format(0.72);
</script>

<div class="reader" class:large={sample.large} data-bg="background" data-uses="background">
  <div class="tools">
    <button class="btn secondary small size" aria-pressed={sample.large} data-bg={sample.large ? "accent" : undefined}
      data-uses={sample.large ? "accent onAccent" : "border text"} onclick={() => (sample.large = !sample.large)}>
      <strong>Aa</strong>{tr(language, "نص أكبر")}
    </button>
    <button class="btn primary small" aria-pressed={sample.saved} data-bg="primary" data-uses="primary onPrimary" onclick={() => (sample.saved = !sample.saved)}>
      <Icon name={sample.saved ? "check" : "bookmark"} size={16} />{sample.saved ? tr(language, "أُضيف إلى المحفوظات") : tr(language, "حفظ للقراءة")}
    </button>
  </div>

  {#each languages as lang, i (lang)}
    <article class:other={i === 1} dir={lang === "ar" ? "rtl" : "ltr"} lang={lang} aria-labelledby="{uid}-{lang}">
      <h3 id="{uid}-{lang}" data-uses="text">{tr(lang, "ملخص المشروع")}</h3>
      <div class="byline">
        <span class="avatar" data-bg="accent" data-uses="accent onAccent" aria-hidden="true">{tr(lang, "نع")}</span>
        <span>
          <strong data-uses="text">{tr(lang, "نور عزيز")}</strong>
          <span class="sub" data-uses="muted">{tr(lang, "تحديث الهوية، قبل ساعتين")}</span>
        </span>
      </div>
      <p data-uses="text">
        {tr(lang, "اكتمل ٧٢٪ من المهام، والمراجعة التالية يوم الأحد.")}
        <button class="link" data-uses="primary" aria-expanded={sample.more} aria-controls="{uid}-{lang}-more" onclick={() => (sample.more = !sample.more)}>
          {sample.more ? tr(lang, "إخفاء التفاصيل") : tr(lang, "التفاصيل")}
        </button>
      </p>
      <p id="{uid}-{lang}-more" class="more sub" data-uses="muted" hidden={!sample.more}>{tr(lang, "بقيت ألوان تطبيق الجوال والأيقونات، وتُراجع مع الفريق يوم الأحد.")}</p>
      <blockquote data-uses="accent text">
        <p>{tr(lang, "«صارت الألوان الجديدة أوضح على الشاشات الصغيرة.»")}</p>
        <footer class="sub" data-uses="muted">{tr(lang, "لينا حداد، مراجعة التصميم")}</footer>
      </blockquote>
      <div class="progress">
        <span class="meter" data-uses="border primary" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={72} aria-label={tr(lang, "تقدم المشروع")}><i></i></span>
        <span class="sub num" data-uses="muted">{tr(lang, "{0} مكتمل", share(lang))}</span>
      </div>
    </article>
  {/each}
</div>

<style>
  .reader {
    display: grid;
    align-content: start;
    gap: 8px;
    min-block-size: 100%;
    padding: 20px 20px 32px;
    max-inline-size: 700px;
    margin-inline: auto;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 10px;
    padding-block-end: 8px;
  }
  .size strong {
    font-size: var(--text-body);
  }
  article {
    display: grid;
    gap: 12px;
    padding-block: 22px 18px;
    border-block-start: 1px solid var(--t-border);
    font-size: var(--text-lead);
  }
  article:lang(ar) {
    font-family: var(--font-arabic);
    line-height: 1.8;
  }
  article:lang(en) {
    font-family: var(--font-sans);
    line-height: 1.65;
  }
  h3 {
    font-size: var(--text-feature);
    font-weight: 700;
    line-height: 1.3;
  }
  .byline {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: var(--text-label);
    line-height: 1.4;
  }
  .byline > span:last-child {
    display: grid;
  }
  .link {
    font-size: inherit;
  }
  .more {
    font-size: var(--text-body);
  }
  blockquote {
    display: grid;
    gap: 4px;
    padding-inline-start: 14px;
    border-inline-start: 3px solid var(--t-accent);
  }
  blockquote p {
    font-weight: 550;
  }
  blockquote footer {
    font-size: var(--text-label);
  }
  .progress {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
  }
  .meter i {
    inline-size: 72%;
  }
  .progress .sub {
    font-size: var(--text-label);
  }
  .large article {
    font-size: var(--text-heading);
  }
  .large h3 {
    font-size: var(--text-display);
  }
  @container (max-width: 420px) {
    .reader {
      padding-inline: 14px;
    }
  }
</style>
