<script lang="ts">
  // The settings a phone has a use for, in one list.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import Choice from "../components/Choice.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Toggle from "../components/Toggle.svelte";

  const ws = $derived(app.ws!);
  const FORMATS = ["HEX", "RGB", "HSL", "OKLCH", "RGBA"];
  async function restore() {
    if (!(await app.confirm("استعادة نسخة احتياطية", "تحلّ النسخة محل مكتبتك وباقة اليوم، بعد حفظ نسخة من مكتبتك الحالية", true, "استعادة"))) return;
    try {
      const s = await ipc.backupRestore();
      if (!s) return;
      app.set(s);
      app.toast("استُعيدت النسخة الاحتياطية");
    } catch (e) { app.fail(e); }
  }
</script>

<Sheet title={t("الإعدادات")} onclose={() => (app.settingsOpen = false)} width={520}>
  <div class="line"><span>{t("اللغة")}</span><Choice options={["العربية", "English"]} value={ws.language === "en" ? 1 : 0} onchange={(i) => app.setting("language", i ? "en" : "ar")} raw label="اللغة" /></div>
  <Toggle label="اتباع مظهر النظام" checked={ws.followSystemTheme} onchange={(v) => app.setting("followSystemTheme", v)} />
  {#if !ws.followSystemTheme}
    <div class="line"><span>{t("المظهر")}</span><Choice options={["داكن", "فاتح"]} value={app.theme === "light" ? 1 : 0} onchange={(i) => app.setting("theme", i ? "light" : "dark")} label="المظهر" /></div>
  {/if}
  <Toggle label="تكبير النص" checked={!!ws.comfortableText} onchange={(v) => app.setting("comfortableText", v)} />
  <Toggle label="تقليل الحركة" checked={ws.reduceMotion} onchange={(v) => app.setting("reduceMotion", v)} />
  <Toggle label="ظرف مغلق كل صباح" hint="تفتح لوحة اليوم من ظرفها مرة واحدة في اليوم" checked={!!ws.dailyEnvelope} onchange={(v) => app.setting("dailyEnvelope", v)} />
  <div class="stack"><span>{t("صيغة النسخ")}</span><Choice options={FORMATS} value={FORMATS.indexOf(ws.copyFormat)} onchange={(i) => app.setting("copyFormat", FORMATS[i])} raw label="صيغة النسخ" /></div>
  <hr />
  <div class="row">
    <button class="pill" onclick={() => ipc.backupExport().catch((e) => app.fail(e))}><Icon name="share-2" size={16} />{t("مشاركة نسخة احتياطية")}</button>
    <button class="pill" onclick={restore}><Icon name="upload" size={16} />{t("استعادة نسخة احتياطية")}</button>
  </div>
  <p class="muted">{t("المكتبة نفسها على سطح المكتب والهاتف: النسخة الاحتياطية من أحدهما تُفتح في الآخر.")}</p>
  <p class="muted">{t("لا يملك التطبيق إذناً لاستخدام الشبكة، فلا شيء يغادر الهاتف إلا ما تشاركه أنت.")}</p>
  <p class="muted code">PickerHub {app.version}</p>
</Sheet>

<style>
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    min-height: 48px;
  }
  .stack {
    display: grid;
    gap: 8px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  hr {
    width: 100%;
    margin: 2px 0;
    border: 0;
    border-top: 1px solid var(--line);
  }
  p {
    margin: 0;
    font-size: var(--text-label);
    line-height: 1.65;
  }
</style>
