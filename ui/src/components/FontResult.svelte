<script lang="ts">
  // What the engine said of a region: the verdict in words, up to five families to compare, and open
  // fonts to use instead.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { difference, excerpt, LICENSES, NEARNESS, ORIGINS, REASONS, SCRIPT_NAMES, verdict, weights } from "../lib/fonts";
  import { fonts, type Region } from "../lib/fonts.svelte";
  import type { FontAction, FontAnswer, FontCandidate } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Choice from "./Choice.svelte";
  import FontCompare from "./FontCompare.svelte";
  import FontSpecimen from "./FontSpecimen.svelte";

  let {
    region,
    answer,
    onlibrary,
    onlicense,
    oncode,
    onapply,
  }: {
    region: Region;
    answer: FontAnswer;
    onlibrary: () => void;
    onlicense: (c: FontCandidate) => void;
    oncode: (c: FontCandidate) => void;
    onapply: (c: FontCandidate) => void;
  } = $props();

  const run = $derived(answer.runs[Math.min(region.run, answer.runs.length - 1)]);
  const chosen = $derived(fonts.chosen(region));
  const headline = $derived(run ? verdict(run) : null);
  const reason = $derived(run?.reasons[0]);
  const more = $derived(run?.reasons.slice(1) ?? []);
  const sample = $derived(excerpt(fonts.sample.trim() || run?.text || ""));
  const alternative = $derived(!!chosen && !run?.candidates.some((c) => c.faceId === chosen.faceId));
  let saving = $state(false);

  function pick(c: FontCandidate) {
    region.picked = c.faceId;
  }
  // The list is one stop for Tab; the arrows walk through it, as in any list of choices.
  function walk(e: KeyboardEvent, list: FontCandidate[], i: number) {
    const to = { ArrowDown: i + 1, ArrowUp: i - 1, Home: 0, End: list.length - 1 }[e.key];
    if (to === undefined || !list[to]) return;
    e.preventDefault();
    pick(list[to]);
    (e.currentTarget as HTMLElement).parentElement?.parentElement?.querySelectorAll<HTMLElement>("[role=radio]")[to]?.focus();
  }
  async function save(c: FontCandidate) {
    saving = true;
    try {
      if (await ipc.fontSave(c.faceId)) app.toast("حُفظ {0} ومعه رخصته", undefined, [c.family]);
    } catch (e) {
      app.fail(e);
    } finally {
      saving = false;
    }
  }
  async function open(c: FontCandidate, action: FontAction) {
    try {
      await ipc.fontLink(c.faceId, action);
    } catch (e) {
      app.fail(e);
    }
  }
  const can = (c: FontCandidate, action: FontAction) => c.license.actions.includes(action);
</script>

{#snippet option(c: FontCandidate, list: FontCandidate[], i: number, tab: boolean)}
  <button
    class="option"
    class:on={chosen?.faceId === c.faceId}
    role="radio"
    aria-checked={chosen?.faceId === c.faceId}
    tabindex={tab ? 0 : -1}
    onclick={() => pick(c)}
    onkeydown={(e) => walk(e, list, i)}
  >
    <span class="specimen" dir={run.script === "arabic" ? "rtl" : "ltr"}><FontSpecimen font={c} text={sample} label={t("النص مرسوماً بخط {0} {1}", c.family, c.style)} /></span>
    <span class="name"><strong dir="ltr">{c.family}</strong> <span class="muted" dir="ltr">{c.style}</span></span>
    <span class="tags">
      {#if list === run.candidates}<span class="near {c.nearness}">{t(NEARNESS[c.nearness])}</span>{:else}<span class="near">{difference(c).map((p) => t(p)).join(t("، و"))}</span>{/if}
      {#if c.license.status === "verifiedOpen"}<span class="open"><Icon name="circle-check" size={14} />{t("مفتوح")}</span>{/if}
    </span>
  </button>
{/snippet}

{#if run && headline}
  <section class="glass result" aria-labelledby="font-verdict">
    <header>
      <div class="said" aria-live="polite">
        <h2 id="font-verdict" class={run.identity}>{t(headline[0], ...headline[1])}</h2>
        {#if reason}
          <p class="muted">{t(REASONS[reason])}</p>
        {:else if run.identity === "likely" && answer.combined}
          <p class="muted">{t("العائلة نفسها تفسّر النص العربي والإنجليزي معاً.")}</p>
        {/if}
      </div>
      {#if answer.runs.length > 1}
        <Choice raw options={answer.runs.map((r) => t(SCRIPT_NAMES[r.script]))} value={region.run} onchange={(i) => { region.run = i; region.picked = ""; }} label="جزء النص" />
      {/if}
    </header>
    {#if more.length}
      <details class="muted">
        <summary>{t("ملاحظات أخرى على النتيجة")}</summary>
        <ul>{#each more as r}<li>{t(REASONS[r])}</li>{/each}</ul>
      </details>
    {/if}

    {#if run.candidates.length}
      <div class="columns">
        <div class="side">
          <label class="sample">
            <span class="eyebrow">{t("جرّب نصاً آخر")}</span>
            <input class="field" type="text" dir="auto" maxlength="120" bind:value={fonts.sample} placeholder={excerpt(run.text)} />
          </label>
          <div class="options" role="radiogroup" aria-label={t("أقرب الخطوط")}>
            {#each run.candidates as c, i (c.faceId)}
              <div role="presentation">{@render option(c, run.candidates, i, chosen?.faceId === c.faceId || (alternative && i === 0))}</div>
            {/each}
          </div>
        </div>
        {#if chosen}
          <div class="detail">
            <FontCompare {region} {run} candidate={chosen} />
            <div class="identity">
              <h3 dir="ltr">{chosen.family} <span class="muted">{chosen.style}</span></h3>
              {#if chosen.kin.length}<p class="muted">{t("ترسم هذه الحروف نفسها أيضاً: {0}", chosen.kin.join(t("، ")))}</p>{/if}
            </div>
            <dl>
              <div><dt>{t("سُمك الحروف")}</dt><dd class="code">{weights(chosen)}</dd></div>
              {#if Math.abs(chosen.width - 100) >= 1}<div><dt>{t("العرض")}</dt><dd class="code">{Math.round(chosen.width)}%</dd></div>{/if}
              {#if Math.abs(chosen.tracking) >= 5}<div><dt>{t("تباعد الحروف")}</dt><dd class="code">{(chosen.tracking / 1000).toFixed(3)}em</dd></div>{/if}
              <div><dt>{t("المصدر")}</dt><dd>{t(ORIGINS[chosen.origin])}</dd></div>
              <div>
                <dt>{t("الرخصة")}</dt>
                <dd class:caution={chosen.license.status !== "verifiedOpen"}>{t(LICENSES[chosen.license.status])}{#if chosen.license.identifier}<bdi class="code id">{chosen.license.identifier}</bdi>{/if}</dd>
              </div>
            </dl>
            {#if chosen.license.status !== "verifiedOpen"}
              <p class="muted note">{t("تحقق من رخصته عند ناشره قبل استخدامه في عملك.")}</p>
            {/if}
            <div class="actions">
              <button class="pill pill-accent" onclick={() => onapply(chosen)}><Icon name="wand" size={16} />{t("استخدام في مظهر")}</button>
              {#if can(chosen, "saveWithLicense")}
                <button class="pill" disabled={saving} onclick={() => save(chosen)}><Icon name="download" size={16} />{t("حفظ الخط ورخصته")}</button>
              {/if}
              <button class="pill" onclick={() => app.copy(chosen.family, true)}><Icon name="copy" size={16} />{t("نسخ الاسم")}</button>
              <button class="pill" onclick={() => oncode(chosen)}><Icon name="code" size={16} />{t("الكود")}</button>
              {#if chosen.license.status === "verifiedOpen"}
                <button class="pill" onclick={() => onlicense(chosen)}><Icon name="file-text" size={16} />{t("الرخصة")}</button>
              {/if}
              {#if can(chosen, "sourcePage")}
                <button class="pill" onclick={() => open(chosen, "sourcePage")} title={t("يفتح صفحة الخط الرسمية في المتصفح")}><Icon name="external-link" size={16} />{t("الصفحة الرسمية")}</button>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    {:else}
      <div class="actions"><button class="pill pill-accent" onclick={onlibrary}><Icon name="books" size={16} />{t("إضافة خطوط")}</button></div>
    {/if}
    {#if run.identity === "unknown" && run.candidates.length}
      <div class="next"><span>{t("إن كان الخط لديك في ملف، أضفه وسيُعاد التحليل.")}</span><button class="pill" onclick={onlibrary}><Icon name="books" size={16} />{t("إضافة خطوط")}</button></div>
    {/if}
  </section>

  {#if run.alternatives.length}
    <section class="glass result" aria-labelledby="font-alternatives">
      <div class="said">
        <h2 id="font-alternatives">{t("بدائل مجانية")}</h2>
        <p class="muted">{t("خطوط مجانية موثّقة الرخصة، وهي أقرب ما لدينا إلى نص الصورة.")}</p>
      </div>
      <div class="cards" role="radiogroup" aria-label={t("بدائل مجانية")}>
        {#each run.alternatives as c, i (c.faceId)}
          <div class="card">
            {@render option(c, run.alternatives, i, chosen?.faceId === c.faceId || (!alternative && i === 0))}
            <div class="foot">
              <button class="license code" onclick={() => onlicense(c)} aria-label={t("رخصة {0}: {1}", c.family, c.license.identifier ?? "")}>{c.license.identifier}</button>
              {#if can(c, "saveWithLicense")}<button class="pill pill-quiet" disabled={saving} onclick={() => save(c)} aria-label={t("حفظ {0} ورخصته", c.family)}><Icon name="download" size={16} />{t("حفظ")}</button>{/if}
            </div>
          </div>
        {/each}
      </div>
    </section>
  {/if}
{/if}

<style>
  .result { padding: 20px; display: grid; gap: 16px; container-type: inline-size; }
  header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; }
  h2 { font-size: var(--text-heading); font-weight: 650; unicode-bidi: plaintext; }
  .said { display: grid; gap: 4px; }
  .said p, .note { font-size: var(--text-label); max-width: 68ch; }
  details { font-size: var(--text-label); }
  summary { cursor: pointer; width: fit-content; }
  ul { list-style: disc; padding-inline-start: 20px; }
  .columns { display: grid; grid-template-columns: minmax(230px, 0.8fr) minmax(0, 1.5fr); gap: 24px; align-items: start; }
  @container (max-width: 700px) { .columns { grid-template-columns: minmax(0, 1fr); } }
  .side, .options, .detail { display: grid; gap: 10px; min-width: 0; }
  .options > div { min-width: 0; }
  .detail { gap: 14px; }
  .sample { display: grid; gap: 6px; }
  .option {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px solid var(--line);
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out), border-color var(--dur-hover) var(--ease-out);
  }
  .option:hover { background: var(--tint); }
  .option.on { border-color: var(--accent-stroke); background: var(--tint); }
  .specimen { display: flex; align-items: center; min-height: 40px; overflow: hidden; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--text-control); }
  .name :is(strong, span) { unicode-bidi: isolate; }
  strong { font-weight: 600; }
  .tags { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 10px; font-size: var(--text-caption); }
  .near { color: var(--muted); }
  .near:is(.nearlyIdentical, .veryClose) { color: var(--ink); font-weight: 600; }
  .open { display: inline-flex; align-items: center; gap: 4px; color: var(--muted); }
  .identity { display: grid; gap: 2px; }
  h3 { font-size: var(--text-title); font-weight: 600; justify-self: start; }
  h3 .muted { font-weight: 400; }
  .identity p { font-size: var(--text-label); }
  dl { display: flex; flex-wrap: wrap; gap: 10px 28px; margin: 0; }
  dt { font-size: var(--text-caption); color: var(--muted); }
  dd { margin: 0; font-size: var(--text-control); }
  /* On both sides: the name runs left to right in either interface, so its own start is not the gap. */
  .id { margin-inline: 8px; color: var(--muted); }
  .caution { color: var(--danger); }
  .actions, .next { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .next { justify-content: space-between; border-top: 1px solid var(--line); padding-top: 14px; font-size: var(--text-label); }
  .cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 230px), 1fr)); gap: 12px; }
  .card { display: grid; align-content: space-between; min-width: 0; gap: 4px; }
  .foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding-inline: 4px; }
  .foot .pill { min-height: 34px; }
  .license { all: unset; font-family: var(--font-mono); font-size: var(--text-caption); color: var(--muted); padding: 6px 8px; cursor: pointer; text-decoration: underline; text-underline-offset: 3px; }
</style>
