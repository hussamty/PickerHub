<script lang="ts">
  // The pairs that matter, in both modes at once: a focused contrast matrix rather than every color
  // against every other. A cell opens the repair inspector beneath: the pair as it looks, its WCAG
  // ratio (which decides) and APCA value (advice), and up to three repairs, each with what it
  // changes, how visibly, what follows it, and what it would break. Nothing is shown by color alone.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { forge, refocus } from "../lib/forge.svelte";
  import {
    LEVEL_NAMES,
    MODES,
    MODE_NAMES,
    deltaWords,
    finding,
    findingsIn,
    gridMove,
    health,
    pairIds,
    pairRoles,
    ratioText,
    roleName,
    safeRepairs,
  } from "../lib/forge";
  import type { ThemeDocument, ThemeFinding, ThemeSuggestion } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  const pairs = $derived(pairIds(theme));
  const selected = $derived(
    finding(theme, forge.mode, forge.pair) ?? findingsIn(theme, forge.mode).find((f) => !f.passes) ?? findingsIn(theme, forge.mode)[0],
  );
  const safe = $derived(safeRepairs(theme));
  const failing = $derived(health(theme).failing);
  let table: HTMLTableElement;

  const name = (role: string) => t(roleName(role));
  function pairName(pair: string) {
    const [fg, bg] = pairRoles(pair);
    return t("{0} على {1}", name(fg), name(bg));
  }
  const hex = (mode: string, role: string) => theme.modes[mode]?.[role]?.hex ?? "transparent";
  /** A role's color once a repair is applied: the moved role, an ink that follows it, or as now. */
  function after(f: ThemeFinding, s: ThemeSuggestion, role: string) {
    if (role === s.role) return s.after;
    return s.follows.find((x) => x.role === role && x.mode === f.mode)?.after ?? hex(f.mode, role);
  }
  const forKind = (kind: string) => (kind === "text" ? t("للنص") : t("للرسوم والعناصر"));
  function cellLabel(f: ThemeFinding) {
    const verdict = f.passes ? t("ناجح: {0}", t(LEVEL_NAMES[f.level])) : t("أقل من المطلوب {0}", ratioText(f.target));
    return t("{0}، {1}: {2}، {3}", pairName(f.pair), t(MODE_NAMES[f.mode]), ratioText(f.ratio), verdict);
  }

  function select(pair: string, mode: string) {
    forge.pair = pair;
    forge.mode = mode === "dark" ? "dark" : "light";
  }
  function key(e: KeyboardEvent, row: number, col: number) {
    const to = gridMove(row, col, pairs.length, MODES.length, e.key, getComputedStyle(table).direction === "rtl");
    if (!to) return;
    e.preventDefault();
    select(pairs[to[0]], MODES[to[1]]);
    table.querySelector<HTMLElement>(`[data-cell="${to[0]}-${to[1]}"]`)?.focus();
  }
  const CELL = ".matrix .cell[tabindex='0']";
  async function apply(f: ThemeFinding, s: ThemeSuggestion) {
    if (await app.edit([{ op: "repairTheme", id: theme.id, mode: f.mode, pair: f.pair, hex: s.after }])) {
      app.toast("أُصلح {0}: {1}", s.after, [pairName(f.pair), ratioText(s.ratio)]);
      refocus(CELL);
    }
  }
  async function fixAll() {
    const id = theme.id;
    const before = health(theme).failing;
    if (!(await app.edit([{ op: "repairThemeAll", id, mode: null }]))) return;
    const now = app.ws?.themes?.find((d) => d.id === id);
    const left = now ? health(now).failing : before;
    if (!left) app.toast("أُصلحت كل الأزواج ({0})", undefined, [before]);
    else app.toast("أُصلح {0}، وبقي {1} يحتاج إلى قرارك", undefined, [Math.max(0, before - left), left]);
    refocus(CELL);
  }
  function openRole(role: string) {
    forge.role = role;
    forge.panel = 0;
    refocus(`[data-role="${role}"]`);
  }
</script>

<div class="contrast">
  <div class="summary">
    <ul class="modes">
      {#each MODES as mode}
        {@const h = health(theme, mode)}
        <li class:fail={h.failing > 0}>
          <Icon name={h.failing ? "alert-triangle" : "circle-check"} size={15} />
          <span>{t("{0}: {1} من {2} ناجحة", t(MODE_NAMES[mode]), h.total - h.failing, h.total)}</span>
        </li>
      {/each}
    </ul>
    {#if failing}
      <button class="pill pill-accent" disabled={!safe.length} onclick={fixAll}><Icon name="wand" size={16} />{t("إصلاح الآمن منها ({0})", safe.length)}</button>
      <p class="muted small">{t("يطبّق أفضل إصلاح لكل زوج إن لم يُفسد زوجاً آخر، ولا يمس الألوان المقفلة. ويمكن التراجع عنه.")}</p>
    {:else}
      <p class="ok small"><Icon name="circle-check" size={15} />{t("كل الأزواج تحقق التباين في الوضعين.")}</p>
    {/if}
  </div>

  <h3 class="eyebrow" id="forge-matrix-title">{t("مصفوفة التباين")}</h3>
  <table class="matrix" role="grid" aria-labelledby="forge-matrix-title" aria-describedby="forge-matrix-hint" bind:this={table}>
    <thead>
      <tr>
        <th scope="col">{t("الزوج")}</th>
        {#each MODES as mode}<th scope="col">{t(MODE_NAMES[mode])}</th>{/each}
      </tr>
    </thead>
    <tbody>
      {#each pairs as pair, r (pair)}
        {@const kind = finding(theme, "light", pair)?.kind ?? "text"}
        <tr>
          <th scope="row">
            <span class="pair-name">{pairName(pair)}</span>
            <span class="muted kind">{kind === "text" ? t("نص · 4.5:1") : t("رسوم · 3:1")}</span>
          </th>
          {#each MODES as mode, c}
            {@const f = finding(theme, mode, pair)}
            {@const current = selected?.pair === pair && selected?.mode === mode}
            <td aria-selected={current}>
              {#if f}
                <button
                  class="cell"
                  class:fail={!f.passes}
                  class:current
                  data-cell="{r}-{c}"
                  tabindex={current ? 0 : -1}
                  aria-label={cellLabel(f)}
                  onclick={() => select(pair, mode)}
                  onkeydown={(e) => key(e, r, c)}
                >
                  <span class="aa" style:background={hex(mode, f.background)} style:color={hex(mode, f.foreground)}>Aa</span>
                  <span class="code ratio">{ratioText(f.ratio).replace(":1", "")}</span>
                  <Icon name={f.passes ? "check" : "alert-triangle"} size={13} />
                </button>
              {/if}
            </td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
  <p class="muted small" id="forge-matrix-hint">{t("الأسهم تتنقل بين الخلايا، والخلية تفتح تفاصيلها أدناه.")}</p>

  {#if selected}
    {@const f = selected}
    <section class="inspect" aria-labelledby="forge-inspect-title" aria-live="polite">
      <h3 id="forge-inspect-title">{pairName(f.pair)} <span class="muted">· {t(MODE_NAMES[f.mode])}</span></h3>
      <div class="sample" style:background={hex(f.mode, f.background)} style:color={hex(f.mode, f.foreground)}>
        {#if f.kind === "text"}
          <span class="sample-big">Aa</span><span>{t("نص تجريبي بهذين اللونين")}</span>
        {:else}
          <span class="ring" aria-hidden="true"></span><Icon name="circle-check" size={22} /><span>{t("حدود وأيقونات بهذين اللونين")}</span>
        {/if}
      </div>
      <dl class="measures">
        <div>
          <dt class="muted">{t("نسبة WCAG")}</dt>
          <dd><span class="code value">{ratioText(f.ratio)}</span><span class="muted small">{t("المطلوب {0}", ratioText(f.target))}</span></dd>
        </div>
        <div>
          <dt class="muted">APCA</dt>
          <dd><span class="code value">Lc {Math.abs(f.apca).toFixed(0)}</span><span class="muted small">{t("يُنصح بـ {0} أو أكثر", f.apcaTarget)}</span></dd>
        </div>
      </dl>
      <p class="verdict" class:fail={!f.passes}>
        <Icon name={f.passes ? "circle-check" : "alert-triangle"} size={16} />
        <span>
          {#if f.passes}{t("ناجح: {0}", t(LEVEL_NAMES[f.level]))}
          {:else}{t("أقل من المطلوب: يحتاج {0} على الأقل {1}.", ratioText(f.target), forKind(f.kind))}{#if f.level === "AA18"}{" "}{t("يكفي للنص الكبير فقط.")}{/if}{/if}
        </span>
      </p>
      <p class="muted small">{t("WCAG يقرر النجاح، وAPCA نصيحة إضافية لسهولة القراءة.")}</p>

      {#if !f.passes}
        {#if f.suggestions.length}
          <h4 class="eyebrow">{t("إصلاحات مقترحة")}</h4>
          <ol class="fixes">
            {#each f.suggestions as s, i (s.role + s.after)}
              <li class="fix">
                <div class="fix-head">
                  <strong>{t(s.lighter ? "تفتيح {0}" : "تغميق {0}", name(s.role))}</strong>
                  <span class="muted small">{t(deltaWords(s.delta))} · ΔE <span class="code">{s.delta.toFixed(3)}</span></span>
                </div>
                <div class="change">
                  <span class="swatch" style:background={s.before}></span><span class="code">{s.before}</span>
                  <span class="sr">{t("إلى")}</span><Icon name="arrow-narrow-right" size={16} class="flip-rtl" />
                  <span class="swatch" style:background={s.after}></span><span class="code">{s.after}</span>
                </div>
                <div class="after" style:background={after(f, s, f.background)} style:color={after(f, s, f.foreground)}>
                  <span class="sample-small">Aa</span>
                  <span class="code">{ratioText(s.ratio)}</span>
                  <span class="code apca">Lc {Math.abs(s.apca).toFixed(0)}</span>
                </div>
                {#each s.follows as x}
                  <p class="muted small note"><Icon name="info-circle" size={13} />{t("ويتبعه {0} من {1} إلى {2}.", name(x.role), x.before, x.after)}</p>
                {/each}
                {#if s.breaks.length}
                  <p class="warn small note"><Icon name="alert-triangle" size={13} />{t("لكنه يجعل {0} أقل من المطلوب.", s.breaks.map(pairName).join(t("، ")))}</p>
                {/if}
                <button class="pill" class:pill-accent={i === 0 && !s.breaks.length} onclick={() => apply(f, s)}>{t("تطبيق")}</button>
              </li>
            {/each}
          </ol>
        {:else}
          {@const locked = theme.modes[f.mode]?.[f.foreground]?.locked && theme.modes[f.mode]?.[f.background]?.locked}
          <p class="muted small">
            {locked
              ? t("اللونان مقفلان. افتح قفل أحدهما لتظهر الإصلاحات.")
              : t("لا إضاءة لهذين اللونين بدرجتهما تبلغ المطلوب. اختر لأحدهما لوناً آخر.")}
          </p>
          <button class="pill" onclick={() => openRole(f.foreground)}><Icon name="palette" size={15} />{t("فتح {0} في الأدوار", name(f.foreground))}</button>
        {/if}
      {/if}
    </section>
  {/if}
</div>

<style>
  .contrast {
    display: grid;
    gap: 12px;
  }
  .summary {
    display: grid;
    gap: 8px;
    justify-items: start;
  }
  .modes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 4px;
    font-size: var(--text-label);
  }
  .modes li {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .modes li.fail :global(.icon),
  .verdict.fail :global(.icon),
  .warn,
  .cell.fail :global(.icon) {
    color: var(--danger);
  }
  p {
    margin: 0;
  }
  .small {
    font-size: var(--text-label);
    line-height: 1.6;
  }
  .ok {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  h3,
  h4 {
    margin: 0;
  }
  .matrix {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0 3px;
    font-size: var(--text-label);
  }
  thead th {
    font-weight: 500;
    color: var(--muted);
    text-align: start;
    padding: 0 6px 2px;
  }
  tbody th {
    font-weight: 400;
    text-align: start;
    padding: 2px 6px;
  }
  .pair-name {
    display: block;
    font-weight: 500;
  }
  .kind {
    font-size: var(--text-caption);
  }
  td {
    padding: 0 2px;
    width: 92px;
  }
  .cell {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    grid-template-columns: 30px 1fr auto;
    align-items: center;
    gap: 6px;
    min-height: 36px;
    padding-block: 3px;
    padding-inline: 3px 8px;
    border-radius: 10px;
    border: 1px solid transparent;
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .cell:hover {
      background: var(--tint);
    }
  }
  .cell.current {
    background: var(--tint-strong);
    border-color: var(--ink);
  }
  .cell.fail {
    border-style: dashed;
    border-color: var(--danger);
  }
  .cell.fail.current {
    border-style: solid;
  }
  .aa {
    display: grid;
    place-items: center;
    height: 28px;
    border-radius: 7px;
    font-weight: 700;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .ratio {
    font-size: var(--text-label);
  }
  .inspect {
    display: grid;
    gap: 10px;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  .inspect h3 {
    font-size: var(--text-title);
    font-weight: 600;
  }
  .sample {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 64px;
    padding: 12px 16px;
    border-radius: var(--radius-card);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .sample-big {
    font-size: 26px;
    font-weight: 700;
  }
  .ring {
    width: 28px;
    height: 28px;
    border-radius: 999px;
    border: 3px solid currentColor;
  }
  .measures {
    margin: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .measures div {
    display: grid;
    gap: 2px;
  }
  dt {
    font-size: var(--text-caption);
  }
  dd {
    margin: 0;
    display: grid;
  }
  .value {
    font-size: var(--text-title);
    font-weight: 600;
  }
  .verdict {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-weight: 500;
  }
  .verdict :global(.icon) {
    margin-top: 2px;
  }
  .fixes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 10px;
  }
  .fix {
    display: grid;
    gap: 8px;
    justify-items: start;
    padding: 12px;
    border-radius: var(--radius-card);
    border: 1px solid var(--line);
    background: var(--tint);
  }
  .fix-head {
    display: grid;
    gap: 2px;
  }
  .change {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    font-size: var(--text-label);
  }
  .swatch {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .after {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px;
    border-radius: 10px;
    box-shadow: inset 0 0 0 1px var(--line);
    font-size: var(--text-label);
  }
  .sample-small {
    font-size: 18px;
    font-weight: 700;
  }
  .note {
    display: flex;
    align-items: flex-start;
    gap: 6px;
  }
  .note :global(.icon) {
    margin-top: 4px;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
