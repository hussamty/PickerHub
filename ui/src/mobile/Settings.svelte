<script lang="ts">
  // The settings a phone has a use for, in groups: the app itself and its updates first, then how it looks, what it
  // copies, the daily palette, and the backup.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import Choice from "../components/Choice.svelte";
  import Icon from "../components/Icon.svelte";
  import Sheet from "../components/Sheet.svelte";
  import Toggle from "../components/Toggle.svelte";
  import UpdateCheck from "../components/UpdateCheck.svelte";
  import mark from "../assets/mark@3x.png";

  const ws = $derived(app.ws!);
  const FORMATS = ["HEX", "RGB", "HSL", "OKLCH", "RGBA"];
  /** One choice of three, where the library keeps two settings. */
  function look(i: number) {
    if (i === 0) return app.setting("followSystemTheme", true);
    return app.edit([{ op: "setting", key: "followSystemTheme", value: false }, { op: "setting", key: "theme", value: i === 1 ? "light" : "dark" }]);
  }
  async function restore() {
    if (!(await app.confirm("استعادة نسخة احتياطية", "تحل النسخة محل كل ما في مكتبتك، بعد حفظ نسخة من مكتبتك الحالية", true, "استعادة"))) return;
    try {
      const s = await ipc.backupRestore();
      if (!s) return;
      app.set(s);
      app.toast("استُعيدت النسخة الاحتياطية");
    } catch (e) { app.fail(e); }
  }
</script>

<Sheet title={t("الإعدادات")} onclose={() => (app.settingsOpen = false)} width={520}>
  <section class="card about" aria-label="PickerHub">
    <div class="name">
      <img src={mark} alt="" width="42" height="42" />
      <div>
        <strong>PickerHub</strong>
        <span class="muted">{t("الإصدار {0}", app.version)}</span>
      </div>
    </div>
    <UpdateCheck />
  </section>

  <section>
    <h3 class="eyebrow">{t("المظهر واللغة")}</h3>
    <div class="card">
      <div class="line"><span>{t("اللغة")}</span><Choice options={["العربية", "English"]} value={ws.language === "en" ? 1 : 0} onchange={(i) => app.setting("language", i ? "en" : "ar")} raw label="اللغة" /></div>
      <div class="line"><span>{t("المظهر")}</span><Choice options={["تلقائي", "فاتح", "داكن"]} value={ws.followSystemTheme ? 0 : app.theme === "light" ? 1 : 2} onchange={look} label="المظهر" /></div>
      <Toggle label="تكبير النص" checked={!!ws.comfortableText} onchange={(v) => app.setting("comfortableText", v)} />
      <Toggle label="تقليل الحركة" checked={ws.reduceMotion} onchange={(v) => app.setting("reduceMotion", v)} />
    </div>
  </section>

  <section>
    <h3 class="eyebrow">{t("رمز اللون عند النسخ")}</h3>
    <Choice options={FORMATS} value={FORMATS.indexOf(ws.copyFormat)} onchange={(i) => app.setting("copyFormat", FORMATS[i])} raw wide label="رمز اللون عند النسخ" />
  </section>

  <section>
    <h3 class="eyebrow">{t("لوحة اليوم")}</h3>
    <div class="card">
      <Toggle label="لوحة اليوم داخل ظرف" hint="تفتح الظرف بنفسك مرة كل يوم لترى اللوحة" checked={!!ws.dailyEnvelope} onchange={(v) => app.setting("dailyEnvelope", v)} />
    </div>
  </section>

  <section>
    <h3 class="eyebrow">{t("النسخة الاحتياطية")}</h3>
    <div class="card">
      <button class="act" onclick={() => ipc.backupExport().catch((e) => app.fail(e))}>
        <Icon name="share-2" size={20} /><span>{t("مشاركة نسخة احتياطية")}<small class="muted">{t("كل مكتبتك في ملف واحد، للهاتف والحاسوب")}</small></span>
      </button>
      <button class="act" onclick={restore}>
        <Icon name="upload" size={20} /><span>{t("استعادة نسخة احتياطية")}<small class="muted">{t("من ملف حفظته من هاتف أو حاسوب")}</small></span>
      </button>
    </div>
  </section>

  <p class="muted private"><Icon name="lock" size={16} /><span>{t("يتصل التطبيق بالإنترنت عند ضغط «البحث عن التحديثات» فقط، ولا يخرج شيء من هاتفك إلا ما تشاركه بنفسك.")}</span></p>
</Sheet>

<style>
  section {
    display: grid;
    gap: 8px;
    min-width: 0;
  }
  section + section {
    margin-top: 6px;
  }
  h3 {
    margin: 0;
    padding-inline: 4px;
  }
  .card {
    border: 1px solid var(--line);
    border-radius: 18px;
    background: var(--tint);
    padding: 2px 14px;
  }
  .card > :global(* + *) {
    border-top: 1px solid var(--line);
  }
  .about {
    gap: 14px;
    padding: 14px;
  }
  .card.about > :global(*) {
    border: 0;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .name div {
    display: grid;
  }
  .name strong {
    font-size: var(--text-title);
    font-weight: 700;
    line-height: 1.5;
  }
  .name span {
    font-size: var(--text-label);
  }
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 6px 14px;
    padding-block: 7px;
  }
  .card > :global(.toggle) {
    --tall: 54px;
    min-height: var(--tall);
    padding-block: 6px;
  }
  .act {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    --tall: 62px;
    min-height: var(--tall);
    padding-block: 8px;
    text-align: start;
    cursor: pointer;
  }
  .act span {
    display: grid;
  }
  .act:active {
    opacity: 0.7;
  }
  small {
    font-size: var(--text-label);
    line-height: 1.6;
  }
  .private {
    display: flex;
    gap: 9px;
    margin: 6px 4px 0;
    font-size: var(--text-label);
    line-height: 1.65;
  }
  .private :global(.icon) {
    flex: none;
    margin-top: 4px;
  }
</style>
