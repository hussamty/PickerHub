<script lang="ts">
  import { onMount } from "svelte";
  // Every role in the mode on show: its color, where that color came from and why, and what can be
  // done with it: type another color, point it at another of the image's colors, lock it, or put the
  // rule's color back. One role is open at a time; Up and Down move between roles. The role under
  // the pointer or keyboard is ringed in the preview wherever it is used.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { forge, refocus, reveal } from "../lib/forge.svelte";
  import {
    ASSIGNABLE,
    MODES,
    MODE_NAMES,
    ORIGIN_NAMES,
    ORIGIN_TEXT,
    ROLE_GROUPS,
    ROLE_USES,
    RULE_TEXT,
    fromPalette,
    nextIndex,
    ofSource,
    pairRoles,
    pairsOf,
    ratioText,
    roleName,
    kebab,
    shareText,
  } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import ColorField from "./ColorField.svelte";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";
  import ForgeSpecimen from "./ForgeSpecimen.svelte";
  import Toggle from "./Toggle.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  const mode = $derived(forge.mode);
  const roles = $derived(theme.modes[mode] ?? {});
  const order: string[] = ROLE_GROUPS.flatMap((g) => [...g.roles]);
  const token = $derived(roles[forge.role]);
  // Marked on the color that sits on top in a failing pair (text on its page, an ink on its button):
  // that is the one a repair moves first, and marking the page under every failing pair would mark
  // almost everything.
  const failing = $derived(new Set(theme.findings.filter((f) => f.mode === mode && !f.passes).map((f) => f.foreground)));
  const primitive = (id: string) => theme.primitives.find((p) => p.id === id);
  let list: HTMLElement;
  let editor = $state<HTMLElement>();
  // Leaving the roles takes their ring off the preview.
  $effect(() => () => { forge.spot = ""; forge.editing = false; });

  // Reveal the initial selection without moving the whole window or changing focus.
  onMount(() => {
    if (app.compact) return;
    const current = list.querySelector<HTMLElement>('[aria-pressed="true"]');
    if (!current) return;
    const bounds = list.getBoundingClientRect();
    const row = current.getBoundingClientRect();
    if (row.bottom > bounds.bottom - 12) {
      const group = current.closest("section")!.getBoundingClientRect();
      list.scrollTop += (row.bottom - group.top < bounds.height - 24 ? group.top : row.top) - bounds.top - 12;
    }
  });

  function open(role: string) {
    forge.role = role;
    if (app.compact) forge.editing = true;
    else editor?.scrollTo(0, 0);
  }
  function key(e: KeyboardEvent, role: string) {
    const next = nextIndex(order.indexOf(role), order.length, e.key);
    if (next === null) return;
    e.preventDefault();
    list.querySelector<HTMLElement>(`[data-role="${order[next]}"]`)?.focus();
  }
  function spot(role: string) {
    forge.spot = role;
  }
  function unspot(role: string) {
    if (forge.spot === role) forge.spot = "";
  }
  const name = (role: string) => t(roleName(role));
  const share = (p: ThemeDocument["primitives"][number]) => (fromPalette(theme) ? p.hex : `${p.hex} · ${shareText(p.percent)}%`);
  const where = () => t(MODE_NAMES[mode]);
  function pairName(pair: string) {
    const [fg, bg] = pairRoles(pair);
    return t("{0} على {1}", name(fg), name(bg));
  }

  async function setHex(hex: string) {
    const role = forge.role;
    if (!token || hex === token.hex) return;
    if (await app.edit([{ op: "setThemeRole", id: theme.id, mode, role, hex }])) app.toast("عُدّل {0} ({1})", hex, [name(role), where()]);
  }
  async function assign(role: string, primitive: string) {
    if ((theme.assignments[role] ?? "") === primitive) return;
    if (await app.edit([{ op: "assignThemeRole", id: theme.id, role, primitive }]))
      app.toast(!primitive ? "عاد {0} إلى اللون التلقائي، في الفاتح والداكن" : fromPalette(theme) ? "أصبح {0} من لون لوحتك، في الفاتح والداكن" : "أصبح {0} من لون صورتك، في الفاتح والداكن", undefined, [name(role)]);
  }
  async function lock(value: boolean) {
    const role = forge.role;
    if (await app.edit([{ op: "lockThemeRole", id: theme.id, mode, role, value }]))
      app.toast(value ? "قُفل {0} ({1})" : "فُتح قفل {0} ({1})", undefined, [name(role), where()]);
  }
  async function reset() {
    const role = forge.role;
    if (await app.edit([{ op: "resetThemeRole", id: theme.id, mode, role }])) {
      app.toast("عاد {0} إلى اللون المقترح", undefined, [name(role)]);
      // The button goes once the color is the rule's again; focus stays in this role's editor.
      refocus(`#role-${role} .hex-field input`);
    }
  }
  /** The modes a role is locked in. Pointing it at another image color changes every mode, so a
   *  lock in either one holds it. */
  const lockedIn = (role: string) => MODES.filter((m) => theme.modes[m]?.[role]?.locked);
  /** Arrow keys, Home and End move along the image's colors; Enter or Space chooses one. */
  function sources(e: KeyboardEvent) {
    const group = (e.currentTarget as HTMLElement).parentElement!;
    const buttons = [...group.querySelectorAll<HTMLElement>("button")];
    const next = nextIndex(buttons.indexOf(e.currentTarget as HTMLElement), buttons.length, e.key, {
      rtl: getComputedStyle(group).direction === "rtl",
      across: true,
    });
    if (next === null) return;
    e.preventDefault();
    buttons[next]?.focus();
  }
  /** A pair opens in the contrast matrix, in this mode, with its details beneath it. */
  async function showPair(pair: string) {
    forge.failingOnly = false;
    forge.inspect(pair, mode);
    forge.panel = 1;
    await refocus(".matrix .cell[tabindex='0']");
    await reveal();
  }
</script>

{#snippet variable(role: string)}
  <button class="token-name code" onclick={() => app.copy("--color-" + kebab(role), true)} aria-label={t("نسخ اسم متغير CSS") + " --color-" + kebab(role)} title={t("نسخ اسم متغير CSS")}>
    --color-{kebab(role)} <Icon name="copy" size={14} />
  </button>
{/snippet}
{#snippet detail()}
  {#if token}
    {@const role = forge.role}
    <div class="editor" id="role-{role}">
      {#if !app.compact}<header><h3>{name(role)}</h3>{@render variable(role)}</header>{/if}
      <div class="controls">
        <div class="hex-field">
          <span class="eyebrow">{t("اللون ({0})", where())}</span>
          <ColorField hex={token.hex} label={t("اللون ({0})", where())} raw behind={roles.background?.hex} disabled={token.locked} onchange={setHex} />
        </div>
        <div class="actions">
          <button class="round" aria-label={t("نسخ رمز اللون")} title={t("نسخ رمز اللون")} onclick={() => app.copy(token.hex, true)}><Icon name="copy" size={16} /></button>
          <button class="pill" disabled={token.locked || !app.ws} onclick={() => setHex(app.ws!.color)} title={t("اللون الحالي: {0}", app.ws?.color ?? "")}>
            <span class="chip small" style:background={app.ws?.color}></span>{t("استخدام اللون الحالي هنا")}
          </button>
          {#if token.hex !== token.generated || token.origin === "edited" || token.origin === "repaired"}
            <button class="pill" disabled={token.locked} onclick={reset}><Icon name="restore" size={15} />{t("اللون المقترح")} <span class="code">{token.generated}</span></button>
          {/if}
        </div>
      </div>
      <div class="example"><ForgeSpecimen {roles} {mode} spot={forge.spot} /></div>
      {#if token.locked}<p class="muted small" id="locked-{role}">{t("افتح القفل لتعديل اللون.")}</p>{/if}
      {#if ASSIGNABLE.includes(role)}
        {@const chosen = theme.assignments[role] ?? ""}
        {@const held = lockedIn(role)}
        <div class="sources-block">
          <span class="eyebrow" id="sources-{role}">{ofSource(theme, t("اللون المأخوذ من صورتك، في الفاتح والداكن"))}</span>
          <div class="sources" role="toolbar" aria-labelledby="sources-{role}" aria-describedby={held.length ? `sources-held-${role}` : undefined}>
            <button class="auto" aria-pressed={!chosen} tabindex={chosen ? -1 : 0} disabled={held.length > 0} onclick={() => assign(role, "")} onkeydown={sources}>{t("تلقائي")}</button>
            {#each theme.primitives as p (p.id)}
              <button class="source on-swatch" aria-pressed={chosen === p.id} tabindex={chosen === p.id ? 0 : -1} disabled={held.length > 0} style:background={p.hex} title={share(p)} aria-label={fromPalette(theme) ? p.hex : t("{0}، {1}٪ من الصورة", p.hex, shareText(p.percent))} onclick={() => assign(role, p.id)} onkeydown={sources}>
                {#if chosen === p.id}<span class="tick"><Icon name="check" size={12} /></span>{/if}
              </button>
            {/each}
          </div>
          {#if held.length}
            <p class="muted small held" id="sources-held-{role}">
              <Icon name="lock" size={13} />
              <span>{held.length === MODES.length ? t("مقفل في الفاتح والداكن. افتح القفل لتغيير اللون.") : t("مقفل ({0}). افتح القفل لتغيير اللون.", t(MODE_NAMES[held[0]]))}</span>
            </p>
          {/if}
        </div>
      {/if}

      <Toggle label="قفل هذا اللون" hint="لن يغيّره التصحيح ولا إعادة الإنشاء." checked={token.locked} onchange={lock} />

      <div class="why">
        <p><Icon name="info-circle" size={15} /><span>{ofSource(theme, t(RULE_TEXT[token.rule] ?? "اختاره التطبيق."))}</span></p>
        <p class="muted"><strong>{ofSource(theme, t(ORIGIN_NAMES[token.origin]))}:</strong> {ofSource(theme, t(ORIGIN_TEXT[token.origin]))}</p>
        {#if token.source && primitive(token.source)}
          {@const p = primitive(token.source)!}
          <p class="muted from"><span class="chip small" style:background={p.hex}></span>{fromPalette(theme) ? t("المصدر: {0}", p.hex) : t("من الصورة: {0}، مساحته {1}٪", p.hex, shareText(p.percent))}</p>
        {/if}
      </div>

      {#if pairsOf(theme, mode, role).length}
        <div class="pairs">
          <span class="eyebrow">{t("التباين")}</span>
          <ul>
            {#each pairsOf(theme, mode, role) as f (f.pair)}
              <li>
                <button class="pair" class:fail={!f.passes} onclick={() => showPair(f.pair)}>
                  <span class="sample" style:background={roles[f.background]?.hex} style:color={roles[f.foreground]?.hex} aria-hidden="true" data-specimen>Aa</span>
                  <span class="pair-name">{pairName(f.pair)}</span>
                  <span class="code">{ratioText(f.ratio)}</span>
                  <Icon name={f.passes ? "check" : "alert-triangle"} size={14} />
                  <span class="sr">{f.passes ? t("مناسب") : t("أقل من المطلوب")}</span>
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
      {#if app.compact}<div class="variable">{@render variable(role)}</div>{/if}
    </div>
  {/if}
{/snippet}

<div class="split">
  <div class="roles" class:scroll={!app.compact} bind:this={list}>
    {#each ROLE_GROUPS as group}
      <section class="group" aria-label={t(group.name)}>
        <h3 class="eyebrow">{t(group.name)}</h3>
        <ul>
          {#each group.roles as role}
            {@const tk = roles[role]}
            {@const expanded = !app.compact && forge.role === role}
            {#if tk}
              <li class:open={expanded}>
                <button
                  class="role-row"
                  data-role={role}
                  aria-pressed={app.compact ? undefined : expanded}
                  aria-haspopup={app.compact ? "dialog" : undefined}
                  tabindex={expanded || app.compact ? 0 : -1}
                  aria-controls={app.compact ? undefined : "forge-role-detail"}
                  onclick={() => open(role)}
                  onkeydown={(e) => key(e, role)}
                  onpointerenter={() => spot(role)}
                  onpointerleave={() => unspot(role)}
                  onfocus={() => spot(role)}
                  onblur={() => unspot(role)}
                >
                  <span class="chip" style:background={tk.hex}></span>
                  <span class="label">
                    <span class="name">{name(role)}</span>
                    <span class="muted use">{t(ROLE_USES[role])}</span>
                  </span>
                  <span class="marks">
                    {#if tk.locked}<span class="mark" title={t("مقفل")}><Icon name="lock" size={13} /><span class="sr">{t("مقفل")}</span></span>{/if}
                    {#if tk.origin === "repaired" || tk.origin === "edited"}<span class="tag">{t(ORIGIN_NAMES[tk.origin])}</span>{/if}
                    {#if failing.has(role)}<span class="mark fail" title={t("غير واضح مع لون آخر")}><Icon name="alert-triangle" size={14} /><span class="sr">{t("غير واضح مع لون آخر")}</span></span>{/if}
                  </span>
                  <span class="code hex">{tk.hex}</span>
                  <span class="chevron" aria-hidden="true"><Icon name="chevron-right" size={15} class="flip-rtl" /></span>
                </button>
              </li>
            {/if}
          {/each}
        </ul>
      </section>
    {/each}
  </div>

  {#if !app.compact}
    <div class="stage scroll" id="forge-role-detail" bind:this={editor}>
      {@render detail()}
    </div>
  {/if}
</div>
{#if app.compact && forge.editing && token}
  <Sheet title={name(forge.role)} onclose={() => (forge.editing = false)} width={520}>{@render detail()}</Sheet>
{/if}

<style>
  .split { display: grid; grid-template-columns: minmax(300px, 38%) minmax(0,1fr); height: clamp(276px, calc(100vh - 366px), 820px); }
  .roles, .stage { overscroll-behavior: auto; padding: 18px 20px; min-width: 0; }
  .roles { grid-template-columns: minmax(0, 1fr); border-inline-end: 1px solid var(--line); }
  .stage { grid-template-columns: minmax(0,1fr); display: grid; align-content: start; gap: 20px; }
  header, .controls, .token-name { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  header { justify-content: space-between; }
  header h3 { font-weight: 650; font-size: var(--text-heading); }
  .example { order: -1; }
  @media (max-height: 725px) {
    .editor .example { order: 0; }
    .stage .editor { gap: 12px; }
  }
  .controls { align-items: end; gap: 12px; }
  .token-name { font-size: var(--text-label); background: var(--tint); border-radius: 8px; cursor: pointer; padding: 6px 10px; }
  .token-name:hover { background: var(--tint-strong); }
  @container (max-width: 870px) {
    .split { grid-template-columns: minmax(220px, 38%) minmax(0,1fr); }
    .roles, .stage { padding: 14px; }
    .roles .role-row { grid-template-columns: 28px minmax(0,1fr) auto; gap: 6px; }
    .roles .hex, .roles .chevron, .roles .marks .tag { display: none; }
  }
  @container (max-width: 520px) {
    .split { height: auto; grid-template-columns: 1fr; }
    .roles { height: 200px; border-bottom: 1px solid var(--line); }
  }
  /* A narrow window: the whole list, and each color's editor in a sheet over it. */
  :global(:root.compact) .split { display: block; height: auto; }
  :global(:root.compact) .roles { height: auto; padding: 14px 8px; border: 0; }
  :global(:root.compact) .roles .eyebrow { padding-inline: 10px; }
  :global(:root.compact) .roles .role-row { grid-template-columns: 40px minmax(0, 1fr) auto auto; gap: 12px; }
  :global(:root.compact) .roles .chip { width: 40px; height: 40px; border-radius: 12px; }
  :global(:root.compact) .roles .hex { display: inline; }
  :global(:root.compact) .roles .chevron, :global(:root.compact) .roles .marks .tag { display: none; }
  .roles {
    display: grid;
    gap: 16px;
  }
  .group, .group > ul { grid-template-columns: minmax(0,1fr); }
  .group {
    display: grid;
    gap: 6px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 4px;
  }
  li.open {
    border-radius: var(--radius-control);
    background: var(--tint);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .role-row {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) auto auto 16px;
    align-items: center;
    gap: 10px;
    min-height: 54px;
    padding: 6px 10px;
    border-radius: var(--radius-control);
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .role-row:hover {
      background: var(--tint);
    }
  }
  .chevron {
    display: grid;
    place-items: center;
    color: var(--muted);
    transition: transform var(--dur-menu) var(--ease-out);
  }
  .role-row[aria-pressed="true"] .chevron { color: var(--ink); }
  .role-row[aria-pressed="true"] { box-shadow: inset 0 0 0 1px var(--ink); }
  .chip {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--line);
    flex: none;
  }
  .chip.small {
    display: inline-block;
    width: 16px;
    height: 16px;
    border-radius: 5px;
  }
  .label {
    display: grid;
    min-width: 0;
  }
  .name {
    overflow-wrap: anywhere;
    font-weight: 600;
  }
  .use {
    font-size: var(--text-caption);
    line-height: 1.45;
  }
  .marks {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .mark {
    display: inline-grid;
    place-items: center;
    color: var(--muted);
  }
  .mark.fail {
    color: var(--danger);
  }
  .tag {
    padding: 0 7px;
    border-radius: 999px;
    border: 1px solid var(--glass-control-line);
    font-size: var(--text-caption);
    font-weight: 500;
  }
  .hex {
    font-size: var(--text-label);
  }
  .editor {
    grid-template-columns: minmax(0,1fr);
    display: grid;
    gap: 20px;
    padding-block-end: 6px;
  }
  .why {
    display: grid;
    gap: 6px;
    border-block: 1px solid var(--line);
    padding-block: 16px;
  }
  p {
    margin: 0;
    font-size: var(--text-label);
    line-height: 1.6;
  }
  .why p:first-child {
    display: flex;
    gap: 8px;
    align-items: flex-start;
  }
  .why p:first-child :global(.icon) {
    margin-top: 3px;
  }
  .from {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .small {
    font-size: var(--text-label);
  }
  .hex-field {
    display: grid;
    gap: 6px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .sources-block {
    display: grid;
    gap: 8px;
  }
  .sources {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  .auto {
    all: unset;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    min-height: 32px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid var(--glass-control-line);
    font-size: var(--text-label);
    font-weight: 500;
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .auto:not(:disabled, [aria-pressed="true"]):hover {
      background: var(--glass-control-hover);
    }
  }
  .auto[aria-pressed="true"] {
    background: var(--color-brand);
    color: var(--color-brand-ink);
    border-color: transparent;
    font-weight: 600;
  }
  .source {
    all: unset;
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 999px;
    box-shadow: inset 0 0 0 1px var(--line);
    cursor: pointer;
    transition: transform var(--dur-press) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .source:not(:disabled):hover {
      transform: scale(1.08);
    }
  }
  /* The chosen color carries a black disc with a white tick and rim: it reads on any color, and it
     is never mistaken for the keyboard's focus ring, which is drawn outside. */
  .tick {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 999px;
    background: #111111;
    color: #ffffff;
    box-shadow: 0 0 0 1.5px #ffffff;
  }
  .auto:disabled,
  .source:disabled {
    cursor: default;
    opacity: 0.45;
  }
  .held {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .pairs {
    display: grid;
    gap: 6px;
  }
  .pair {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: grid;
    grid-template-columns: 36px minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    padding-block: 3px;
    padding-inline: 3px 8px;
    border-radius: 10px;
    border: 1px solid transparent;
    cursor: pointer;
    font-size: var(--text-label);
  }
  @media (hover: hover) and (pointer: fine) {
    .pair:hover {
      background: var(--tint-strong);
    }
  }
  .pair.fail {
    border: 1px dashed var(--danger);
  }
  .pair.fail :global(.icon) {
    color: var(--danger);
  }
  .sample {
    display: grid;
    place-items: center;
    height: 30px;
    border-radius: 8px;
    font-weight: 700;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .pair-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
