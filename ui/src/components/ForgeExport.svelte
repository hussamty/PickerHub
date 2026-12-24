<script lang="ts">
  // Exports a theme: CSS variables, Design Tokens (DTCG 2025.10) or a Tailwind v4 theme, for the
  // modes chosen. Rust writes the file (crates/store/src/theme_export.rs); this shows exactly what it
  // wrote before it is saved or copied.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { MODES, MODE_NAMES, Ticket, ofSource } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import Sheet from "./Sheet.svelte";
  import Choice from "./Choice.svelte";
  import Toggle from "./Toggle.svelte";
  import Icon from "./Icon.svelte";

  let { theme, onclose }: { theme: ThemeDocument; onclose: () => void } = $props();
  const COLORS = [
    { id: "css", name: "متغيرات CSS", about: "متغير لكل دور في كل وضع، والوضع الداكن يتبع إعداد النظام ما لم تحدده الصفحة." },
    { id: "tokens", name: "Design Tokens", about: "ملف JSON بصيغة مجموعة W3C لرموز التصميم (2025.10)، تربط فيه الأدوار بألوان صورتك." },
    { id: "tailwind", name: "Tailwind v4", about: "متغيرات ‎@theme‎ تولّد أصنافاً مثل bg-primary، والوضع الداكن في طبقة base." },
  ];
  // Fonts travel to CSS, Tailwind and Design Tokens with the colors; Flutter gets text styles, and
  // these two formats appear once the theme has a font.
  const FONTS = [
    { id: "flutter", name: "Flutter", about: "أنماط نص TextStyle للعناوين والنص الأساسي بخطوط السمة. الألوان والقياسات تبقى في تطبيقك." },
    { id: "pubspec", name: "pubspec.yaml", about: "جزء fonts الذي يعرّف Flutter بملفات الخطوط. ضع الملفات في المجلد المذكور." },
  ];
  // svelte-ignore state_referenced_locally
  const FORMATS = theme.typography ? [...COLORS, ...FONTS] : COLORS;
  // The last format used for this theme comes first.
  let format = $state(Math.max(0, FORMATS.findIndex((f) => f.id === theme.export.format)));
  let modes = $state<Record<string, boolean>>(Object.fromEntries(MODES.map((m) => [m, true])));
  let text = $state("");
  let file = $state("");
  let saving = $state(false);
  const chosen = $derived(MODES.filter((m) => modes[m]));
  const ticket = new Ticket();
  const typeOnly = $derived(format >= COLORS.length);

  // The preview follows the format, the modes and every change to the theme; only the latest answer
  // is shown.
  $effect(() => {
    const id = theme.id,
      kind = FORMATS[format].id,
      // A file of fonts alone is the same in every mode.
      list = typeOnly ? [...MODES] : [...chosen];
    void theme.updatedAt;
    const n = ticket.next();
    // Never copy or save the previous format while Rust prepares this one.
    text = "";
    file = "";
    if (!list.length) return;
    ipc
      .themeExport(id, kind, list)
      .then(([name, out]) => {
        if (!ticket.current(n)) return;
        file = name;
        text = out;
      })
      .catch((e) => ticket.current(n) && app.fail(e));
  });

  async function save() {
    if (!text || saving) return;
    const formatId = FORMATS[format].id;
    saving = true;
    try {
      const saved = await ipc.exportText(file, text);
      if (!saved) return;
      await app.edit([{ op: "noteThemeExport", id: theme.id, format: formatId, file: saved }]);
      app.toast("حُفظ الملف");
      onclose();
    } catch (e) {
      app.fail(e);
    } finally {
      saving = false;
    }
  }
  async function copy() {
    if (!text) return;
    try {
      await ipc.copy(text, true);
      app.toast("نُسخ نص الملف");
    } catch (e) {
      app.fail(e);
    }
  }
  const when = (iso: string) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleString(app.language === "ar" ? "ar" : "en", { dateStyle: "medium", timeStyle: "short" });
  };
</script>

<Sheet title={t("تصدير السمة")} {onclose} width={810}>
  <div class="formats"><Choice disabled={saving} options={FORMATS.map((f) => f.name)} value={format} onchange={(i) => (format = i)} label="صيغة التصدير" /></div>
  <p class="muted small">{ofSource(theme, t(FORMATS[format].about))}{#if theme.typography}{" "}{t("ضع ملف كل خط حيث يشير الكود، واحفظ رخصته معه.")}{/if}</p>
  {#if !typeOnly}<fieldset disabled={saving} class="modes" aria-labelledby="forge-export-modes">
    <span class="eyebrow" id="forge-export-modes">{t("الأوضاع المصدّرة")}</span>
    {#each MODES as mode}
      <Toggle label={MODE_NAMES[mode]} checked={modes[mode]} onchange={(v) => (modes[mode] = v)} />
    {/each}
  </fieldset>{/if}
  {#if !chosen.length && !typeOnly}
    <p class="warn small" role="alert"><Icon name="alert-triangle" size={14} />{t("اختر وضعاً واحداً على الأقل للتصدير.")}</p>
  {:else}
    <div class="file-head">
      <bdi class="code">{file}</bdi>
      <div class="preview-strip" aria-hidden="true">
        {#each theme.primitives as p}<i style:background={p.hex}></i>{/each}
      </div>
    </div>
    <!-- A scrolling region is reached from the keyboard, so it can be scrolled without a pointer. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <pre class="output code scroll" dir="ltr" tabindex="0" role="region" aria-label={t("معاينة الملف: {0}", file)}>{text}</pre>
  {/if}
  <div class="row">
    <button class="pill pill-accent" disabled={!text || saving} onclick={save}><Icon name="download" size={16} />{t("حفظ الملف…")}</button>
    <button class="pill" disabled={!text} onclick={copy}><Icon name="copy" size={16} />{t("نسخ النص")}</button>
  </div>
  {#if theme.export.file}
    <p class="muted small">{t("آخر تصدير: {0}، {1}", theme.export.file, when(theme.export.at))}</p>
  {/if}
</Sheet>

<style>
  p {
    margin: 0;
  }
  .small {
    font-size: var(--text-label);
    line-height: 1.6;
  }
  .modes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 28px;
    border-block: 1px solid var(--line);
    padding-block: 6px;
  }
  .output {
    margin: 0;
    height: clamp(170px, 36vh, 360px);
    overflow: auto;
    padding: 18px 20px;
    border-radius: 12px;
    background: var(--canvas);
    border: 1px solid var(--line);
    font-size: var(--text-label);
    line-height: 1.75;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    text-align: left;
  }
  .file-head { display: flex; align-items: center; justify-content: space-between; font-size: var(--text-label); gap: 12px; }
  bdi { overflow-wrap: anywhere; }
  .preview-strip { display: flex; width: 140px; height: 16px; border-radius: 4px; overflow: hidden; flex: none; }
  .preview-strip i { flex: 1; }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .warn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--danger);
  }
</style>
