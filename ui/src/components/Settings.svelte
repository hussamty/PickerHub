<script lang="ts" module>
  // The section shown when Settings opens again: where the person left it this session.
  let remembered = 0;
</script>

<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import Sheet from "./Sheet.svelte";
  import Toggle from "./Toggle.svelte";
  import Choice from "./Choice.svelte";
  import Icon from "./Icon.svelte";

  const ws = $derived(app.ws!);
  let limit = $state(app.ws?.limit ?? 32);

  // Updates: only builds made with the release key can update themselves (src-tauri/src/update.rs).
  type Offer = { version: string; current: string; notes: string | null; date: string | null };
  let updates = $state<{ supported: boolean; busy: boolean; checked: boolean; offer: Offer | null }>({ supported: false, busy: false, checked: false, offer: null });
  ipc.updateSupported().then((v) => (updates.supported = v)).catch(() => {});
  // Closing to the tray is offered only where a tray icon exists to bring the window back.
  let tray = $state(false);
  ipc.trayAvailable().then((v) => (tray = v)).catch(() => {});
  async function check() {
    updates.busy = true;
    try {
      updates.offer = await ipc.updateCheck();
      updates.checked = true;
    } catch (e) {
      app.fail(e);
    }
    updates.busy = false;
  }
  async function install() {
    if (!(await app.confirm("تثبيت التحديث", "يُنزَّل الإصدار الجديد ويُتحقق من توقيعه، ثم يُثبَّت ويُعاد تشغيل PickerHub. مكتبتك تبقى كما هي."))) return;
    updates.busy = true;
    try {
      await ipc.updateInstall();
    } catch (e) {
      app.fail(e);
    }
    updates.busy = false;
  }
  async function exportBackup() {
    try {
      if (await ipc.backupExport()) app.toast("حُفظ الملف");
    } catch (e) {
      app.fail(e);
    }
  }
  async function restore() {
    if (!(await app.confirm("استعادة نسخة احتياطية", "تستبدل الاستعادة مكتبتك الحالية وحالة باقة اليوم. تُحفظ نسخة من المكتبة الحالية أولاً."))) return;
    try {
      const s = await ipc.backupRestore();
      if (s) {
        app.set(s);
        app.toast("استُعيدت النسخة الاحتياطية");
      }
    } catch (e) {
      app.fail(e);
    }
  }

  const COPY_FORMATS = ["HEX", "RGB", "HSL", "OKLCH", "RGBA"];
  const SHORTCUTS = ["Ctrl+Shift+P", "Ctrl+Alt+P", "Ctrl+Shift+C"];
  const mac = $derived(app.platform === "macos");
  const sections = $derived(
    [
      { id: "appearance", label: "المظهر والحركة", icon: "sun" },
      tray ? { id: "window", label: "النافذة", icon: "square" } : null,
      { id: "picker", label: "القطّارة", icon: "color-picker" },
      { id: "library", label: "المكتبة المحلية", icon: "folder" },
      { id: "updates", label: "التحديثات", icon: "refresh" },
      { id: "support", label: "الدعم والتشخيص", icon: "history" },
    ].filter((s) => s !== null),
  );
  let current = $state(remembered);
  $effect(() => {
    if (current >= sections.length) current = 0;
    remembered = current;
  });
  const section = $derived(sections[current]?.id ?? "appearance");

  let tabs: HTMLElement;
  function tabKeys(e: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    const next = step === undefined ? (e.key === "Home" ? 0 : e.key === "End" ? sections.length - 1 : -1) : (current + step + sections.length) % sections.length;
    if (next < 0) return;
    e.preventDefault();
    current = next;
    requestAnimationFrame(() => tabs.querySelectorAll<HTMLElement>("[role=tab]")[next]?.focus());
  }
</script>

<Sheet title={t("الإعدادات")} onclose={() => (app.settingsOpen = false)} width={720}>
  <div class="layout">
    <div class="tabs" role="tablist" aria-orientation="vertical" aria-label={t("الإعدادات")} bind:this={tabs}>
      {#each sections as s, i (s.id)}
        <button
          role="tab"
          id="settings-tab-{s.id}"
          aria-selected={i === current}
          aria-controls="settings-panel"
          tabindex={i === current ? 0 : -1}
          class:on={i === current}
          onclick={() => (current = i)}
          onkeydown={tabKeys}
        >
          <Icon name={s.icon} size={17} /><span>{t(s.label)}</span>
        </button>
      {/each}
    </div>

    <div class="panel" id="settings-panel" role="tabpanel" aria-labelledby="settings-tab-{section}" tabindex="-1">
      {#if section === "appearance"}
        <div class="line"><span>{t("اللغة")}</span>
          <Choice options={["العربية", "English"]} value={ws.language === "en" ? 1 : 0} onchange={(i) => app.setting("language", i ? "en" : "ar")} raw label="اللغة" />
        </div>
        <Toggle label="اتباع مظهر النظام" checked={ws.followSystemTheme} onchange={(v) => app.setting("followSystemTheme", v)} />
        <div class="line" class:inactive={ws.followSystemTheme}><span>{t("المظهر")}</span>
          <Choice options={["داكن", "فاتح"]} value={app.theme === "light" ? 1 : 0} disabled={ws.followSystemTheme} onchange={(i) => app.setting("theme", i ? "light" : "dark")} label="المظهر" />
        </div>
        <Toggle label="تكبير النص" checked={!!ws.comfortableText} onchange={(value) => app.setting("comfortableText", value)} />
        <Toggle label="تقليل الحركة" checked={ws.reduceMotion} onchange={(v) => app.setting("reduceMotion", v)} />
        <Toggle label="تقليل الشفافية" checked={ws.reduceTransparency} onchange={(v) => app.setting("reduceTransparency", v)} />
        <Toggle label="خلفية محايدة" hint="خلفية بلا إضاءة ملوّنة، لمطابقة الألوان بدقة." checked={!!ws.neutralCanvas} onchange={(value) => app.setting("neutralCanvas", value)} />
        <Toggle label="تثبيت قائمة الأدوات" checked={!!ws.pinnedNavigation} onchange={(value) => app.setting("pinnedNavigation", value)} />
        <Toggle label="مؤشر اليد المخصص" hint="يعرض مؤشر PickerHub المصمم فوق الفأرة بدلاً من مؤشر النظام الافتراضي." checked={!!ws.customCursor} onchange={(value) => app.setting("customCursor", value)} />
        <Toggle label="زجاج كامل" hint="تمويه حي خلف كل اللوحات. أجمل على الأجهزة القوية وأبطأ على غيرها." checked={!!ws.fullGlass} onchange={(v) => app.setting("fullGlass", v)} />
      {:else if section === "window"}
        <Toggle label="عند الإغلاق، تصغير إلى شريط النظام" hint="يبقى PickerHub يعمل في الخلفية. أعد فتحه من أيقونة شريط النظام أو بتشغيله مرة أخرى، وأنهِه من «إنهاء PickerHub» في قائمتها." checked={!!ws.minimizeToTray} onchange={(v) => app.setting("minimizeToTray", v)} />
      {:else if section === "picker"}
        <Toggle label="نسخ اللون تلقائياً بعد الالتقاط" checked={ws.autoCopy} onchange={(v) => app.setting("autoCopy", v)} />
        <div class="line"><span>{t("صيغة النسخ")}</span>
          <Choice options={COPY_FORMATS} value={COPY_FORMATS.indexOf(ws.copyFormat)} onchange={(i) => app.setting("copyFormat", COPY_FORMATS[i])} raw label="صيغة النسخ" />
        </div>
        {#if ws.copyFormat === "HEX"}
          <Toggle label="أحرف HEX كبيرة" checked={ws.hexUppercase} onchange={(v) => app.setting("hexUppercase", v)} />
          <Toggle label="تضمين #" checked={ws.hexPrefix} onchange={(v) => app.setting("hexPrefix", v)} />
        {/if}
        <Toggle label="اختصار عام من أي نافذة" checked={ws.globalShortcut} onchange={(v) => app.setting("globalShortcut", v)} />
        {#if ws.globalShortcut}
          <div class="line"><span>{t("الاختصار")}</span>
            <Choice options={SHORTCUTS} value={SHORTCUTS.indexOf(ws.shortcut)} onchange={(i) => app.setting("shortcut", SHORTCUTS[i])} raw label="الاختصار" />
          </div>
          <Toggle label="التقاط سريع" hint="ينسخ الاختصار العام دون تنشيط النافذة" checked={ws.quickPick} onchange={(v) => app.setting("quickPick", v)} />
        {/if}
        {#if app.platform === "linux" && app.session === "wayland"}
          <Toggle label="استخدام عدسة PickerHub عبر مشاركة الشاشة" hint="تستخدم القطّارة العادية منتقي ألوان النظام. فعّل المشاركة للعدسة الحيّة والتبديل بين النوافذ أثناء الالتقاط." checked={ws.useWaylandScreenSharing} onchange={(v) => app.setting("useWaylandScreenSharing", v)} />
          {#if app.sharing}
            <div class="row"><button class="pill" onclick={() => ipc.stopSharing()}>{t("إنهاء مشاركة الشاشة")}</button></div>
          {/if}
        {/if}
        <div class="keys">
          <h3>{t("اختصارات لوحة المفاتيح")}</h3>
          <dl>
            <div><dt>{t("القطّارة")}</dt><dd><kbd>F8</kbd></dd></div>
            <div><dt>{t("الأوامر")}</dt><dd><kbd>{mac ? "⌘ K" : "Ctrl+K"}</kbd></dd></div>
            <div><dt>{t("فتح أداة")}</dt><dd><kbd>{mac ? "⌘ 1…7" : "Ctrl+1…7"}</kbd></dd></div>
            <div><dt>{t("الإعدادات")}</dt><dd><kbd>{mac ? "⌘ ," : "Ctrl+,"}</kbd></dd></div>
            <div><dt>{t("تراجع")}</dt><dd><kbd>{mac ? "⌘ Z" : "Ctrl+Z"}</kbd></dd></div>
            <div><dt>{t("إعادة")}</dt><dd><kbd>{mac ? "⇧ ⌘ Z" : "Ctrl+Shift+Z"}</kbd></dd></div>
          </dl>
        </div>
      {:else if section === "library"}
        <div class="line"><label for="history-limit">{t("عدد العناصر المحفوظة")}</label>
          <span class="limit">
            <input id="history-limit" class="field code" type="number" min="1" max="256" bind:value={limit} />
            <button class="pill" onclick={() => app.setting("limit", Math.max(1, Math.min(256, Math.round(limit))))}>{t("تطبيق")}</button>
          </span>
        </div>
        <div class="row">
          <button class="pill" onclick={exportBackup}><Icon name="download" size={16} />{t("تنزيل نسخة احتياطية")}</button>
          <button class="pill" onclick={restore}><Icon name="upload" size={16} />{t("استعادة نسخة احتياطية")}</button>
        </div>
        <p class="muted small">{t("يبقى السجل على جهازك؛ لا تُرسل أي بيانات تلقائياً.")}</p>
      {:else if section === "updates"}
        {#if updates.supported}
          <div class="row">
            <button class="pill" disabled={updates.busy} onclick={check}><Icon name="refresh" size={16} />{t(updates.busy && !updates.offer ? "جارٍ التحقق…" : "التحقق من التحديثات")}</button>
            {#if updates.offer}
              <button class="pill pill-accent" disabled={updates.busy} onclick={install}>{t("تثبيت {0} وإعادة التشغيل", updates.offer.version)}</button>
            {/if}
          </div>
          <div aria-live="polite">
            {#if updates.offer}
              <p class="small">{t("الإصدار {0} متاح. نسختك {1}.", updates.offer.version, updates.offer.current)}</p>
              {#if updates.offer.notes}<p class="muted small notes" dir="auto">{updates.offer.notes}</p>{/if}
            {:else if updates.checked}
              <p class="muted small">{t("تستخدم أحدث إصدار.")}</p>
            {/if}
          </div>
          <p class="muted small">{t("لا يتصل PickerHub بالشبكة إلا حين تطلب التحقق. يُثبَّت التحديث فقط إذا طابق توقيعه مفتاح المشروع.")}</p>
        {:else}
          <p class="muted small">{t("هذه النسخة لا تحدّث نفسها. نزّل الإصدار الجديد من صفحة المشروع.")}</p>
        {/if}
        <p class="muted small code">PickerHub {app.version}</p>
      {:else}
        <Toggle label="تسجيل الأخطاء والتوقيتات محلياً" checked={ws.diagnosticsEnabled} onchange={(v) => app.setting("diagnosticsEnabled", v)} />
        <div class="row">
          <button class="pill" onclick={async () => { try { if (await ipc.supportReport()) app.toast("حُفظ الملف"); } catch (e) { app.fail(e); } }}><Icon name="download" size={16} />{t("تنزيل تقرير الدعم")}</button>
        </div>
        <p class="muted small">{t("تقرير الدعم لا يتضمن ألوانك أو صورك أو مسارات ملفاتك.")}</p>
        <p class="muted small code">PickerHub {app.version} · {app.platform}{app.session ? " · " + app.session : ""}</p>
      {/if}
    </div>
  </div>
</Sheet>

<style>
  .layout {
    display: grid;
    grid-template-columns: 196px minmax(0, 1fr);
    gap: 20px;
    min-height: 420px;
  }
  .tabs {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-inline-end: 16px;
    border-inline-end: 1px solid var(--line);
  }
  [role="tab"] {
    all: unset;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    padding: 0 12px;
    border-radius: 12px;
    font-size: var(--text-control);
    font-weight: 500;
    color: var(--muted);
    cursor: pointer;
    --focus-offset: -2px;
    transition:
      background-color var(--dur-hover) var(--ease-out),
      color var(--dur-hover) var(--ease-out);
  }
  [role="tab"]:hover {
    background-color: var(--tint);
    color: var(--ink);
  }
  [role="tab"].on {
    background-color: var(--tint-strong);
    color: var(--ink);
  }
  [role="tab"].on :global(.icon) {
    color: var(--accent-text);
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    outline: none;
  }
  @media (max-width: 720px) {
    .layout {
      grid-template-columns: 1fr;
      min-height: 0;
    }
    .tabs {
      flex-direction: row;
      overflow-x: auto;
      padding: 0 0 12px;
      border-inline-end: 0;
      border-bottom: 1px solid var(--line);
    }
    [role="tab"] {
      white-space: nowrap;
    }
  }
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 48px;
  }
  .line.inactive > span {
    color: var(--muted);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding-block: 8px;
  }
  .limit {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .limit input {
    width: 90px;
  }
  .small {
    font-size: var(--text-label);
    margin: 4px 0 0;
  }
  .notes {
    white-space: pre-line;
    max-height: 8em;
    overflow-y: auto;
  }
  .keys {
    margin-top: 12px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  h3 {
    margin: 0 0 8px;
    font-size: var(--text-body);
    font-weight: 600;
  }
  dl {
    margin: 0;
    display: grid;
    gap: 6px;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
</style>
