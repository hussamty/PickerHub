<script lang="ts">
  // A menu of actions. Opened from a control, it grows out of that control's edge at the reading
  // start; opened from no control (a decision, a list of formats), it sits in the middle of the window
  // over a dimmed page. One column of rows, keyboard first: the first row takes focus, the arrow
  // keys, Home and End move between rows, a letter jumps to the next row starting with it, Escape and
  // Tab close it, and focus goes back to what opened it.
  //
  // On a phone it stands on the bottom edge instead, whatever opened it: rows wide and high enough for a thumb, each
  // with its icon, closed by a press outside, by pulling it down or by going back.
  import { onMount } from "svelte";
  import { t } from "../lib/i18n";
  import { app, type MenuItem } from "../lib/app.svelte";
  import { MENU_ICONS } from "../lib/menu-icons";
  import { portal } from "../lib/portal";
  import { pull } from "../lib/pull";
  import Icon from "./Icon.svelte";

  let { title, items, anchor, onpick }: { title: string; items: MenuItem[]; anchor?: DOMRect; onpick: (i: number | null) => void } = $props();

  const rising = app.phone;
  const rows = $derived(
    items.map((given) => {
      const item = typeof given === "string" ? { label: given } : given;
      return {
        label: item.raw ? item.label : t(item.label),
        icon: item.icon ?? (item.raw ? "" : (MENU_ICONS[item.label] ?? "")),
        hint: item.hint ?? "",
        danger: !!item.danger || item.label.startsWith("حذف"),
        colors: item.colors ?? [],
        on: item.on,
      };
    }),
  );
  /** Names in a list where some rows have an icon all start in one line. */
  const drawn = $derived(rising && rows.some((r) => r.icon));
  const id = `menu-${Math.random().toString(36).slice(2, 8)}`;
  let panel: HTMLElement;
  let height = $state(0),
    width = $state(0);
  const rtl = document.documentElement.dir === "rtl";

  // Anchored menus open below their control, or above it when the window has no room below.
  const place = $derived.by(() => {
    if (!anchor || !width || rising) return null;
    const start = rtl ? anchor.right - width : anchor.left;
    const left = Math.max(8, Math.min(innerWidth - width - 8, start));
    const below = anchor.bottom + 6 + height <= innerHeight - 8 || anchor.top < height + 14;
    const top = below ? Math.min(anchor.bottom + 6, innerHeight - height - 8) : anchor.top - 6 - height;
    return { left, top: Math.max(8, top), below };
  });

  const options = () => [...panel.querySelectorAll<HTMLElement>("[role^=menuitem]")];
  function focusAt(i: number) {
    const list = options();
    if (list.length) list[(i + list.length) % list.length].focus();
  }
  onMount(() => {
    const opener = document.activeElement as HTMLElement | null;
    // Measured here, before the first paint, so the menu is placed (and focusable) on its first frame.
    const box = panel.getBoundingClientRect();
    width = box.width;
    height = box.height;
    // A list to choose from opens at what is chosen.
    const at = Math.max(0, rows.findIndex((r) => r.on));
    requestAnimationFrame(() => focusAt(at));
    return () => {
      if (opener?.isConnected) opener.focus({ preventScroll: true });
    };
  });
  function keys(e: KeyboardEvent) {
    const list = options();
    const at = list.indexOf(document.activeElement as HTMLElement);
    if (e.key === "ArrowDown") focusAt(at + 1);
    else if (e.key === "ArrowUp") focusAt(at < 0 ? -1 : at - 1);
    else if (e.key === "Home") focusAt(0);
    else if (e.key === "End") focusAt(-1);
    else if (e.key === "Escape" || e.key === "Tab") {
      e.stopPropagation();
      onpick(null);
    } else if (e.key.length === 1 && /\S/.test(e.key)) {
      const key = e.key.toLowerCase();
      const next = rows.findIndex((r, i) => i > at && r.label.toLowerCase().startsWith(key));
      const first = rows.findIndex((r) => r.label.toLowerCase().startsWith(key));
      if (next >= 0 || first >= 0) focusAt(next >= 0 ? next : first);
      else return;
    } else return;
    e.preventDefault();
  }
</script>

<div class="layer" use:portal>
<div class="catch" class:dim={!anchor || rising} onpointerdown={() => onpick(null)} aria-hidden="true"></div>
<!-- The menu lives in the window's top layer, outside the page's landmarks: a named region holds it. -->
<section class="region" aria-labelledby={id}>
<div
  class="menu glass glass-thick glass-elevated"
  class:glass-live={!rising}
  class:glass-opaque={rising}
  class:anchored={!!anchor && !rising}
  class:rising
  class:above={place && !place.below}
  class:measuring={!!anchor && !rising && !place}
  data-rises
  role="menu"
  aria-labelledby={id}
  tabindex="-1"
  bind:this={panel}
  style:left={place ? place.left + "px" : undefined}
  style:top={place ? place.top + "px" : undefined}
  onkeydown={keys}
>
  <p class="title" {id} dir="auto" use:pull={() => onpick(null)}>{title}</p>
  {#each rows as row, i}
    <button role={row.on === undefined ? "menuitem" : "menuitemradio"} aria-checked={row.on} tabindex="-1" class:danger={row.danger} class:on={row.on} onclick={() => onpick(i)}>
      {#if drawn}<span class="lead">{#if row.icon}<Icon name={row.icon} size={20} />{:else if row.colors.length === 1}<i class="drop" style:background={row.colors[0]}></i>{/if}</span>{/if}
      <span class="label" dir="auto">{row.label}</span>
      {#if row.colors.length > (drawn ? 1 : 0)}<span class="colors" aria-hidden="true">{#each row.colors as hex}<i style:background={hex}></i>{/each}</span>{/if}
      {#if row.hint}<span class="hint" class:code={/^[ -~]*$/.test(row.hint)} dir="auto">{row.hint}</span>{/if}
      {#if row.on}<Icon name="check" size={rising ? 20 : 15} />{/if}
    </button>
  {/each}
</div>
</section>
</div>

<style>
  /* A box of its own (not display: contents, which can drop the landmark from the accessibility
     tree); it lets the pointer through to the catch layer around the menu. */
  .region {
    position: fixed;
    inset: 0;
    z-index: var(--z-sheet);
    pointer-events: none;
  }
  .menu {
    pointer-events: auto;
  }
  .catch {
    position: fixed;
    inset: 0;
    z-index: var(--z-scrim);
  }
  .catch.dim {
    background: var(--scrim);
    animation: fade-in var(--dur-menu) var(--ease-out);
  }
  .menu {
    --menu-radius: 18px;
    --menu-inset: 6px;
    position: fixed;
    z-index: var(--z-sheet);
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 220px;
    max-width: min(360px, calc(100vw - 16px));
    max-height: calc(100vh - 16px);
    overflow-y: auto;
    padding: var(--menu-inset);
    border-radius: var(--menu-radius);
    outline: none;
    scrollbar-width: thin;
    animation: menu-in var(--dur-menu) var(--ease-out);
    transform-origin: top;
  }
  .menu:not(.anchored) {
    inset: 0;
    margin: auto;
    width: 320px;
    height: fit-content;
    transform-origin: center;
  }
  .menu.above {
    transform-origin: bottom;
  }
  .menu.measuring {
    visibility: hidden;
  }
  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translate3d(0, -4px, 0) scale(0.98);
    }
  }
  .menu.above {
    animation-name: menu-in-above;
  }
  @keyframes menu-in-above {
    from {
      opacity: 0;
      transform: translate3d(0, 4px, 0) scale(0.98);
    }
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
  /* A list too long for the window scrolls; its title keeps its height. */
  .title {
    flex: none;
    margin: 0;
    padding: 6px 12px 4px;
    font-size: var(--text-label);
    font-weight: 500;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button {
    all: unset;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 36px;
    padding: 6px 12px;
    border-radius: calc(var(--menu-radius) - var(--menu-inset));
    font-size: var(--text-control);
    font-weight: 500;
    cursor: pointer;
    --focus-offset: -2px;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    button:hover {
      background-color: var(--glass-control-hover);
    }
  }
  :global(:root.keyboard) button:focus-visible {
    background-color: var(--glass-control-hover);
  }
  button:active {
    box-shadow: var(--glass-pressed-shadow);
  }
  .colors {
    display: flex;
    margin-inline-start: auto;
    border-radius: 5px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .colors i {
    width: 12px;
    height: 16px;
  }
  .label {
    line-height: 1.6;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .hint {
    font-size: var(--text-caption);
    color: var(--muted);
  }
  .danger {
    color: var(--danger);
  }
  .menu.rising {
    inset: auto 0 0;
    margin: 0 auto;
    width: 100%;
    max-width: 600px;
    height: auto;
    max-height: min(82vh, calc(100vh - var(--edge-top, 0px) - 44px));
    padding: 0 10px calc(12px + var(--edge-bottom, 0px));
    border-width: 1px 0 0;
    border-radius: 26px 26px 0 0;
    background: var(--glass-thick-fallback);
    overscroll-behavior: contain;
    animation-name: menu-rise;
    animation-duration: var(--dur-enter);
  }
  @keyframes menu-rise {
    from {
      opacity: 0;
      transform: translate3d(0, 48px, 0);
    }
  }
  /* The title stays while a long list scrolls beneath it. */
  .rising .title {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: 28px 12px 10px;
    font-size: var(--text-title);
    font-weight: 600;
    color: var(--ink);
    background: var(--glass-thick-fallback);
  }
  .rising .title::before {
    content: "";
    position: absolute;
    top: 10px;
    left: 50%;
    width: 40px;
    height: 4px;
    margin-left: -20px;
    border-radius: 99px;
    background: var(--tint-strong);
  }
  .rising button {
    justify-content: flex-start;
    gap: 14px;
    --tall: 52px;
    min-height: var(--tall);
    padding: 8px 12px;
    border-radius: 14px;
    font-size: var(--text-body);
  }
  .rising .label {
    flex: 1;
    white-space: normal;
    line-height: 1.6;
  }
  .rising .colors i {
    width: 15px;
    height: 24px;
  }
  .rising .colors {
    border-radius: 7px;
  }
  .rising .on {
    font-weight: 600;
    background: var(--tint);
  }
  .lead {
    flex: none;
    display: grid;
    place-items: center;
    width: 24px;
    min-height: 24px;
    color: var(--muted);
  }
  .danger .lead {
    color: inherit;
  }
  .drop {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    box-shadow: 0 0 0 1px var(--line);
  }
</style>
