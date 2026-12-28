<script lang="ts">
  // Choosing a color without leaving the tool: the spectrum, the current palette, recent colors and
  // the eyedropper. Colors apply as they are chosen; Escape or a press outside closes it. On a phone it
  // stands on the bottom edge and leaves the page above it in sight, where the color can be seen at work.
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { pickColor } from "../lib/pick";
  import { place, portal } from "../lib/portal";
  import { pull } from "../lib/pull";
  import { usingKeyboard } from "../lib/modality";
  import Icon from "./Icon.svelte";
  import Spectrum from "./Spectrum.svelte";

  let { hex, label, anchor, oninput, onchange, onclose }: { hex: string; label: string; anchor: DOMRect; oninput: (hex: string) => void; onchange: (hex: string) => void; onclose: () => void } = $props();
  let panel: HTMLElement;
  let size = $state<[number, number]>([0, 0]);
  const rising = app.phone;
  const spot = $derived(size[0] && !rising ? place(anchor, size[0], size[1], app.language === "ar") : null);
  const shared = $derived((app.palette?.colors ?? []).slice(0, 16));
  const recent = $derived([...new Set([app.ws!.color, ...app.ws!.history])].slice(0, 8));
  onMount(() => {
    const opener = document.activeElement as HTMLElement | null;
    size = [panel.offsetWidth, panel.offsetHeight];
    requestAnimationFrame(() => panel.querySelector<HTMLElement>("[role=slider]")?.focus());
    return () => {
      if (usingKeyboard() && opener?.isConnected) opener.focus({ preventScroll: true });
    };
  });
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onclose();
      return;
    }
    if (e.key !== "Tab") return;
    const list = [...panel.querySelectorAll<HTMLElement>("button, input, [tabindex='0']")];
    const first = list[0],
      last = list[list.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
  async function drop() {
    onclose();
    const picked = await pickColor();
    if (picked) onchange(picked);
  }
</script>

<div class="layer" use:portal>
  <div class="catch" onpointerdown={onclose} aria-hidden="true"></div>
  <div class="panel glass glass-thick glass-elevated" class:glass-live={!rising} class:glass-opaque={rising} class:rising data-rises role="dialog" aria-modal="true" aria-label={t(label)} tabindex="-1" bind:this={panel}
    class:measuring={!spot && !rising} style:left={spot ? spot.left + "px" : undefined} style:top={spot ? spot.top + "px" : undefined} onkeydown={keys}>
    {#if rising}<div class="grip" use:pull={onclose}><b>{t(label)}</b><button class="round" onclick={onclose} aria-label={t("إغلاق")}><Icon name="x" size={16} /></button></div>{/if}
    <Spectrum {hex} {oninput} {onchange} height={rising ? 150 : 112}>
      {#snippet beside()}<button class="round desk" onclick={drop} title={t("التقاط من الشاشة")} aria-label={t("التقاط من الشاشة")}><Icon name="color-picker" size={16} /></button>{/snippet}
    </Spectrum>
    {#if shared.length}
      <p class="eyebrow" dir="auto">{app.palette!.name}</p>
      <div class="dots">
        {#each shared as c (c.id)}<button class="dot on-swatch" class:on={c.hex === hex} style:background={c.hex} title="{c.name} · {c.hex}" aria-label="{c.name} {c.hex}" onclick={() => onchange(c.hex)}></button>{/each}
      </div>
    {/if}
    <p class="eyebrow">{t("الألوان الأخيرة")}</p>
    <div class="dots">
      {#each recent as c (c)}<button class="dot on-swatch" class:on={c === hex} style:background={c} title={c} aria-label={c} onclick={() => onchange(c)}></button>{/each}
    </div>
  </div>
</div>

<style>
  .catch {
    position: fixed;
    inset: 0;
    z-index: var(--z-sheet);
  }
  .panel {
    position: fixed;
    z-index: var(--z-sheet);
    box-sizing: border-box;
    width: 268px;
    max-height: calc(100vh - 16px);
    overflow-y: auto;
    padding: 12px;
    border-radius: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    outline: none;
    scrollbar-width: thin;
    animation: open var(--dur-menu) var(--ease-out);
  }
  .panel.rising {
    inset: auto 0 0;
    width: 100%;
    max-width: 600px;
    max-height: calc(100vh - var(--edge-top, 0px) - 44px);
    margin: 0 auto;
    padding: 0 18px calc(16px + var(--edge-bottom, 0px));
    border-width: 1px 0 0;
    border-radius: 26px 26px 0 0;
    gap: 10px;
    animation-name: rise;
    animation-duration: var(--dur-enter);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translate3d(0, 48px, 0);
    }
  }
  .grip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-top: 22px;
    font-size: var(--text-title);
  }
  .grip b {
    font-weight: 600;
  }
  .grip::before {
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
  /* One row to a list, moved sideways: every color as large as a finger needs. */
  .rising .dots {
    display: flex;
    gap: 8px;
    margin-inline: -18px;
    padding: 4px 18px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .rising .dot {
    flex: none;
    width: 44px;
  }
  .panel.measuring {
    visibility: hidden;
  }
  @keyframes open {
    from {
      opacity: 0;
      transform: translate3d(0, -4px, 0) scale(0.98);
    }
  }
  .eyebrow {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dots {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    gap: 5px;
  }
  .dot {
    all: unset;
    aspect-ratio: 1;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--line);
    cursor: pointer;
  }
  .dot.on {
    box-shadow: 0 0 0 2px var(--canvas), 0 0 0 4px var(--accent-stroke);
  }
</style>
