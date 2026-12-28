<script lang="ts">
  // A color in a narrow window: a press anywhere on it copies it, and what else it can do is behind the dots. While
  // colors are being chosen (after a long press, or from the page's menu) a press chooses it instead.
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";

  let { hex, name, ink = "#111111", shown = hex, row = false, favorite = false, choosing = false, chosen = false, found = false, onpress, onmenu, onhold }: {
    hex: string;
    name: string;
    /** Black or white, whichever reads on it. */
    ink?: string;
    /** How it is drawn, when that isn't as it is: under a simulated color blindness. */
    shown?: string;
    row?: boolean;
    favorite?: boolean;
    choosing?: boolean;
    chosen?: boolean;
    /** What a search led to. */
    found?: boolean;
    onpress: () => void;
    onmenu: (e: MouseEvent) => void;
    onhold?: () => void;
  } = $props();
</script>

<div class="tile" class:row class:chosen={chosen || found} style:background={shown} style:color={ink}>
  <button class="words" aria-pressed={choosing ? chosen : undefined} aria-label={choosing ? t("تحديد ") + `${name} ${hex}` : `${t("نسخ اللون")}: ${name} ${hex}`} onclick={onpress} oncontextmenu={(e) => { if (!onhold) return; e.preventDefault(); onhold(); }}>
    <strong dir="auto">{name}</strong>
    <span class="hex"><span class="code">{hex}</span>{#if !choosing}<Icon name="copy" size={14} />{/if}</span>
  </button>
  {#if choosing}<span class="mark" class:on={chosen} aria-hidden="true">{#if chosen}<Icon name="check" size={16} />{/if}</span>
  {:else}
    {#if favorite}<span class="star" title={t("في المفضلة")}><svg width="15" height="15" viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3 2.8 5.7 6.3.9-4.5 4.4 1 6.2-5.6-3-5.6 3 1-6.2L3 9.6l6.2-.9Z" fill="currentColor" /></svg></span>{/if}
    <button class="round more" onclick={onmenu} aria-haspopup="menu" title={t("خيارات اللون")} aria-label={t("خيارات اللون") + `: ${name}`}><Icon name="dots" size={17} /></button>
  {/if}
</div>

<style>
  .tile {
    position: relative;
    min-width: 0;
    height: 116px;
    border-radius: 18px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .tile.row {
    height: 64px;
  }
  .words {
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    align-items: flex-start;
    gap: 1px;
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    padding: 12px 14px;
    border-radius: inherit;
    text-align: start;
    cursor: pointer;
    -webkit-touch-callout: none;
  }
  .row .words {
    flex-direction: row;
    align-items: center;
    justify-content: flex-start;
    gap: 14px;
    padding-inline: 16px 60px;
  }
  strong {
    max-width: 100%;
    font-size: var(--text-body);
    font-weight: 600;
    line-height: 1.7;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .row strong {
    flex: 1;
    min-width: 0;
  }
  .hex {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: var(--text-label);
    direction: ltr;
  }
  .more {
    position: absolute;
    top: 4px;
    inset-inline-end: 4px;
    border-color: transparent;
    background: transparent;
    box-shadow: none;
    color: inherit;
  }
  .row .more {
    top: 10px;
    inset-inline-end: 8px;
  }
  .star {
    position: absolute;
    top: 15px;
    inset-inline-start: 14px;
    line-height: 0;
  }
  .row .star {
    top: 24px;
    inset-inline: auto 52px;
  }
  .row:has(.star) .words {
    padding-inline-end: 76px;
  }
  .mark {
    position: absolute;
    top: 11px;
    inset-inline-end: 11px;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 2px currentColor;
    pointer-events: none;
  }
  .row .mark {
    top: 19px;
  }
  .mark.on {
    background: var(--color-brand);
    color: var(--color-brand-ink);
    box-shadow: 0 0 0 2px var(--color-brand-ink);
  }
  /* The ring is drawn outside the color, so it reads whatever the color is. */
  .chosen {
    box-shadow: 0 0 0 2px var(--canvas), 0 0 0 5px var(--accent-stroke);
  }
</style>
