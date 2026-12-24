<script lang="ts">
  // What a file holds, before any of it is saved: the colors found, what was left out and why, and
  // where they go.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import type { ImportPreview, Palette } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { found, into, onclose }: { found: ImportPreview; into: Palette; onclose: () => void } = $props();
  const colors = $derived(found.palette.colors);
  // svelte-ignore state_referenced_locally
  let name = $state(found.palette.name);
  const SHOWN = 96;
  async function save(target: string | null) {
    const palette = { ...found.palette, name: name.trim() || found.palette.name };
    const done = target ? "أُضيفت الألوان ({1}) إلى {0}" : "حُفظت اللوحة {0}";
    if (!(await app.edit([{ op: "import", palette, into: target }], done, { args: target ? [into.name, found.unique] : [palette.name] }))) return;
    if (!target) app.paletteId = app.ws!.palettes.at(-1)!.id;
    onclose();
  }
</script>

<Sheet title={t("استيراد لوحة")} {onclose} width={560}>
  <p class="count"><strong>{t("الألوان في الملف: {0}", colors.length)}</strong>{#if found.skippedCount}<span class="muted">{" · " + t("أسطر متروكة ليست ألواناً: {0}", found.skippedCount)}</span>{/if}</p>
  <div class="swatches" role="list">
    {#each colors.slice(0, SHOWN) as c (c.id)}<span role="listitem" style:background={c.hex} title="{c.name} · {c.hex}" aria-label="{c.name} {c.hex}"></span>{/each}
    {#if colors.length > SHOWN}<span class="more code" role="listitem">+{colors.length - SHOWN}</span>{/if}
  </div>
  {#if found.translucent}<p class="note"><Icon name="info-circle" size={15} />{t("ألوان شفافة تُحفظ بلونها المعتم: {0}", found.translucent)}</p>{/if}
  {#if found.converted}<p class="note"><Icon name="info-circle" size={15} />{t("ألوان CMYK أو خارج sRGB، تُحفظ بأقرب لون يظهر على الشاشة: {0}", found.converted)}</p>{/if}
  {#if found.skipped.length}
    <details>
      <summary>{t("الأسطر المتروكة")} <span class="code">{found.skippedCount}</span></summary>
      <ul class="code" dir="ltr">{#each found.skipped as line}<li>{line}</li>{/each}{#if found.skippedCount > found.skipped.length}<li>…</li>{/if}</ul>
    </details>
  {/if}
  <label class="name"><span class="muted small">{t("اسم اللوحة")}</span><input class="field" dir="auto" bind:value={name} maxlength="100" /></label>
  <div class="row">
    <button class="pill pill-accent" onclick={() => save(null)}>{t("حفظ كلوحة جديدة")}</button>
    <button class="pill" disabled={!found.unique} onclick={() => save(into.id)}>
      {found.unique ? t("إضافة {0} إلى {1}", found.unique, into.name) : t("كلها موجودة في {0}", into.name)}
    </button>
    {#if found.duplicates && found.unique}<span class="muted small">{t("مكررة تُتجاوز: {0}", found.duplicates)}</span>{/if}
  </div>
</Sheet>

<style>
  p {
    margin: 0;
  }
  .count strong {
    font-size: var(--text-title);
  }
  .swatches {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(34px, 1fr));
    gap: 6px;
    max-height: 210px;
    overflow: auto;
  }
  .swatches span {
    height: 34px;
    border-radius: 9px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .swatches .more {
    display: grid;
    place-items: center;
    font-size: var(--text-caption);
  }
  .note {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--text-label);
    color: var(--muted);
  }
  summary {
    cursor: pointer;
    font-size: var(--text-control);
    min-height: 32px;
    align-content: center;
  }
  ul {
    margin: 4px 0 0;
    padding: 10px 14px;
    list-style: none;
    max-height: 150px;
    overflow: auto;
    border-radius: 12px;
    background: var(--tint);
    font-size: var(--text-caption);
    overflow-wrap: anywhere;
    user-select: text;
  }
  .name {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .small {
    font-size: var(--text-label);
  }
</style>
