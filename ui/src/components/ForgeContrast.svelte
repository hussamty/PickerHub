<script lang="ts">
  // The pairs that matter, in both modes at once: a focused contrast matrix rather than every color
  // against every other. A cell opens its details right beneath its row, where the eye already is:
  // the pair as it looks, its WCAG ratio (which decides) and APCA value (advice), and up to three
  // repairs, each with what it changes, how visibly, what follows it, and what it would break. The
  // matrix can be narrowed to the pairs below target. Nothing is shown by color alone.
  //
  // Keys: the arrows, Home and End move between cells without opening them; Enter, Space or a click
  // opens a cell's details (and shows its mode in the preview), and again closes them.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { forge, refocus, reveal } from "../lib/forge.svelte";
  import {
    LEVEL_NAMES,
    MODES,
    MODE_NAMES,
    deltaWords,
    failingPairs,
    finding,
    gridMove,
    health,
    openFinding,
    pairIds,
    pairRoles,
    ratioText,
    roleName,
    safeRepairs,
  } from "../lib/forge";
  import type { ThemeDocument, ThemeFinding, ThemeSuggestion } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Choice from "./Choice.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  const pairs = $derived(pairIds(theme));
  const below = $derived(failingPairs(theme));
  const filtering = $derived(forge.failingOnly && below.length > 0);
  const shown = $derived(filtering ? below : pairs);
  const safe = $derived(safeRepairs(theme));
  const failing = $derived(health(theme).failing);
  /** The cell whose details are open. Narrowed to the pairs below target, a pair that has just been
   *  repaired leaves the list, and the next one below target opens in its place. */
  const open = $derived.by(() => {
    if (!forge.details) return null;
    const f = openFinding(theme, forge.mode, forge.pair);
    if (f && shown.includes(f.pair)) return f;
    return filtering ? openFinding(theme, forge.mode, "") : null;
  });
  let table: HTMLTableElement;
  /** The cell the keyboard last stood on: the one Tab comes back to. */
  let cursor = $state("");
  const at = (pair: string, mode: string) => `${pair}|${mode}`;
  const rove = $derived.by(() => {
    const cells = shown.flatMap((p) => MODES.map((m) => at(p, m)));
    if (cells.includes(cursor)) return cursor;
    if (open && cells.includes(at(open.pair, open.mode))) return at(open.pair, open.mode);
    return cells[0] ?? "";
  });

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
    const verdict = f.passes ? t("مناسب: {0}", t(LEVEL_NAMES[f.level])) : t("أقل من المطلوب {0}", ratioText(f.target));
    return t("{0}، {1}: {2}، {3}", pairName(f.pair), t(MODE_NAMES[f.mode]), ratioText(f.ratio), verdict);
  }
  /** The first repair that breaks no other pair: the one "Fix the safe ones" would apply. */
  const recommended = (f: ThemeFinding) => f.suggestions.findIndex((s) => !s.breaks.length);

  function activate(pair: string, mode: string) {
    cursor = at(pair, mode);
    if (open && open.pair === pair && open.mode === mode) forge.details = false;
    else {
      forge.inspect(pair, mode);
      reveal();
    }
  }
  function key(e: KeyboardEvent, row: number, col: number) {
    const to = gridMove(row, col, shown.length, MODES.length, e.key, getComputedStyle(table).direction === "rtl");
    if (!to) return;
    e.preventDefault();
    cursor = at(shown[to[0]], MODES[to[1]]);
    table.querySelector<HTMLElement>(`[data-cell="${to[0]}-${to[1]}"]`)?.focus();
  }
  const CELL = ".matrix .cell[tabindex='0']";
  async function apply(f: ThemeFinding, s: ThemeSuggestion) {
    if (await app.edit([{ op: "repairTheme", id: theme.id, mode: f.mode, pair: f.pair, hex: s.after }])) {
      app.toast("صُحّح {0}: {1}", s.after, [pairName(f.pair), ratioText(s.ratio)]);
      refocus(CELL);
    }
  }
  async function fixAll() {
    const id = theme.id;
    const before = health(theme).failing;
    if (!(await app.edit([{ op: "repairThemeAll", id, mode: null }]))) return;
    const now = app.ws?.themes?.find((d) => d.id === id);
    const left = now ? health(now).failing : before;
    if (!left) app.toast("صُحّح كل ما كان غير واضح ({0})", undefined, [before]);
    else app.toast("صُحّح {0}، وبقي {1} يحتاج إلى اختيارك", undefined, [Math.max(0, before - left), left]);
    refocus(CELL);
  }
  function close() {
    forge.details = false;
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
          <span>{t("{0}: {1} من {2} واضحة", t(MODE_NAMES[mode]), h.total - h.failing, h.total)}</span>
        </li>
      {/each}
    </ul>
    {#if failing}
      <button class="pill pill-accent" disabled={!safe.length} onclick={fixAll}><Icon name="wand" size={16} />{t("تصحيح تلقائي ({0})", safe.length)}</button>
      <p class="muted small">{t("يجعل الألوان غير الواضحة أفتح أو أغمق بالقدر اللازم، ولا يغيّر الألوان المقفلة. ويمكنك التراجع عنه.")}</p>
    {:else}
      <p class="ok small"><Icon name="circle-check" size={15} />{t("كل الألوان واضحة معاً في الفاتح والداكن.")}</p>
    {/if}
  </div>

  <div class="matrix-head">
    <h3 class="eyebrow" id="forge-matrix-title">{t("جدول التباين")}</h3>
    {#if below.length}
      <Choice
        options={[t("الكل ({0})", pairs.length), t("غير الواضحة ({0})", below.length)]}
        raw
        value={filtering ? 1 : 0}
        onchange={(i) => (forge.failingOnly = i === 1)}
        label="الألوان المعروضة"
      />
    {/if}
  </div>
  <table class="matrix" role="grid" aria-labelledby="forge-matrix-title" aria-describedby="forge-matrix-hint" bind:this={table}>
    <thead>
      <tr>
        <th scope="col">{t("اللونان")}</th>
        {#each MODES as mode}<th scope="col">{t(MODE_NAMES[mode])}</th>{/each}
      </tr>
    </thead>
    <tbody>
      {#each shown as pair, r (pair)}
        {@const kind = finding(theme, "light", pair)?.kind ?? "text"}
        {@const [fg, bg] = pairRoles(pair)}
        <tr class:open={open?.pair === pair}>
          <th scope="row">
            <span class="fg">{name(fg)}</span>
            <span class="muted bg">{t("على {0}", name(bg))} · <span class="code">{kind === "text" ? "4.5:1" : "3:1"}</span></span>
          </th>
          {#each MODES as mode, c}
            {@const f = finding(theme, mode, pair)}
            {@const current = open?.pair === pair && open?.mode === mode}
            <td aria-selected={current}>
              {#if f}
                <button
                  class="cell"
                  class:fail={!f.passes}
                  class:current
                  data-cell="{r}-{c}"
                  tabindex={rove === at(pair, mode) ? 0 : -1}
                  aria-label={cellLabel(f)}
                  aria-expanded={current}
                  aria-controls={current ? "forge-inspect" : undefined}
                  onclick={() => activate(pair, mode)}
                  onkeydown={(e) => key(e, r, c)}
                >
                  <span class="aa" style:background={hex(mode, f.background)} style:color={hex(mode, f.foreground)} aria-hidden="true" data-specimen>Aa</span>
                  <span class="code ratio">{ratioText(f.ratio).replace(":1", "")}</span>
                  <Icon name={f.passes ? "check" : "alert-triangle"} size={14} />
                </button>
              {/if}
            </td>
          {/each}
        </tr>
        {#if open && open.pair === pair}
          {@const f = open}
          <tr class="detail">
            <td colspan="3">
              <section class="inspect" id="forge-inspect" aria-labelledby="forge-inspect-title">
                <div class="inspect-head">
                  <h3 id="forge-inspect-title">{pairName(f.pair)} <span class="muted">· {t(MODE_NAMES[f.mode])}</span></h3>
                  <button class="round small" onclick={close} title={t("إغلاق التفاصيل")} aria-label={t("إغلاق التفاصيل")}><Icon name="x" size={15} /></button>
                </div>
                <div class="sample" style:background={hex(f.mode, f.background)} style:color={hex(f.mode, f.foreground)} aria-hidden="true" data-specimen>
                  {#if f.kind === "text"}
                    <span class="sample-big">Aa</span><span>{t("نص تجريبي بهذين اللونين")}</span>
                  {:else}
                    <span class="ring"></span><Icon name="circle-check" size={22} /><span>{t("حدود وأيقونات بهذين اللونين")}</span>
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
                    {#if f.passes}{t("مناسب: {0}", t(LEVEL_NAMES[f.level]))}
                    {:else}{t("أقل من المطلوب: يحتاج {0} على الأقل {1}.", ratioText(f.target), forKind(f.kind))}{#if f.level === "AA18"}{" "}{t("يكفي للنص الكبير فقط.")}{/if}{/if}
                  </span>
                </p>
                <p class="muted small">{t("النتيجة بحسب معيار WCAG، ومقياس APCA للاسترشاد فقط.")}</p>

                {#if !f.passes}
                  {#if f.suggestions.length}
                    {@const best = recommended(f)}
                    <h4 class="eyebrow">{t("تصحيحات مقترحة")}</h4>
                    <ol class="fixes">
                      {#each f.suggestions as s, i (s.role + s.after)}
                        <li class="fix" class:best={i === best}>
                          <div class="fix-head">
                            <strong>{t(s.lighter ? "تفتيح {0}" : "تغميق {0}", name(s.role))}</strong>
                            {#if i === best}<span class="tag"><Icon name="check" size={12} />{t("الأنسب")}</span>{/if}
                          </div>
                          <p class="muted small">{t(deltaWords(s.delta))} · ΔE <span class="code">{s.delta.toFixed(3)}</span></p>
                          <div class="change">
                            <span class="swatch" style:background={s.before}></span><span class="code">{s.before}</span>
                            <span class="sr">{t("إلى")}</span><Icon name="arrow-narrow-right" size={16} class="flip-rtl" />
                            <span class="swatch" style:background={s.after}></span><span class="code">{s.after}</span>
                          </div>
                          <div class="result">
                            <span class="after" style:background={after(f, s, f.background)} style:color={after(f, s, f.foreground)} aria-hidden="true" data-specimen>Aa</span>
                            <span class="code">{ratioText(s.ratio)}</span>
                            <span class="muted code">Lc {Math.abs(s.apca).toFixed(0)}</span>
                            <button class="pill apply" class:pill-accent={i === best} onclick={() => apply(f, s)}>{t("تطبيق")}</button>
                          </div>
                          {#each s.follows as x}
                            <p class="muted small note"><Icon name="info-circle" size={13} />{t("ويتبعه {0} من {1} إلى {2}.", name(x.role), x.before, x.after)}</p>
                          {/each}
                          {#if s.breaks.length}
                            <p class="warn small note"><Icon name="alert-triangle" size={13} />{t("لكنه يجعل {0} أقل من المطلوب.", s.breaks.map(pairName).join(t("، ")))}</p>
                          {/if}
                        </li>
                      {/each}
                    </ol>
                  {:else}
                    {@const locked = theme.modes[f.mode]?.[f.foreground]?.locked && theme.modes[f.mode]?.[f.background]?.locked}
                    <p class="muted small">
                      {locked
                        ? t("اللونان مقفلان. افتح قفل أحدهما لتظهر التصحيحات.")
                        : t("لا يكفي تفتيح اللونين أو تغميقهما. اختر لأحدهما لوناً آخر.")}
                    </p>
                    <button class="pill" onclick={() => openRole(f.foreground)}><Icon name="palette" size={15} />{t("فتح {0} في «الألوان»", name(f.foreground))}</button>
                  {/if}
                {/if}
              </section>
            </td>
          </tr>
        {/if}
      {/each}
    </tbody>
  </table>
  <p class="muted small" id="forge-matrix-hint">{t("الأسهم تتنقل بين الخلايا، وEnter أو النقر يفتح تفاصيل الخلية تحت صفها.")}</p>
</div>

<style>
  .contrast {
    display: grid;
    gap: 18px;
  }
  .summary {
    display: grid;
    gap: 12px;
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
  .matrix-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding-top: 18px;
    border-top: 1px solid var(--line);
  }
  .matrix {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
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
    padding: 5px 8px;
    vertical-align: middle;
  }
  .fg {
    display: block;
    font-weight: 600;
    line-height: 1.35;
  }
  .bg {
    display: block;
    font-size: var(--text-caption);
    line-height: 1.35;
  }
  td {
    padding: 3px 2px;
    width: 26%;
  }
  .cell {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    grid-template-columns: 30px 1fr auto;
    align-items: center;
    gap: 6px;
    min-height: 46px;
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
    border: 2px solid var(--ink);
    padding-inline: 2px 7px;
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
  /* The open pair's row and its details read as one piece. */
  tr.open th,
  tr.open td {
    background: var(--tint);
  }
  tr.open th {
    border-start-start-radius: 12px;
  }
  tr.open td:last-child {
    border-start-end-radius: 12px;
    padding-inline-end: 6px;
  }
  .detail td {
    width: auto;
    padding: 0;
    background: var(--tint);
    border-end-start-radius: 12px;
    border-end-end-radius: 12px;
  }
  .inspect {
    display: grid;
    gap: 10px;
    padding: 16px 20px 20px;
  }
  .inspect-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .inspect h3 {
    font-size: var(--text-body);
    font-weight: 600;
  }
  .round.small {
    flex: none;
    width: var(--control-height-small);
    height: var(--control-height-small);
  }
  .sample {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 80px;
    padding: 10px 14px;
    border-radius: var(--radius-control);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .sample-big {
    font-size: 32px;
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
    gap: 8px;
  }
  .fix {
    display: grid;
    gap: 6px;
    padding: 16px;
    border-radius: var(--radius-control);
    border: 1px solid var(--glass-control-line);
    background: var(--glass-control-fill);
  }
  .fix.best {
    border-width: 2px;
    padding: 15px;
  }
  .fix-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 8px;
    border-radius: 999px;
    background: var(--color-brand);
    color: var(--color-brand-ink);
    font-size: var(--text-caption);
    font-weight: 600;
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
  .result {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    font-size: var(--text-label);
  }
  .after {
    display: grid;
    place-items: center;
    width: 40px;
    height: 32px;
    border-radius: 8px;
    font-size: 16px;
    font-weight: 700;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .apply {
    margin-inline-start: auto;
    min-height: var(--control-height-small);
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
  .fixes { grid-template-columns: repeat(auto-fit, minmax(min(100%, 264px), 1fr)); gap: 12px; }
  .fix { align-content: start; gap: 10px; }
  .matrix-head h3 { color: var(--ink); font-size: var(--text-title); font-weight: 600; }
  @container (min-width: 640px) {
    .summary { grid-template-columns: 1fr auto; align-items: center; }
    .modes { display: flex; gap: 22px; }
    .summary p { grid-column: 1 / -1; }
    .inspect { grid-template-columns: 1fr 1fr; gap: 14px 24px; }
    .inspect > :not(.sample, .measures) { grid-column: 1 / -1; }
    .measures { align-items: center; }
    .cell { padding-inline: 12px; gap: 18px; font-size: var(--text-body); }
    .cell.current { padding-inline: 11px; }
  }
</style>
