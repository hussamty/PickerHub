<script lang="ts">
  // Every change to the theme, newest first: what changed, from what to what, why (for a repair,
  // the pair and its ratio before and after), what moved with it, and a way to take back that one
  // change on its own. The library's undo (Ctrl+Z) still steps back through everything in order.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { refocus } from "../lib/forge.svelte";
  import { CHANGE_NAMES, MODE_NAMES, pairRoles, ratioText, revertible, roleName } from "../lib/forge";
  import type { ThemeChange, ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  const changes = $derived([...theme.changes].reverse());
  const ICONS: Record<string, string> = { repair: "wand", edit: "pencil", assign: "palette", reset: "restore", revert: "arrow-back-up" };
  const name = (role: string) => t(roleName(role));
  function pairName(pair: string) {
    const [fg, bg] = pairRoles(pair);
    return t("{0} على {1}", name(fg), name(bg));
  }
  const time = (iso: string) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleString(app.language === "ar" ? "ar" : "en", { dateStyle: "medium", timeStyle: "short" });
  };
  /** A change across every mode names image colors (by id); one in a single mode names colors. */
  function value(c: ThemeChange, v: string): { hex: string; label: string } {
    if (c.mode) return { hex: v, label: v };
    const p = theme.primitives.find((x) => x.id === v);
    return p ? { hex: p.hex, label: p.hex } : { hex: "", label: t("اختيار القاعدة") };
  }
  function followers(c: ThemeChange) {
    return [...new Set(c.follows.map((f) => `${name(f.role)} (${t(MODE_NAMES[f.mode] ?? f.mode)})`))].join(t("، "));
  }
  const reverted = (c: ThemeChange) => theme.changes.find((x) => x.id === c.reverts);
  async function revert(c: ThemeChange) {
    if (await app.edit([{ op: "revertThemeChange", id: theme.id, change: c.id }])) {
      app.toast("تُراجع عن {0}: {1}", undefined, [t(CHANGE_NAMES[c.kind]), name(c.role)]);
      // The button gives way to "Reverted"; focus goes to the revert, now first in the log.
      refocus(".log .entry");
    }
  }
</script>

{#if !changes.length}
  <div class="empty">
    <Icon name="history" size={22} />
    <p>{t("لا تغييرات بعد.")}</p>
    <p class="muted small">{t("تظهر هنا الإصلاحات والتعديلات، ولكل منها زر للتراجع عنه وحده.")}</p>
  </div>
{:else}
  <p class="muted small">{t("الأحدث أولاً. يمكنك التراجع عن أي تغيير وحده، وCtrl+Z يتراجع عن آخر تعديل في المكتبة كلها.")}</p>
  <ol class="log">
    {#each changes as c (c.id)}
      {@const from = value(c, c.before)}
      {@const to = value(c, c.after)}
      <li class="entry" class:done={c.reverted} tabindex="-1">
        <div class="title">
          <Icon name={ICONS[c.kind] ?? "history"} size={15} class={c.kind === "revert" ? "flip-rtl" : ""} />
          <strong>{t(CHANGE_NAMES[c.kind] ?? c.kind)}</strong>
          <span>{name(c.role)}</span>
          <span class="muted">· {c.mode ? t(MODE_NAMES[c.mode] ?? c.mode) : t("الوضعان")}</span>
        </div>
        <div class="values">
          {#if from.hex}<span class="swatch" style:background={from.hex}></span>{/if}<span class="code">{from.label}</span>
          <span class="sr">{t("إلى")}</span><Icon name="arrow-narrow-right" size={15} class="flip-rtl" />
          {#if to.hex}<span class="swatch" style:background={to.hex}></span>{/if}<span class="code">{to.label}</span>
        </div>
        {#if c.kind === "repair" && c.pair}
          <p class="muted small">{t("{0}: من {1} إلى {2}", pairName(c.pair), ratioText(c.ratioBefore), ratioText(c.ratioAfter))}</p>
        {/if}
        {#if c.kind === "revert" && reverted(c)}
          {@const original = reverted(c)!}
          <p class="muted small">{t("تراجع عن: {0}", t(CHANGE_NAMES[original.kind] ?? original.kind))}</p>
        {/if}
        {#if c.follows.length}
          <p class="muted small">{t("وتغيّر معه: {0}", followers(c))}</p>
        {/if}
        <div class="foot">
          <time class="muted small" datetime={c.at}>{time(c.at)}</time>
          {#if c.reverted}
            <span class="tag"><Icon name="check" size={12} />{t("تُراجع عنه")}</span>
          {:else if revertible(c)}
            <button class="pill small-pill" onclick={() => revert(c)}><Icon name="arrow-back-up" size={14} class="flip-rtl" />{t("تراجع عن هذا")}</button>
          {/if}
        </div>
      </li>
    {/each}
  </ol>
{/if}

<style>
  .empty {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 6px;
    padding: 64px 24px;
    color: var(--muted);
  }
  .empty p:first-of-type {
    color: var(--ink);
    font-size: var(--text-title);
    font-weight: 600;
  }
  p {
    margin: 0;
  }
  .small {
    font-size: var(--text-label);
    line-height: 1.6;
  }
  .log {
    margin-top: 18px;
    list-style: none;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  .entry {
    display: grid;
    gap: 6px;
    padding: 18px 8px;
    border-top: 1px solid var(--line);
  }
  /* A change taken back says so with its tag and a stroke through its values; its words keep their
     full contrast. */
  .entry.done {
    border-style: dashed;
  }
  .entry.done .values .code {
    text-decoration: line-through;
  }
  .entry.done .swatch {
    opacity: 0.5;
  }
  .title {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    font-size: var(--text-label);
  }
  .title strong {
    font-size: var(--text-lead);
    font-weight: 600;
  }
  .values {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    font-size: var(--text-label);
  }
  .swatch {
    width: 32px;
    height: 32px;
    border-radius: 5px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .small-pill {
    min-height: var(--control-height-small);
    padding-inline: 12px;
  }
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--glass-control-line);
    font-size: var(--text-caption);
    font-weight: 500;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  @container (min-width: 695px) {
    .entry { grid-template-columns: 1fr auto; gap: 12px; }
    .entry p, .entry .values { grid-column: 1; }
    .foot { grid-column: 2; grid-row: 1 / 3; flex-direction: column; align-items: end; }
  }
</style>
