<script lang="ts">
  // A select button whose list drops in the window's own layer, as glass, following the theme.
  // Closed, the arrow keys open it. Open, they move a highlight without choosing; Enter or a click
  // chooses, Escape closes and keeps the current value. Focus stays on the button throughout and the
  // highlighted option is announced through aria-activedescendant. On a phone the list is a menu on the bottom edge.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";

  let { options, value, onchange, raw = false, label = "", width = 0, grow = false }: {
    options: readonly string[]; value: number; onchange: (i: number) => void; raw?: boolean; label?: string; width?: number; /** Takes the room its row has left. */ grow?: boolean;
  } = $props();
  const id = `select-${Math.random().toString(36).slice(2, 8)}`;
  let open = $state(false);
  let above = $state(false);
  let available = $state(300);
  let active = $state(0);
  let root: HTMLElement;
  let list = $state<HTMLElement>();
  const text = (o: string) => (raw ? o : t(o));

  async function show() {
    if (app.phone) {
      const i = await app.choose(label || (options[value] ?? ""), options.map((o, k) => ({ label: text(o), raw: true, on: k === value })));
      if (i != null) choose(i);
      return;
    }
    const bounds = root.getBoundingClientRect();
    above = innerHeight - bounds.bottom < Math.min(300, options.length * 40 + 16) && bounds.top > innerHeight - bounds.bottom;
    available = Math.max(60, (above ? bounds.top : innerHeight - bounds.bottom) - 12);
    active = Math.max(0, value);
    open = true;
    requestAnimationFrame(() => list?.querySelector(`#${id}-${active}`)?.scrollIntoView({ block: "nearest" }));
  }
  function choose(i: number) {
    open = false;
    if (i !== value) onchange(i);
  }
  function outside(e: PointerEvent) {
    if (open && !root.contains(e.target as Node)) open = false;
  }
  function move(to: number) {
    active = (to + options.length) % options.length;
    list?.querySelector(`#${id}-${active}`)?.scrollIntoView({ block: "nearest" });
  }
  function key(e: KeyboardEvent) {
    if (!open) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        show();
      }
      return;
    }
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      open = false;
    } else if (e.key === "Tab") open = false;
    else if (e.key === "ArrowDown") move(active + 1);
    else if (e.key === "ArrowUp") move(active - 1);
    else if (e.key === "Home") move(0);
    else if (e.key === "End") move(options.length - 1);
    else if (e.key === "Enter" || e.key === " ") choose(active);
    else return;
    if (e.key !== "Tab") e.preventDefault();
  }
</script>

<svelte:window onpointerdown={outside} />

<div class="select" class:grow bind:this={root} style:min-width={width ? width + "px" : undefined}>
  <button
    class="pill trigger"
    role="combobox"
    aria-haspopup={app.phone ? "menu" : "listbox"}
    aria-expanded={open}
    aria-controls={open ? id : undefined}
    aria-activedescendant={open ? `${id}-${active}` : undefined}
    aria-label={label ? `${t(label)}: ${text(options[value] ?? "")}` : text(options[value] ?? "")}
    onclick={() => (open ? (open = false) : show())}
    onkeydown={key}
  >
    <span class="value">{text(options[value] ?? "")}</span>
    <Icon name="chevron-down" size={14} class="chev {open ? 'up' : ''}" />
  </button>
  {#if open}
    <ul class="menu glass glass-thick glass-live glass-elevated" class:above {id} bind:this={list} style:max-height="{available}px" role="listbox" aria-label={label ? t(label) : undefined}>
      {#each options as option, i}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id="{id}-{i}" role="option" aria-selected={i === value} class:on={i === value} class:active={i === active} onclick={() => choose(i)} onpointermove={() => (active = i)}>
          <span>{text(option)}</span>
          {#if i === value}<Icon name="check" size={14} />{/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .select {
    position: relative;
    display: inline-block;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .trigger {
    width: 100%;
    justify-content: space-between;
  }
  .value {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .trigger :global(.chev) {
    transition: rotate var(--dur-hover) var(--ease-out);
  }
  .trigger :global(.chev.up) {
    rotate: 180deg;
  }
  .menu {
    --menu-radius: 16px;
    --menu-inset: 6px;
    position: absolute;
    z-index: var(--z-menu);
    top: calc(100% + 6px);
    inset-inline-start: 0;
    min-width: 100%;
    box-sizing: border-box;
    margin: 0;
    padding: var(--menu-inset);
    list-style: none;
    border-radius: var(--menu-radius);
    overflow: auto;
    scrollbar-width: thin;
    transform-origin: top;
    animation: menu-in var(--dur-menu) var(--ease-out);
  }
  .menu.above {
    top: auto;
    bottom: calc(100% + 6px);
    transform-origin: bottom;
  }
  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translate3d(0, -4px, 0) scale(0.98);
    }
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 36px;
    box-sizing: border-box;
    padding: 6px 12px;
    border-radius: calc(var(--menu-radius) - var(--menu-inset));
    font-size: var(--text-control);
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    --hand: pointer;
  }
  li.active {
    background: var(--glass-control-hover);
  }
  li:active {
    box-shadow: var(--glass-pressed-shadow);
  }
  li.on {
    color: var(--accent-text);
    font-weight: 600;
  }
</style>
