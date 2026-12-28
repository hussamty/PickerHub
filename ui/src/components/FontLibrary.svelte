<script lang="ts">
  // The fonts Font Finder compares with, and where they come from: the ones it carries, the system's,
  // and the packs, files and folders the person added.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { fonts } from "../lib/fonts.svelte";
  import type { FontSourceInfo } from "../lib/types";
  import Sheet from "./Sheet.svelte";
  import Icon from "./Icon.svelte";

  let { onclose }: { onclose: () => void } = $props();
  const library = $derived(fonts.library);
  const busy = $derived(!!fonts.indexing);
  const number = (n: number) => n.toLocaleString("en");
  $effect(() => {
    if (!fonts.library && !fonts.indexing && !fonts.libraryError) void fonts.refresh(false);
  });
  async function add(e: MouseEvent) {
    const i = await app.choose(
      "إضافة خطوط",
      [
        { label: "حزمة خطوط PickerHub", hint: ".phfonts" },
        { label: "ملف خط", hint: "TTF · OTF · TTC" },
        { label: "مجلد خطوط" },
      ],
      (e.currentTarget as HTMLElement).getBoundingClientRect(),
    );
    if (i === null) return;
    const added = await fonts.addFonts((["pack", "file", "folder"] as const)[i]);
    if (added) app.toast("أُضيف {0} ({1} خطاً)", undefined, [added.name, added.faces]);
  }
  async function remove(s: FontSourceInfo) {
    const pack = s.kind === "pack";
    if (!(await app.confirm(t("إزالة «{0}» من مكتشف الخطوط؟", s.name), pack ? "تُحذف نسخة الحزمة التي استوردها PickerHub. يمكنك استيرادها من جديد." : "تبقى ملفاتك في مكانها، ولا تُحذف من جهازك.", pack, pack ? "حذف الحزمة" : "إزالة"))) return;
    if (await fonts.remove(s.id)) app.toast("أُزيل {0}", undefined, [s.name]);
  }
  const ICONS = { pack: "books", file: "typography", folder: "folder" };
</script>

<Sheet title={t("الخطوط المتاحة")} {onclose} width={560}>
  {#if library}
    <p class="total"><strong>{t("{0} عائلة", number(library.families))}</strong> <span class="muted">{t("{0} تكتب العربية، و{1} تكتب الإنجليزية", number(library.arabic), number(library.latin))}</span></p>
    <ul>
      <li><Icon name="sparkles" /><span class="what"><span>{t("خطوط PickerHub المجانية")}</span><span class="muted">{t("{0} خطاً، موثّقة الرخص", number(library.bundled))}</span></span></li>
      <li><Icon name="settings" /><span class="what"><span>{t("خطوط جهازك")}</span><span class="muted">{t("{0} خطاً، تُقرأ من مكانها", number(library.system))}</span></span></li>
      {#each library.sources as s (s.id)}
        <li class:missing={s.missing}>
          <Icon name={s.missing ? "alert-triangle" : ICONS[s.kind]} />
          <span class="what">
            <span dir="auto">{s.name}</span>
            <span class="muted">{s.missing ? t("غير موجود في مكانه. أعده ثم حدّث، أو أزله.") : t("{0} خطاً", number(s.faces))}</span>
          </span>
          <button class="round" disabled={busy} onclick={() => remove(s)} title={t("إزالة")} aria-label={t("إزالة {0}", s.name)}><Icon name="trash" size={16} /></button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if fonts.indexing}
    <div class="row" role="status">
      <progress max={fonts.indexing.total || 1} value={fonts.indexing.total ? fonts.indexing.done : undefined} aria-label={t("قراءة الخطوط")}></progress>
      <span>{fonts.indexing.total ? t("قُرئ {0} من {1}", number(fonts.indexing.done), number(fonts.indexing.total)) : t("جارٍ قراءة الخطوط…")}</span>
      <button class="pill" onclick={() => fonts.stopIndexing()}>{t("إلغاء")}</button>
    </div>
  {:else if fonts.libraryError}
    <p class="error" role="alert"><Icon name="alert-triangle" size={16} />{t(fonts.libraryError.message)}</p>
  {/if}
  <div class="row">
    <button class="pill pill-accent" disabled={busy} onclick={add}><Icon name="plus" size={16} />{t("إضافة خطوط")}</button>
    <button class="pill" disabled={busy} onclick={() => fonts.refresh(false)}><Icon name="refresh" size={16} />{t("تحديث")}</button>
    <button class="pill pill-quiet" disabled={busy} onclick={() => fonts.refresh(true)} title={t("تفيد إن لم يظهر خط أضفته حديثاً")}>{t("إعادة قراءة كل الخطوط")}</button>
  </div>
  <p class="muted foot">{t("تُقرأ الخطوط على جهازك، ولا تُثبَّت في النظام ولا تُرسل قائمتها إلى أي مكان.")}</p>
</Sheet>

<style>
  .total { font-size: var(--text-lead); }
  strong { font-weight: 600; margin-inline-end: 6px; }
  ul { display: grid; }
  li { display: flex; align-items: center; gap: 12px; padding-block: 10px; border-bottom: 1px solid var(--line); min-height: 58px; }
  .what { flex: 1; min-width: 0; display: grid; }
  .what span { overflow: hidden; text-overflow: ellipsis; }
  .what .muted, .foot { font-size: var(--text-label); }
  li.missing { color: var(--danger); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  progress { width: 130px; height: 6px; accent-color: var(--color-brand); }
  .error { display: flex; gap: 8px; align-items: center; color: var(--danger); font-size: var(--text-label); }
</style>
