<script lang="ts">
  // One palette on the wall: its poster, its colors in their proportions, and its name. A press opens it;
  // the bookmark saves it without leaving the page.
  import { app } from "../lib/app.svelte";
  import { artUrl } from "../lib/art";
  import { MOOD_LABELS, words } from "../lib/collection.svelte";
  import { t } from "../lib/i18n";
  import type { CollectionPalette } from "../lib/types";
  import Icon from "./Icon.svelte";
  let { palette: p, caption = "", current = false, saved = false, onopen, onsave }: { palette: CollectionPalette; caption?: string; current?: boolean; saved?: boolean; onopen: () => void; onsave?: () => void } = $props();
  const name = $derived(words(p.name));
  const url = $derived(artUrl(p.art, p.colors, p.id, 400, 500));
</script>

<div class="poster" class:current>
  <button class="open" onclick={onopen} aria-label={t("فتح {0}", name)} aria-current={current || undefined}>
    <img src={url} alt="" width="400" height="500" loading="lazy" decoding="async" draggable="false" />
    <span class="strip" aria-hidden="true">{#each p.colors as hex, i (i)}<i style:background={hex} style:flex={[2.2, 1.2, 2.2, 1.3, 0.8][i]}></i>{/each}</span>
    <span class="name">{name}</span>
    <span class="more">{caption || p.moods.map((m) => t(MOOD_LABELS[m])).join(app.language === "ar" ? "، " : ", ")}</span>
  </button>
  {#if onsave}
    <button class="save over" class:saved onclick={onsave} aria-pressed={saved} title={t(saved ? "محفوظة في لوحاتك" : "حفظ في لوحاتي")} aria-label={t(saved ? "محفوظة في لوحاتك" : "حفظ في لوحاتي") + ": " + name}><Icon name={saved ? "check" : "bookmark"} size={17} /></button>
  {/if}
</div>

<style>
  .poster {
    position: relative;
    min-width: 0;
  }
  .open {
    display: flex;
    flex-direction: column;
    width: 100%;
    text-align: start;
    border-radius: 18px;
    transition: transform var(--dur-hover) var(--ease-out);
  }
  img {
    width: 100%;
    height: auto;
    aspect-ratio: 4 / 5;
    object-fit: cover;
    border-radius: 18px;
    box-shadow: 0 0 0 1px var(--line);
    transition: box-shadow var(--dur-hover) var(--ease-out);
  }
  .open:hover {
    transform: translateY(-3px);
  }
  .open:hover img {
    box-shadow: 0 0 0 1px var(--line), var(--glass-shadow);
  }
  .open:active {
    transform: none;
  }
  .current img {
    box-shadow: 0 0 0 3px var(--canvas), 0 0 0 5px var(--accent-stroke);
  }
  .strip {
    display: flex;
    height: 9px;
    margin: 9px 1px 7px;
    border-radius: 5px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .name {
    font-size: var(--text-body);
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .more {
    font-size: var(--text-caption);
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .save {
    position: absolute;
    inset-inline-end: 10px;
    top: 10px;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: var(--color-brand-ink);
    color: #fff;
    /* Out of sight it takes no press either: a laptop's touch screen would find it there. */
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--dur-hover) var(--ease-out);
  }
  .poster:hover .save,
  .save:focus-visible,
  .save.saved {
    opacity: 1;
    pointer-events: auto;
  }
  .save.saved {
    background: var(--color-brand);
    color: var(--color-brand-ink);
  }
  @media (hover: none) {
    .save {
      opacity: 1;
      pointer-events: auto;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .open:hover {
      transform: none;
    }
  }
</style>
