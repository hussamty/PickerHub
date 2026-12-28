<script lang="ts">
  // One thing on a moodboard: a picture, a color, a palette, a gradient or a note. It is moved by dragging
  // it, or with Ctrl and the arrow keys; everything else it can do is in its menu.
  import { app } from "../lib/app.svelte";
  import type { BoardItem } from "../lib/boards";
  import { boards } from "../lib/boards.svelte";
  import { inkForHex } from "../lib/color-tools";
  import { gradientCss } from "../lib/gradient";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  let { item, label, lifted = false, editing = false, onmenu, onsize, onkey, onlift, ontext }: {
    item: BoardItem; label: string; lifted?: boolean; editing?: boolean;
    onmenu: (e: MouseEvent) => void; onsize: () => void; onkey: (e: KeyboardEvent) => void; onlift: (e: PointerEvent) => void; ontext: (text: string | null) => void;
  } = $props();
  const url = $derived(item.kind === "picture" && item.picture ? boards.url(item.picture.file) : "");
  let draft = $derived(item.text ?? "");
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="tile {item.kind} {item.size}" class:lifted tabindex="0" role="group" aria-label={label} data-id={item.id} onkeydown={(e) => e.target === e.currentTarget && onkey(e)} onpointerdown={onlift}>
  {#if item.kind === "picture"}
    {#if url && url !== "missing"}<img src={url} alt={item.picture?.name ?? ""} draggable="false" />
    {:else if url === "missing"}<div class="blank"><Icon name="photo" size={26} /><span>{t("الصورة غير موجودة على هذا الجهاز.")}</span></div>
    {:else}<div class="blank"></div>{/if}
  {:else if item.kind === "color" && item.colors}
    <div class="fill" style:background={item.colors[0]} style:color={inkForHex(item.colors[0])}><b dir="auto">{item.text ?? ""}</b><span class="code" dir="ltr">{item.colors[0]}</span></div>
  {:else if item.kind === "palette" && item.colors}
    <div class="stripes">{#each item.colors as hex, i (i)}<i style:background={hex}></i>{/each}</div><p class="name" dir="auto">{item.text ?? ""}</p>
  {:else if item.kind === "gradient" && item.gradient}
    <div class="fill" style:background={gradientCss(item.gradient)}></div><p class="name" dir="auto">{item.gradient.name}</p>
  {:else if item.kind === "note"}
    {#if editing}
      <!-- svelte-ignore a11y_autofocus -->
      <textarea bind:value={draft} maxlength="600" dir="auto" autofocus aria-label={t("ملاحظة")} onpointerdown={(e) => e.stopPropagation()} onblur={() => ontext(draft)} onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); ontext(null); } }}></textarea>
    {:else}<p class="paper prose" dir="auto">{item.text}</p>{/if}
  {:else}<div class="blank"><Icon name="info-circle" size={22} /><span>{t("عنصر من إصدار أحدث")}</span></div>{/if}
  {#if !editing}
    <div class="tools">
      <!-- On a phone the size is in the menu: one button on a picture is enough there. -->
      {#if !app.phone}<button class="over" onpointerdown={(e) => e.stopPropagation()} onclick={onsize} title={t("تغيير الحجم")} aria-label={t("تغيير الحجم") + ": " + label}><Icon name="maximize" size={15} /></button>{/if}
      <button class="over" onpointerdown={(e) => e.stopPropagation()} onclick={onmenu} aria-haspopup="menu" title={t("خيارات العنصر")} aria-label={t("خيارات العنصر") + ": " + label}><Icon name="dots" size={16} /></button>
    </div>
  {/if}
</div>

<style>
  .tile {
    position: relative;
    min-width: 0;
    min-height: 0;
    border-radius: 18px;
    overflow: hidden;
    background: var(--raised);
    box-shadow: 0 0 0 1px var(--line);
    cursor: grab;
    touch-action: pan-y;
    user-select: none;
    transition: box-shadow var(--dur-hover) var(--ease-out);
  }
  .wide,
  .large {
    grid-column: span 2;
  }
  .tall,
  .large {
    grid-row: span 2;
  }
  .lifted {
    opacity: 0.55;
    box-shadow: 0 0 0 3px var(--accent-stroke);
    cursor: grabbing;
  }
  img,
  .fill,
  .blank {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  img {
    object-fit: cover;
  }
  .blank {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 6px;
    padding: 12px;
    text-align: center;
    color: var(--muted);
    font-size: var(--text-caption);
  }
  .fill {
    display: flex;
    flex-direction: column;
    justify-content: end;
    padding: 14px 16px;
    font-size: var(--text-label);
  }
  .stripes {
    position: absolute;
    inset: 0;
    display: flex;
  }
  .stripes i {
    flex: 1;
  }
  .name {
    position: absolute;
    inset-inline: 8px;
    bottom: 8px;
    margin: 0;
    padding: 5px 11px;
    border-radius: 11px;
    background: rgb(17 17 17 / 0.82);
    color: #fff;
    font-size: var(--text-caption);
    width: fit-content;
    max-width: calc(100% - 16px);
    box-sizing: border-box;
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .paper,
  textarea {
    position: absolute;
    inset: 0;
    margin: 0;
    padding: 16px 18px;
    background: #fff6c9;
    color: #26230f;
    font: inherit;
    font-size: var(--text-lead);
    line-height: 1.55;
    white-space: pre-wrap;
    overflow: auto;
    overflow-wrap: break-word;
    border: 0;
    outline: 0;
    resize: none;
    width: 100%;
    height: 100%;
    box-sizing: border-box;
  }
  .tools {
    position: absolute;
    top: 8px;
    inset-inline-end: 8px;
    display: flex;
    gap: 5px;
    /* Out of sight they take no press either: a laptop's touch screen would find them there. */
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--dur-hover) var(--ease-out);
  }
  .tile:hover .tools,
  .tile:focus-within .tools,
  .tile:focus .tools {
    opacity: 1;
    pointer-events: auto;
  }
  .tools button {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: #111;
    color: #fff;
  }
  @media (hover: none) {
    .tools {
      opacity: 1;
      pointer-events: auto;
    }
  }
</style>
