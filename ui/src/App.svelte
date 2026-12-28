<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { app } from "./lib/app.svelte";
  import { ipc } from "./lib/ipc";
  import { t } from "./lib/i18n";
  import ForgeSteps from "./components/ForgeSteps.svelte";
  import { FONT_PAGE, FORGE_PAGE, TOOLS } from "./lib/tools";
  import { followLook } from "./lib/look.svelte";
  import { pick } from "./lib/pick";
  import { editsText } from "./lib/modality";
  import { listen } from "@tauri-apps/api/event";
  import type { Snapshot } from "./lib/types";
  import TitleBar from "./components/TitleBar.svelte";
  import BottomBar from "./components/BottomBar.svelte";
  import Spine from "./components/Spine.svelte";
  import Toasts from "./components/Toasts.svelte";
  import Dialogs from "./components/Dialogs.svelte";
  import CaptureOptions from "./components/CaptureOptions.svelte";
  import Settings from "./components/Settings.svelte";
  import HandCursor from "./components/HandCursor.svelte";
  import CommandPalette from "./components/CommandPalette.svelte";
  import DropImage from "./components/DropImage.svelte";
  import ImportSheet from "./components/ImportSheet.svelte";
  import Matrix from "./components/Matrix.svelte";
  import PageTitle from "./components/PageTitle.svelte";
  import ProjectSearch from "./components/ProjectSearch.svelte";
  import CodeSheet from "./components/CodeSheet.svelte";
  let commandsOpen = $state(false);
  import Picker from "./pages/Picker.svelte";
  import Library from "./pages/Library.svelte";
  import Contrast from "./pages/Contrast.svelte";
  import Images from "./pages/Images.svelte";
  import Gradients from "./pages/Gradients.svelte";
  import History from "./pages/History.svelte";
  import Daily from "./pages/Daily.svelte";
  import Moodboard from "./pages/Moodboard.svelte";
  import Projects from "./pages/Projects.svelte";
  import ThemeForge from "./pages/ThemeForge.svelte";
  import { forge } from "./lib/forge.svelte";

  // Font Finder, the ninth, is loaded when it is first shown (loadFontFinder).
  const pages = [Picker, Library, Contrast, Images, Gradients, History, Daily, ThemeForge, null, Moodboard, Projects];
  // Font Finder's code stays out of the app's start: it loads, once, the first time it is opened.
  let fontFinder: Promise<typeof import("./pages/FontFinder.svelte")> | undefined;
  const loadFontFinder = () => (fontFinder ??= import("./pages/FontFinder.svelte"));
  /** Tools where a color is judged by eye: their background is plain, so it lends the color nothing. */
  const NEUTRAL = [0, 2, 3, 4];
  let ready = $state(false);

  // The first questions go out while the shell is still being built, so Rust answers them while
  // Svelte lays out the title bar and the navigation instead of after.
  const booting = ipc.boot();
  ipc
    .capturePortal()
    .then((v) => (app.portal = v))
    .catch(() => {});
  ipc
    .sharing()
    .then((v) => (app.sharing = v))
    .catch(() => {});

  onMount(async () => {
    const media = matchMedia("(prefers-color-scheme: dark)");
    app.systemDark = media.matches;
    media.addEventListener("change", (e) => (app.systemDark = e.matches));
    try {
      const boot = await booting;
      app.set(boot);
      app.platform = boot.platform;
      app.session = boot.session;
      app.version = boot.version;
      app.preview = boot.preview;
      app.restoreSession(boot.profile);
      if (boot.preview) app.page = 6;
      if (boot.recoveryNotice) app.toast(boot.recoveryNotice);
    } catch (e) {
      app.fail(e);
    }
    ready = true;
    app.timed("launch-to-workbench", 0, true);
    // Picks started from the tray or the global shortcut report back here.
    type Picked = { hex: string; copied: string | null; snapshot: Snapshot };
    listen<Picked>("picked", (e) => {
      app.set(e.payload.snapshot);
      app.toast(e.payload.copied ? "نُسخ {0}" : "{0}", e.payload.hex, [e.payload.copied ?? e.payload.hex]);
    });
    listen("pick-cancelled", () => app.toast("أُلغي الالتقاط"));
    listen<boolean>("sharing", (e) => {
      app.sharing = e.payload;
      app.toast(e.payload ? "مشاركة الشاشة نشطة" : "توقفت مشاركة الشاشة");
    });
    listen("save-failed", (e) => app.fail(e.payload));
    listen("pick-failed", (e) => app.fail(e.payload));
    listen("open-settings", () => (app.settingsOpen = true));
    // Show the window as soon as the workbench is laid out and its fonts are in, so the first frame
    // is the finished page. (Waiting for an animation frame instead cost a fixed 120 ms: WebKitGTK
    // runs none for a window that is not shown yet.) The timeout stays as a backstop.
    // Rust shows it (show_window), so the tray's Show/Hide item learns of it in the same step; the
    // tray's words follow once it is up, and again whenever the language changes (below).
    let shown = false;
    const show = () => {
      if (!shown) {
        shown = true;
        void ipc
          .showWindow()
          .catch(() => {})
          .finally(() => (windowShown = true));
      }
    };
    setTimeout(show, 120);
    await tick();
    // Laying the page out now starts loading the fonts it uses; fonts.ready waits for them.
    void document.body.offsetHeight;
    await document.fonts.ready;
    show();
  });

  followLook();
  // The window itself is painted the canvas color, wherever the page has not drawn yet: before the
  // first frame and in the strip a resize uncovers. Otherwise it is the web view's default white.
  $effect(() => {
    void app.theme;
    if (!ready) return;
    const canvas = getComputedStyle(document.documentElement).getPropertyValue("--canvas").trim();
    untrack(() => ipc.windowCanvas(canvas).catch(() => {}));
  });

  // The tray speaks the interface's language. Keyed on the language alone: every library edit
  // replaces the snapshot, and relabelling the tray on each one would be wasted work.
  let windowShown = $state(false);
  const language = $derived(app.language);
  $effect(() => {
    void language;
    if (!ready || !windowShown) return;
    untrack(() =>
      ipc
        .trayLabels({ pick: t("التقاط لون"), show: t("إظهار PickerHub"), hide: t("إخفاء PickerHub"), settings: t("الإعدادات"), quit: t("إنهاء PickerHub") })
        .catch(() => {}),
    );
  });
  // The global shortcut follows its settings; a refused binding is reported, not fatal.
  // Keyed on the three settings alone: every edit replaces the library snapshot, and re-binding
  // on each one would ask the Wayland portal for consent again and again. Bound once the window is
  // up, so it stays out of the way of the first frame.
  const shortcutKey = $derived(app.ws ? `${app.ws.globalShortcut}|${app.ws.shortcut}|${app.ws.quickPick}` : "");
  $effect(() => {
    const key = shortcutKey;
    if (!ready || !windowShown || !key) return;
    const [enabled, shortcut, quick] = key.split("|");
    ipc.applyShortcut(enabled === "true", shortcut, quick === "true").catch((e) => app.fail(e));
  });

  // The session (tool, filters, drafts) is written a moment after it settles, not on every slider step.
  $effect(() => {
    if (!ready) return;
    void JSON.stringify([app.page, app.paletteId, app.libraryFilters, app.tools, app.contrastFg, app.contrastBg, app.recentCommands, forge.session()]);
    const timer = setTimeout(() => app.saveSession(), 300);
    return () => clearTimeout(timer);
  });
  let scroller = $state<HTMLElement>();
  $effect(() => {
    const page = app.page;
    if (ready && scroller) scroller.scrollTop = app.scrollPositions[page] ?? 0;
  });

  // Shortcuts match the physical key (e.code) as well as the character, so they work under Arabic
  // and other layouts where the digit row or K, Z and Y type different characters.
  const pressed = (e: KeyboardEvent, key: string, code: string) => e.key.toLowerCase() === key || e.code === code;
  function keys(e: KeyboardEvent) {
    const command = e.ctrlKey || e.metaKey;
    if (command && pressed(e, "k", "KeyK")) {
      e.preventDefault();
      commandsOpen = !commandsOpen;
      return;
    }
    // Ctrl+1 … Ctrl+9 open the tools in the order of the navigation; Ctrl+, opens Settings.
    const modal = !!app.dialog || app.settingsOpen || commandsOpen || !!app.captureMenu;
    if (command && !e.altKey && !modal) {
      // 1 to 9, then 0 for the tenth, as the keys lie.
      const digit = /^Digit([0-9])$/.exec(e.code)?.[1] ?? (/^[0-9]$/.test(e.key) ? e.key : "");
      const tool = digit === "0" ? 9 : Number(digit) - 1;
      if (digit && tool < TOOLS.length) {
        e.preventDefault();
        app.page = tool;
        return;
      }
      if (!e.shiftKey && pressed(e, ",", "Comma")) {
        e.preventDefault();
        app.settingsOpen = true;
        return;
      }
    }
    // A text field has its own undo. A slider has none, so Ctrl+Z after a drag is the page's.
    const typing = editsText(e.target);
    if (e.key === "F8") {
      e.preventDefault();
      pick();
      return;
    }
    if (e.ctrlKey && pressed(e, "y", "KeyY") && !typing) {
      e.preventDefault();
      app.redo();
      return;
    }
    if (command && pressed(e, "z", "KeyZ") && !typing) {
      e.preventDefault();
      e.shiftKey ? app.redo() : app.undo();
    }
  }
</script>

<svelte:window onpagehide={() => app.saveSession()} onbeforeunload={() => app.saveSession()} onkeydown={keys} />
<svelte:document onvisibilitychange={() => document.hidden && app.saveSession()} />

<div class="room shell" class:neutral={app.ws?.neutralCanvas || NEUTRAL.includes(app.page)} class:pinned={app.ws?.pinnedNavigation}>
  <TitleBar onpick={pick} />
  {#if ready && app.ws}
    {@const Page = pages[app.page]}
    <main class="scroll" bind:this={scroller} onscroll={() => {app.scrollPositions[app.page]=scroller?.scrollTop ?? 0;}}>
      <div class="page">
        {#if app.compact}
          <header class="title short"><PageTitle title={t(TOOLS[app.page].title)} about={t(TOOLS[app.page].about)} /></header>
        {:else}
          <header class="title">
            <h1>{t(TOOLS[app.page].title)}</h1>
            {#if app.page === FORGE_PAGE}<ForgeSteps />{:else}<p class="muted">{t(TOOLS[app.page].about)}</p>{/if}
          </header>
        {/if}
        {#key app.page}
          <div class="body page-enter">
            {#if app.page === FONT_PAGE}
              {#await loadFontFinder() then { default: FontFinder }}<FontFinder />{/await}
            {:else}<Page />{/if}
          </div>
        {/key}
      </div>
    </main>
    {#if app.compact}<BottomBar />{:else}<Spine />{/if}
  {/if}
</div>
{#if app.saveFailure}
  <div class="recovery glass glass-thick glass-elevated" role="alert">
    <strong>{t("تعذّر حفظ المكتبة")}</strong>
    <button class="pill pill-accent" onclick={() => app.recoverSave()}>{t("إعادة المحاولة")}</button>
    <button class="pill" onclick={() => ipc.backupExport().catch((e) => app.fail(e))}>{t("تنزيل نسخة احتياطية")}</button>
    <button class="pill pill-quiet" onclick={async () => { if (await app.confirm("تجاهل التعديل غير المحفوظ؟", undefined, true, "تجاهل التعديل")) await app.recoverSave(true); }}>{t("تجاهل التعديل")}</button>
  </div>
{/if}
<Toasts />
<CaptureOptions />
{#if app.searching && app.ws}<ProjectSearch />{/if}
{#if app.settingsOpen && app.ws}<Settings />{/if}
<!-- Last: a confirmation or prompt opens over the sheet that asked for it (Settings, Capture options). -->
<Dialogs />
{#if commandsOpen && app.ws}<CommandPalette onclose={() => commandsOpen=false}/>{/if}
{#if app.ws}<DropImage />{/if}
{#if app.importing && app.palette}<ImportSheet found={app.importing} into={app.palette} onclose={() => (app.importing = null)} />{/if}
{#if app.matrix}<Matrix name={app.matrix.name} colors={app.matrix.colors} onclose={() => (app.matrix = null)} />{/if}
{#if app.code}<CodeSheet name={app.code.name} colors={app.code.colors} onclose={() => (app.code = null)} />{/if}
{#if app.ws?.customCursor}<HandCursor />{/if}

<style>
  .recovery {
    position: fixed;
    bottom: 16px;
    inset-inline-start: 16px;
    z-index: var(--z-sheet);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 12px 12px 12px 16px;
    border-color: var(--danger);
  }
  .recovery strong {
    color: var(--danger);
    font-weight: 600;
    margin-inline-end: 4px;
  }
  .shell.neutral {
    background: var(--canvas);
  }
  .shell {
    position: relative;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
  main {
    flex: 1;
    min-height: 0;
    overflow-x: hidden;
  }
  .page {
    max-width: 1180px;
    margin: 0 auto;
    /* The spine sits on the leading edge: the right in Arabic, the left in English. */
    padding-block: 20px 40px;
    padding-inline: 68px 28px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .pinned .page {
    padding-inline-start: 252px;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .title {
    display: flex;
    align-items: baseline;
    gap: 4px 16px;
    flex-wrap: wrap;
  }
  h1 {
    margin: 0;
    font-size: var(--text-display);
    font-weight: 600;
    line-height: 1.3;
  }
  :global(:lang(en)) h1 {
    letter-spacing: -0.012em;
  }
  .title p {
    margin: 0;
    font-size: var(--text-label);
  }
  .title.short {
    flex-wrap: nowrap;
    align-items: center;
    gap: 10px;
  }
  /* The bottom bar takes the side bar's place, and the page its room. A page's dock (Dock.svelte) comes to rest where
     it floats. */
  @media (max-width: 760px) {
    .shell {
      --bar: 65px;
    }
    .page,
    .pinned .page {
      box-sizing: border-box;
      min-height: 100%;
      padding: 10px 16px calc(91px + env(safe-area-inset-bottom));
      gap: 12px;
    }
    .page:has(:global(.dock)) {
      padding-bottom: calc(75px + env(safe-area-inset-bottom));
    }
    .body {
      flex: 1;
      gap: 14px;
    }
  }
</style>
