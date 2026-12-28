<script lang="ts" module>
  // The section shown when Settings opens again: where the person left it this session.
  let remembered = 0;
</script>

<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { collection } from "../lib/collection.svelte";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import Sheet from "./Sheet.svelte";
  import Toggle from "./Toggle.svelte";
  import Choice from "./Choice.svelte";
  import Icon from "./Icon.svelte";
  import UpdateCheck from "./UpdateCheck.svelte";
  let space = $state<{ used: number; limit: number; unused: number } | null>(null);
  ipc.boardUsage().then((v) => (space = v)).catch(() => {});
  async function tidy() {
    if (!(await app.confirm("حذف الصور غير المستخدمة", "لن يعيدها التراجع بعد ذلك.", true, "حذفها الآن"))) return;
    try {
      const freed = await ipc.boardTidy();
      space = await ipc.boardUsage();
      app.toast("وُفّرت مساحة {0} ميغابايت", undefined, [(freed / 1048576).toFixed(1)]);
    } catch (e) { app.fail(e); }
  }

  const ws = $derived(app.ws!);
  let limit = $state(app.ws?.limit ?? 32);

  // Closing to the tray is offered only where a tray icon exists to bring the window back.
  let tray = $state(false);
  ipc.trayAvailable().then((v) => (tray = v)).catch(() => {});
  async function exportBackup() {
    try {
      if (await ipc.backupExport()) app.toast("حُفظ الملف");
    } catch (e) {
      app.fail(e);
    }
  }
  async function restore() {
    if (!(await app.confirm("استعادة نسخة احتياطية", "تحل النسخة محل كل ما في مكتبتك، بعد حفظ نسخة من مكتبتك الحالية", true, "استعادة"))) return;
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
      { id: "daily", label: "لوحة اليوم", icon: "sparkles" },
      { id: "boards", label: "لوحات الإلهام", icon: "layout-board" },
      { id: "library", label: "المكتبة على هذا الجهاز", icon: "folder" },
      { id: "updates", label: "التحديثات", icon: "refresh" },
      { id: "support", label: "المساعدة وحل المشكلات", icon: "history" },
    ].filter((s) => s !== null),
  );
  let current = $state(remembered);
  $effect(() => {
    if (current >= sections.length) current = 0;
    remembered = current;
  });
  const section = $derived(sections[current]?.id ?? "appearance");

  // Every section opens at its top, in the same fixed frame. While more of it lies below the frame,
  // its lower edge fades, which reads even where the system scrollbar only shows during a scroll.
  let panel: HTMLElement;
  let more = $state(false);
  const measure = () => (more = !!panel && panel.scrollTop + panel.clientHeight < panel.scrollHeight - 2);
  $effect(() => {
    void section;
    if (!panel) return;
    panel.scrollTop = 0;
    requestAnimationFrame(measure);
  });
  // A setting can add rows to its section (the shortcut, the HEX options): look again after each.
  $effect(() => {
    void ws;
    requestAnimationFrame(measure);
  });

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

<svelte:window onresize={measure} />

<Sheet title={t("الإعدادات")} onclose={() => (app.settingsOpen = false)} width={720} height={560}>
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

    <div class="panel scroll" class:more id="settings-panel" role="tabpanel" aria-labelledby="settings-tab-{section}" tabindex="-1" bind:this={panel} onscroll={measure}>
      {#if section === "appearance"}
        <div class="line"><span>{t("اللغة")}</span>
          <Choice options={["العربية", "English"]} value={ws.language === "en" ? 1 : 0} onchange={(i) => app.setting("language", i ? "en" : "ar")} raw label="اللغة" />
        </div>
        <Toggle label="مثل مظهر الجهاز" checked={ws.followSystemTheme} onchange={(v) => app.setting("followSystemTheme", v)} />
        <div class="line" class:inactive={ws.followSystemTheme}><span>{t("المظهر")}</span>
          <Choice options={["داكن", "فاتح"]} value={app.theme === "light" ? 1 : 0} disabled={ws.followSystemTheme} onchange={(i) => app.setting("theme", i ? "light" : "dark")} label="المظهر" />
        </div>
        <Toggle label="تكبير النص" checked={!!ws.comfortableText} onchange={(value) => app.setting("comfortableText", value)} />
        <Toggle label="تقليل الحركة" checked={ws.reduceMotion} onchange={(v) => app.setting("reduceMotion", v)} />
        <Toggle label="تقليل شفافية الواجهة" checked={ws.reduceTransparency} onchange={(v) => app.setting("reduceTransparency", v)} />
        <Toggle label="خلفية سادة" hint="خلفية بلا ألوان في كل الصفحات، لتحكم على اللون بدقة." checked={!!ws.neutralCanvas} onchange={(value) => app.setting("neutralCanvas", value)} />
        <Toggle label="إبقاء قائمة الأدوات مفتوحة" checked={!!ws.pinnedNavigation} onchange={(value) => app.setting("pinnedNavigation", value)} />
        <Toggle label="مؤشر يد خاص بالتطبيق" checked={!!ws.customCursor} onchange={(value) => app.setting("customCursor", value)} />
        <Toggle label="تأثير الزجاج الكامل" hint="ضبابية خلف النوافذ الزجاجية، وقد تُبطئ الأجهزة الضعيفة" checked={!!ws.fullGlass} onchange={(v) => app.setting("fullGlass", v)} />
      {:else if section === "daily"}
        <Toggle label="لوحة اليوم داخل ظرف" hint="تفتح الظرف بنفسك مرة كل يوم لترى اللوحة" checked={!!ws.dailyEnvelope} onchange={(v) => app.setting("dailyEnvelope", v)} />
        {#if collection.weekly}
          <Toggle label="سبع لوحات جديدة كل أسبوع" hint="ملف واحد صغير موقّع من صفحة المشروع على GitHub. لا حساب ولا معرّف، ولا يُرسل شيء عنك أو عن مكتبتك. يرى GitHub عنوان جهازك على الإنترنت كما في أي تنزيل." checked={ws.weeklyPalettes === "on"} onchange={(v) => collection.setWeekly(v)} />
        {:else}
          <p class="muted small">{t("كل اللوحات مضمّنة في التطبيق، ولا يتصل هذا الإصدار بالشبكة لأجلها.")}</p>
        {/if}
      {:else if section === "boards"}
        {#if space}
          <div class="line"><span>{t("صور لوحات الإلهام")}<br /><span class="muted small">{t("تُحفظ بجانب مكتبتك: {0} من {1} ميغابايت", (space.used / 1048576).toFixed(space.used < 10485760 ? 1 : 0), Math.round(space.limit / 1048576))}</span></span></div>
          <div class="line"><span>{t("صور غير مستخدمة")}<br /><span class="muted small">{t(space.unused ? "{0} ميغابايت. تُحذف وحدها بعد شهر، ويمكنك حذفها الآن." : "لا شيء", (space.unused / 1048576).toFixed(1))}</span></span>
            <button class="pill" disabled={!space.unused} onclick={tidy}>{t("حذفها الآن")}</button></div>
        {/if}
      {:else if section === "window"}
        <Toggle label="إبقاء التطبيق يعمل بعد إغلاق النافذة" hint="يبقى في شريط النظام، وتنهيه من قائمة أيقونته" checked={!!ws.minimizeToTray} onchange={(v) => app.setting("minimizeToTray", v)} />
      {:else if section === "picker"}
        <Toggle label="نسخ اللون تلقائياً بعد الالتقاط" checked={ws.autoCopy} onchange={(v) => app.setting("autoCopy", v)} />
        <div class="line"><span>{t("رمز اللون عند النسخ")}</span>
          <Choice options={COPY_FORMATS} value={COPY_FORMATS.indexOf(ws.copyFormat)} onchange={(i) => app.setting("copyFormat", COPY_FORMATS[i])} raw label="رمز اللون عند النسخ" />
        </div>
        {#if ws.copyFormat === "HEX"}
          <Toggle label="أحرف HEX كبيرة" checked={ws.hexUppercase} onchange={(v) => app.setting("hexUppercase", v)} />
          <Toggle label="إظهار علامة #" checked={ws.hexPrefix} onchange={(v) => app.setting("hexPrefix", v)} />
        {/if}
        <Toggle label="اختصار عام من أي نافذة" checked={ws.globalShortcut} onchange={(v) => app.setting("globalShortcut", v)} />
        {#if ws.globalShortcut}
          <div class="line"><span>{t("الاختصار")}</span>
            <Choice options={SHORTCUTS} value={SHORTCUTS.indexOf(ws.shortcut)} onchange={(i) => app.setting("shortcut", SHORTCUTS[i])} raw label="الاختصار" />
          </div>
          <Toggle label="التقاط سريع" hint="ينسخ اللون فوراً دون فتح النافذة" checked={ws.quickPick} onchange={(v) => app.setting("quickPick", v)} />
        {/if}
        {#if app.platform === "linux" && app.session === "wayland"}
          <Toggle label="العدسة المكبّرة عبر مشاركة الشاشة" hint="تكبير مباشر وتنقّل بين النوافذ أثناء الالتقاط" checked={ws.useWaylandScreenSharing} onchange={(v) => app.setting("useWaylandScreenSharing", v)} />
          {#if app.sharing}
            <div class="row"><button class="pill" onclick={() => ipc.stopSharing()}>{t("إنهاء مشاركة الشاشة")}</button></div>
          {/if}
        {/if}
        <div class="keys">
          <h3>{t("اختصارات لوحة المفاتيح")}</h3>
          <dl>
            <div><dt>{t("القطّارة")}</dt><dd><kbd>F8</kbd></dd></div>
            <div><dt>{t("الأوامر")}</dt><dd><kbd>{mac ? "⌘ K" : "Ctrl+K"}</kbd></dd></div>
            <div><dt>{t("فتح أداة")}</dt><dd><kbd>{mac ? "⌘ 1…9, 0" : "Ctrl+1…9, 0"}</kbd></dd></div>
            <div><dt>{t("الإعدادات")}</dt><dd><kbd>{mac ? "⌘ ," : "Ctrl+,"}</kbd></dd></div>
            <div><dt>{t("تراجع")}</dt><dd><kbd>{mac ? "⌘ Z" : "Ctrl+Z"}</kbd></dd></div>
            <div><dt>{t("إعادة")}</dt><dd><kbd>{mac ? "⇧ ⌘ Z" : "Ctrl+Shift+Z"}</kbd></dd></div>
          </dl>
        </div>
      {:else if section === "library"}
        <div class="line"><label for="history-limit">{t("عدد الألوان المحفوظة")}</label>
          <span class="limit">
            <input id="history-limit" class="field code" type="number" min="1" max="256" bind:value={limit} />
            <button class="pill" onclick={() => app.setting("limit", Math.max(1, Math.min(256, Math.round(limit))))}>{t("تطبيق")}</button>
          </span>
        </div>
        <div class="row">
          <button class="pill" onclick={exportBackup}><Icon name="download" size={16} />{t("تنزيل نسخة احتياطية")}</button>
          <button class="pill" onclick={restore}><Icon name="upload" size={16} />{t("استعادة نسخة احتياطية")}</button>
        </div>
      {:else if section === "updates"}
        <UpdateCheck />
        <p class="muted small code">PickerHub {app.version}</p>
      {:else}
        <Toggle label="تسجيل الأخطاء على هذا الجهاز" checked={ws.diagnosticsEnabled} onchange={(v) => app.setting("diagnosticsEnabled", v)} />
        <div class="row">
          <button class="pill" onclick={async () => { try { if (await ipc.supportReport()) app.toast("حُفظ الملف"); } catch (e) { app.fail(e); } }}><Icon name="download" size={16} />{t("حفظ تقرير عن المشكلة")}</button>
        </div>
        <p class="muted small">{t("لا يحتوي التقرير ألوانك ولا صورك ولا أسماء ملفاتك")}</p>
        <p class="muted small code">PickerHub {app.version} · {app.platform}{app.session ? " · " + app.session : ""}</p>
      {/if}
    </div>
  </div>
</Sheet>

<style>
  /* The sheet keeps one size for every section (Sheet height); the tabs stay put and the section
     scrolls inside its own column, with the gutter kept so content never shifts sideways. */
  .layout {
    display: grid;
    grid-template-columns: 196px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    gap: 20px;
    height: 100%;
    min-height: 0;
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
    min-height: 0;
    padding-inline-end: 12px;
    scrollbar-gutter: stable;
    outline: none;
  }
  .panel.more {
    mask-image: linear-gradient(to bottom, #000 calc(100% - 40px), transparent);
  }
  @media (max-width: 720px) {
    .layout {
      grid-template-columns: 1fr;
      grid-template-rows: auto minmax(0, 1fr);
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
