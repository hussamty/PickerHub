<script lang="ts">
  // One pair of colors, one question: is it readable for what it is used for? The use, size and
  // weight chosen here decide the verdict; the other WCAG lines are details under it, and what does
  // not pass comes with the nearest colors that do.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { pageSteps } from "../lib/page-steps.svelte";
  import Icon from "../components/Icon.svelte";
  import ColorField from "../components/ColorField.svelte";
  import Choice from "../components/Choice.svelte";
  import BackdropCheck from "../components/BackdropCheck.svelte";
  import TextUse from "../components/TextUse.svelte";
  import Verdict from "../components/Verdict.svelte";
  import WayRow from "../components/WayRow.svelte";
  import { backdrop } from "../lib/backdrop.svelte";
  import { composite, contrastAPCA, contrastWCAG21 } from "../lib/color-tools";
  import { CHECKS, apcaTarget, fixes, isLargeText, levelFor, requiredRatio, type Fix } from "../lib/contrast";

  const tools = app.tools;
  const pair = $derived({ fg: app.contrastFg, bg: app.contrastBg, opacity: tools.opacity });
  pageSteps(
    () => ({ ...pair }),
    (was) => {
      app.contrastFg = was.fg;
      app.contrastBg = was.bg;
      tools.opacity = was.opacity;
    },
  );

  const share = $derived(tools.opacity / 100);
  const visible = $derived(composite(pair.fg, pair.bg, share));
  const ratio = $derived(contrastWCAG21(visible, pair.bg));
  const lc = $derived(contrastAPCA(pair.bg, visible));
  const usage = $derived(tools.usage);
  const level = $derived(tools.contrastTarget === 7 ? "AAA" : "AA");
  const large = $derived(isLargeText(tools.textSize, tools.weight));
  const needs = $derived(requiredRatio(usage, level, large));
  const pass = $derived(ratio >= needs);
  const reached = $derived(levelFor(ratio, usage, large));
  const wanted = $derived(apcaTarget(usage, tools.textSize, tools.weight));
  const ways = $derived(pass ? [] : fixes(pair.fg, pair.bg, share, needs));
  const purpose = $derived(usage === "ui" ? "زر أو أيقونة" : large ? "نص كبير" : "نص عادي");
  const wayLabel = (way: Fix) => (way.role === "fg" ? (way.lighter ? "نص أفتح" : "نص أغمق") : way.lighter ? "خلفية أفتح" : "خلفية أغمق");
  const uiWayLabel = (way: Fix) => (way.role === "fg" ? (way.lighter ? "عنصر أفتح" : "عنصر أغمق") : way.lighter ? "خلفية أفتح" : "خلفية أغمق");

  function apply(way: Fix) {
    if (way.role === "fg") app.contrastFg = way.hex;
    else app.contrastBg = way.hex;
  }
  function swap() {
    [app.contrastFg, app.contrastBg] = [app.contrastBg, app.contrastFg];
  }
  async function saveRoles() {
    const p = app.palette;
    if (!p) return;
    const old = [p.roles.text, p.roles.background];
    if (old[0] === visible && old[1] === pair.bg) return app.toast("اللونان محفوظان في {0}", undefined, [p.name]);
    await app.edit([{ op: "setRoles", id: p.id, roles: { ...p.roles, text: visible, background: pair.bg } }], "حُفظ لونا النص والخلفية في {0}", { args: [p.name] });
  }
  const KINDS = ["color", "gradient", "picture"] as const;
</script>

{#snippet sample()}
  <section class="preview" style:background={pair.bg} style:color={visible} aria-label={t("معاينة")}>
    {#if usage === "text"}
      <h2 style:font-size="{tools.textSize}px" style:font-weight={tools.weight}>{t("تصميم واضح للجميع")}</h2>
      <p>{t("هكذا يظهر النص على هذه الخلفية")}</p>
    {:else}
      <!-- Only shapes: what WCAG holds to 3:1 is the edge, the icon and the line, not their labels. -->
      <div class="parts" aria-hidden="true">
        <span class="part button"><Icon name="search" size={22} /></span>
        <span class="part ring"><Icon name="heart" size={22} /></span>
        <span class="part switch"><i></i></span>
        <span class="part check"><Icon name="check" size={18} /></span>
        <span class="part input"></span>
        <svg class="line" viewBox="0 0 220 60" preserveAspectRatio="none"><path d="M2 50 L40 34 L78 42 L116 18 L154 27 L218 6" /></svg>
      </div>
    {/if}
  </section>
{/snippet}
{#snippet colors()}
  <div class="pair">
    <div class="side">
      <span class="muted small">{t(usage === "ui" ? "لون العنصر" : "لون النص")}</span>
      <ColorField id="contrast-fg" hex={pair.fg} label={usage === "ui" ? "لون العنصر" : "لون النص"} behind={pair.bg} oninput={(h) => (app.contrastFg = h)} onchange={(h) => (app.contrastFg = h)} />
      <button class="use" disabled={pair.fg === app.ws!.color} onclick={() => (app.contrastFg = app.ws!.color)}><span class="chip" style:background={app.ws!.color} aria-hidden="true"></span>{t("استخدام اللون الحالي")}</button>
    </div>
    <button class="round swap" onclick={swap} title={t("تبديل اللونين")} aria-label={t("تبديل اللونين")}><Icon name="arrows-exchange" size={17} /></button>
    <div class="side">
      <span class="muted small">{t("الخلفية")}</span>
      <ColorField id="contrast-bg" hex={pair.bg} label="الخلفية" behind="#FFFFFF" oninput={(h) => (app.contrastBg = h)} onchange={(h) => (app.contrastBg = h)} />
      <button class="use" disabled={pair.bg === app.ws!.color} onclick={() => (app.contrastBg = app.ws!.color)}><span class="chip" style:background={app.ws!.color} aria-hidden="true"></span>{t("استخدام اللون الحالي")}</button>
    </div>
  </div>
  <label class="slider-row">
    <span class="muted small">{t("الظهور")}</span>
    <input type="range" min="0" max="100" bind:value={tools.opacity} />
    <span class="code small val">{tools.opacity}%</span>
  </label>
  {#if tools.opacity < 100}
    <p class="muted small blended">{t("اللون كما يظهر فعلاً")} <span class="chip" style:background={visible} aria-hidden="true"></span> <button class="link code" onclick={() => app.copy(visible)}>{visible}</button></p>
  {/if}
{/snippet}
{#snippet keeping()}
  {#if app.palette}
    {@const saved = app.palette}
    <button class="pill save" onclick={saveRoles} title={t("يُحفظان كلون للنص ولون للخلفية")}>
      <Icon name="device-floppy" size={16} /><span class="to">{t("حفظ اللونين في")} <span dir="auto">{saved.name}</span></span>
      <span class="two" aria-hidden="true"><i style:background={visible}></i><i style:background={pair.bg}></i></span>
      <span class="code small" dir="ltr">{visible} / {pair.bg}</span>
    </button>
  {/if}
{/snippet}
{#snippet purposes()}
  <div class="use-row">
    <Choice options={["نص", "زر أو أيقونة"]} value={usage === "ui" ? 1 : 0} onchange={(i) => (tools.usage = i === 1 ? "ui" : "text")} label="أين تستخدم اللونين؟" />
    {#if usage === "text"}
      <Choice options={["AA (المعتاد)", "AAA (الأعلى)"]} value={level === "AAA" ? 1 : 0} onchange={(i) => (tools.contrastTarget = i === 1 ? 7 : 4.5)} label="المستوى" />
    {/if}
  </div>
  {#if usage === "text"}
    <TextUse />
  {/if}
{/snippet}
{#snippet answer()}
  <Verdict {pass} {ratio} {needs} detail={t(pass ? "مناسب: {1} · {0}" : "غير مناسب: {1} · {0}", usage === "ui" ? "AA" : pass && reached ? reached : level, t(purpose))} />
  {#if !pass}
    <div class="ways">
      {#each ways as way (way.role + way.lighter)}
        <WayRow
          bg={way.role === "bg" ? way.hex : pair.bg}
          fg={composite(way.role === "fg" ? way.hex : pair.fg, way.role === "bg" ? way.hex : pair.bg, share)}
          glyph={usage === "ui" ? "◯" : "Aa"}
          label={t(usage === "ui" ? uiWayLabel(way) : wayLabel(way))}
          detail={`${way.role === "fg" ? pair.fg : pair.bg} → ${way.hex}`}
          ratio={way.ratio}
          onclick={() => apply(way)}
        />
      {:else}
        <p class="muted small">{t("اللون باهت جداً. زد «الظهور» أو غيّر أحد اللونين.")}</p>
      {/each}
    </div>
  {/if}
{/snippet}
{#snippet advisory()}
  <p class="apca small"><span class="code">APCA Lc {Math.abs(lc).toFixed(1)}</span> <span class="muted">{t(Math.abs(lc) >= wanted ? "أعلى من المنصوح به ({0})" : "أقل من المنصوح به ({0})", wanted)} · {t("للاسترشاد فقط")}</span></p>
{/snippet}
{#snippet results()}
  <ul class="checks">
    {#each CHECKS as check (check.id)}
      {@const ok = ratio >= check.needs}
      <li class:fail={!ok}>
        <span class="state"><Icon name={ok ? "check" : "x"} size={15} /></span>
        <span>{t(check.label)}</span>
        <span class="code small muted">{check.level} · {check.needs}:1</span>
        <span class="small result">{t(ok ? "مناسب" : "غير مناسب")}</span>
      </li>
    {/each}
  </ul>
{/snippet}

<div class="ground"><span class="muted">{t("الخلفية")}</span><Choice wide={app.compact} options={["لون", "تدرج", "صورة"]} value={KINDS.indexOf(backdrop.kind)} onchange={(i) => (backdrop.kind = KINDS[i])} label="الخلفية" /></div>
{#if backdrop.kind !== "color"}
  <BackdropCheck />
{:else if app.compact}
  <!-- The sample stays in sight; the answer comes right under it, then what decides it. -->
  <div class="stick">{@render sample()}</div>
  <section class="answer" aria-label={t("النتيجة")}>{@render answer()}</section>
  <section class="glass card">{@render colors()}</section>
  <section class="glass card">{@render purposes()}</section>
  <details class="glass card">
    <summary>{t("النتيجة لكل نوع من النصوص")}<Icon name="chevron-down" size={18} /></summary>
    {@render results()}
    {@render advisory()}
  </details>
  {@render keeping()}
{:else}
  <div class="grid">
    <div class="col">
      {@render sample()}
      <section class="glass card">
        {@render colors()}
        {@render keeping()}
      </section>
    </div>
    <div class="col">
      <section class="glass card">
        {@render purposes()}
        {@render answer()}
        {@render advisory()}
      </section>
      <section class="glass card">
        <h3 class="title">{t("النتيجة لكل نوع من النصوص")}</h3>
        {@render results()}
      </section>
    </div>
  </div>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(340px, 100%), 1fr));
    gap: 18px;
    align-items: start;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 18px;
    min-width: 0;
  }
  /* The frame holds the largest sample (48 px, two lines) and keeps that size for every other one:
     the text is centred in it and clamped, never the frame stretched. */
  .preview {
    box-sizing: border-box;
    block-size: 236px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 10px;
    overflow: hidden;
    border-radius: 24px;
    padding: 24px 28px;
    border: 1px solid var(--line);
  }
  /* It stays while the answer and the colors pass under it, on a screen with room for both. */
  .stick {
    margin-bottom: -8px;
    padding-bottom: 8px;
    background: var(--canvas);
  }
  .stick .preview {
    block-size: 172px;
    padding: 18px 22px;
  }
  @media (min-height: 620px) {
    .stick {
      position: sticky;
      top: 0;
      z-index: 5;
    }
  }
  summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin: -8px 0;
    font-weight: 600;
    list-style: none;
    cursor: pointer;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary > :global(:last-child) {
    transition: rotate var(--dur-hover) var(--ease-out);
  }
  details[open] summary > :global(:last-child) {
    rotate: 180deg;
  }
  .preview h2,
  .preview p {
    margin: 0;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: break-word;
  }
  .preview h2 {
    line-height: 1.65;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .preview p {
    flex: none;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .parts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 18px 22px;
  }
  .part {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    border: 2px solid currentColor;
  }
  .button,
  .ring {
    width: 48px;
    height: 48px;
    border-radius: 14px;
  }
  .button {
    border-color: transparent;
  }
  .ring {
    border-color: transparent;
    outline: 3px solid currentColor;
    outline-offset: 1px;
  }
  .switch {
    width: 58px;
    height: 32px;
    border-radius: 999px;
    justify-items: end;
    padding: 4px;
  }
  .switch i {
    width: 20px;
    height: 20px;
    border-radius: 999px;
    background: currentColor;
  }
  .check {
    width: 28px;
    height: 28px;
    border-radius: 8px;
  }
  .input {
    width: 150px;
    height: 44px;
    border-radius: 12px;
    justify-items: start;
  }
  /* The caret of a focused field. */
  .input::before {
    content: "";
    width: 2px;
    height: 20px;
    margin-inline-start: 12px;
    background: currentColor;
  }
  .line {
    width: 220px;
    height: 60px;
    fill: none;
    stroke: currentColor;
    stroke-width: 3;
  }
  .answer {
    display: grid;
    gap: 8px;
  }
  details.card {
    display: block;
  }
  .card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .pair {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .side {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .swap {
    margin-top: 27px;
    flex: none;
  }
  /* One above the other, with the swap beside both. */
  @media (max-width: 480px) {
    .pair {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
    }
    .swap {
      grid-column: 2;
      grid-row: 1 / 3;
      margin: 0;
      rotate: 90deg;
    }
    .side:last-child {
      grid-column: 1;
      grid-row: 2;
    }
    .save .code {
      display: none;
    }
  }
  .use,
  .link {
    all: unset;
    cursor: pointer;
    font-size: var(--text-label);
    color: var(--muted);
    border-radius: 8px;
    min-height: 28px;
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .use:hover:not(:disabled),
  .link:hover {
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 4px;
  }
  .use:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .chip {
    display: inline-block;
    width: 16px;
    height: 16px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
    flex: none;
  }
  .blended {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .slider-row {
    display: grid;
    grid-template-columns: 84px 1fr 44px;
    align-items: center;
    gap: 10px;
  }
  .slider-row .val {
    text-align: end;
  }
  .save {
    justify-content: flex-start;
    height: auto;
    min-height: 42px;
    padding-block: 6px;
    white-space: normal;
    text-align: start;
  }
  /* A long name goes on below itself; the two colors and their codes keep their place at the end. */
  .save .to {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .save .code {
    flex: none;
    white-space: nowrap;
  }
  .two {
    display: inline-flex;
    flex: none;
  }
  .two i {
    width: 16px;
    height: 16px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .two i + i {
    margin-inline-start: -4px;
  }
  .ground {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: var(--text-label);
  }
  .use-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .title,
  .apca {
    margin: 0;
  }
  .title {
    font-size: var(--text-title);
    font-weight: 600;
  }
  .ways {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 8px;
  }
  .checks {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }
  .checks li {
    display: grid;
    grid-template-columns: 20px 1fr auto 52px;
    align-items: center;
    gap: 10px;
    min-height: 34px;
    border-top: 1px solid var(--line);
  }
  .checks li:first-child {
    border-top: 0;
  }
  .state {
    color: var(--accent-text);
    display: grid;
  }
  .fail .state,
  .fail .result {
    color: var(--danger);
  }
  .result {
    text-align: end;
  }
  .small {
    font-size: var(--text-label);
  }
</style>
