<script lang="ts">
  // A font as code, for the clipboard or a file. Rust writes it (crates/store/src/type_export.rs),
  // with every name escaped for its language; this shows exactly what it wrote.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { Ticket } from "../lib/forge";
  import type { AppError, FontCandidate, FontScript } from "../lib/types";
  import Sheet from "./Sheet.svelte";
  import Choice from "./Choice.svelte";
  import Icon from "./Icon.svelte";

  let { candidate, script, onclose }: { candidate: FontCandidate; script: FontScript; onclose: () => void } = $props();
  const FORMATS = [
    { id: "css", name: "CSS" },
    { id: "tailwind", name: "Tailwind v4" },
    { id: "tokens", name: "Design Tokens" },
    { id: "flutter", name: "Flutter" },
    { id: "pubspec", name: "pubspec.yaml" },
  ];
  let format = $state(0);
  let file = $state("");
  let text = $state("");
  let error = $state.raw<AppError | null>(null);
  let saving = $state(false);
  const ticket = new Ticket();
  $effect(() => {
    const kind = FORMATS[format].id;
    const { faceId, style, weight, italic, axes } = candidate;
    const n = ticket.next();
    // The other format's text is never left to be copied while this one is prepared.
    text = file = "";
    error = null;
    ipc
      .fontPortable(faceId, { style, weight, italic, axes: { ...axes } })
      .then((font) => ipc.fontCode(font, script, kind))
      .then(([name, out]) => {
        if (ticket.current(n)) [file, text] = [name, out];
      })
      .catch((e) => ticket.current(n) && (error = e));
  });
  async function copy() {
    try {
      await ipc.copy(text, true);
      app.toast("نُسخ نص الملف");
    } catch (e) {
      app.fail(e);
    }
  }
  async function save() {
    saving = true;
    try {
      if (await ipc.exportText(file, text)) app.toast("حُفظ الملف");
    } catch (e) {
      app.fail(e);
    } finally {
      saving = false;
    }
  }
</script>

<Sheet title={t("كود {0}", candidate.family)} {onclose} width={760}>
  <div><Choice raw options={FORMATS.map((f) => f.name)} value={format} onchange={(i) => (format = i)} label="صيغة التصدير" /></div>
  <p class="muted">{candidate.license.status === "verifiedOpen" ? t("ضع ملف الخط حيث يشير الكود، واحفظ رخصته معه.") : t("لا يذكر الكود ملفاً لهذا الخط، لأن رخصته غير موثّقة. وفّر ملفه بنفسك.")}</p>
  {#if error}
    <p role="alert">{t(error.message)}</p>
  {:else}
    <!-- A scrolling region is reached from the keyboard, so it can be scrolled without a pointer. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <pre class="output code scroll" dir="ltr" tabindex="0" role="region" aria-label={t("معاينة الملف: {0}", file)}>{text}</pre>
  {/if}
  <div class="row">
    <button class="pill pill-accent" disabled={!text} onclick={copy}><Icon name="copy" size={16} />{t("نسخ النص")}</button>
    <button class="pill" disabled={!text || saving} onclick={save}><Icon name="download" size={16} />{t("حفظ الملف…")}</button>
  </div>
</Sheet>

<style>
  p { font-size: var(--text-label); }
  pre { margin: 0; height: clamp(170px, 38vh, 380px); overflow: auto; padding: 16px 18px; border-radius: 12px; border: 1px solid var(--line); background: var(--canvas); font-size: var(--text-label); line-height: 1.7; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; }
</style>
