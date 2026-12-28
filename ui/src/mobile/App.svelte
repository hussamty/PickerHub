<script lang="ts">
  // PickerHub on a phone: the desktop app's own pages, laid out for a narrow screen, around a camera.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, untrack } from "svelte";
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { followLook } from "../lib/look.svelte";
  import { forge } from "../lib/forge.svelte";
  import BottomBar from "../components/BottomBar.svelte";
  import CodeSheet from "../components/CodeSheet.svelte";
  import Dialogs from "../components/Dialogs.svelte";
  import Icon from "../components/Icon.svelte";
  import ImportSheet from "../components/ImportSheet.svelte";
  import Matrix from "../components/Matrix.svelte";
  import PageTitle from "../components/PageTitle.svelte";
  import ProjectSearch from "../components/ProjectSearch.svelte";
  import Toasts from "../components/Toasts.svelte";
  import Contrast from "../pages/Contrast.svelte";
  import Daily from "../pages/Daily.svelte";
  import Gradients from "../pages/Gradients.svelte";
  import History from "../pages/History.svelte";
  import Images from "../pages/Images.svelte";
  import Library from "../pages/Library.svelte";
  import Moodboard from "../pages/Moodboard.svelte";
  import Picker from "../pages/Picker.svelte";
  import Projects from "../pages/Projects.svelte";
  import ThemeForge from "../pages/ThemeForge.svelte";
  import Camera from "./Camera.svelte";
  import Settings from "./Settings.svelte";
  import { CAMERA_PAGE } from "../lib/tools";
  import { PHONE_BAR, PHONE_GROUPS, PHONE_TOOLS } from "./tools";

  const pages = [Picker, Library, Contrast, Images, Gradients, History, Daily, ThemeForge, null, Moodboard, Projects];
  let ready = $state(false);
  let scroller = $state<HTMLElement>();

  app.page = CAMERA_PAGE;
  followLook();
  onMount(async () => {
    const media = matchMedia("(prefers-color-scheme: dark)");
    app.systemDark = media.matches;
    media.addEventListener("change", (e) => (app.systemDark = e.matches));
    try {
      const boot = await ipc.boot();
      app.set(boot);
      app.platform = boot.platform;
      app.version = boot.version;
      app.restoreSession(boot.profile);
      // The camera has no place in the session the pages share: a phone starts with it.
      app.page = CAMERA_PAGE;
      history.replaceState({ first: true }, "");
      history.pushState({ page: app.page }, "");
      if (boot.recoveryNotice) app.toast(boot.recoveryNotice);
    } catch (e) { app.fail(e); }
    ready = true;
  });

  // The page is drawn under the system bars, which take their colors from the theme. The keyboard shortens the page,
  // and the bottom bar gives up its place to what is being typed in.
  let typing = $state(false);
  async function edges() {
    try {
      const { typing: open, ...sizes } = await invoke<Record<"top" | "right" | "bottom" | "left", number> & { typing: boolean }>("phone_edges", { light: app.theme === "light" });
      typing = open;
      for (const [side, size] of Object.entries(sizes)) document.documentElement.style.setProperty(`--edge-${side}`, `${size}px`);
    } catch { /* Without them the page keeps the web view's own insets. */ }
  }
  $effect(() => {
    void app.theme;
    if (ready) untrack(edges);
  });

  // Going back, by gesture or button: first what is open over the page closes, then what is open inside it (a project,
  // a theme), then the pages come back in the order they were visited, and only then does the app leave the screen.
  // An entry before the first page is what lets a sheet opened there close as well: without one, Android would close
  // the app instead.
  let returning = false;
  $effect(() => {
    const page = app.page;
    if (!ready) return;
    untrack(() => {
      scroller?.scrollTo(0, app.scrollPositions[page] ?? 0);
      if (!returning && history.state?.page !== page) history.pushState({ page }, "");
      returning = false;
    });
  });
  function back(e: PopStateEvent) {
    const open = [...document.querySelectorAll<HTMLElement>("[role=menu], [role=dialog]")].at(-1);
    const state = e.state as { page?: number; first?: boolean } | null;
    if (open || app.level || state?.first) {
      const from = app.page;
      if (open) open.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
      else if (app.level) app.level.back();
      else void invoke("phone_leave").catch(() => {});
      // Where the page stayed, its entry is put back; one that changed has its own.
      if (app.page === from) history.pushState({ page: from }, "");
      return;
    }
    const page = Number(state?.page);
    if (!Number.isInteger(page) || page === app.page) return;
    returning = true;
    app.page = page;
  }
  $effect(() => {
    if (!ready) return;
    void JSON.stringify([app.page, app.paletteId, app.libraryFilters, app.tools, app.contrastFg, app.contrastBg, forge.session()]);
    const timer = setTimeout(() => app.saveSession(), 300);
    return () => clearTimeout(timer);
  });
</script>

<svelte:window onpopstate={back} onresize={edges} />
<svelte:document onvisibilitychange={() => document.hidden && app.saveSession()} />

<div class="room shell" class:typing class:neutral={app.ws?.neutralCanvas || [0, 2, 3, 4].includes(app.page)}>
  {#if ready && app.ws}
    {@const tool = PHONE_TOOLS[app.page]}
    {@const Page = pages[app.page]}
    {@const canUndo = app.pageSteps?.canUndo || app.canUndo}
    {@const canRedo = app.pageSteps?.canRedo || app.canRedo}
    <header class="top">
      <PageTitle title={t(tool.title)} about={t(tool.about)} />
      <!-- Only when there is something to take back. -->
      {#if canUndo || canRedo}<button class="round" disabled={!canUndo} onclick={() => app.undo()} aria-label={t("تراجع")}><Icon name="arrow-back-up" size={18} class="flip-rtl" /></button>{/if}
      {#if canRedo}<button class="round" onclick={() => app.redo()} aria-label={t("إعادة")}><Icon name="arrow-forward-up" size={18} class="flip-rtl" /></button>{/if}
      <button class="round" onclick={() => (app.searching = true)} aria-label={t("بحث في كل الألوان")}><Icon name="search" size={18} /></button>
    </header>
    {#if app.page === CAMERA_PAGE}
      <main class="full"><Camera /></main>
    {:else}
      <main class="scroll" bind:this={scroller} onscroll={() => (app.scrollPositions[app.page] = scroller?.scrollTop ?? 0)}>
        {#key app.page}
          <div class="body page-enter">
            {#if Page}<Page />{/if}
          </div>
        {/key}
      </main>
    {/if}
    <BottomBar bar={PHONE_BAR} groups={PHONE_GROUPS} tools={PHONE_TOOLS} />
  {/if}
</div>
{#if app.saveFailure}
  <div class="recovery glass glass-thick glass-opaque" role="alert">
    <strong>{t("تعذّر حفظ المكتبة")}</strong>
    <button class="pill pill-accent" onclick={() => app.recoverSave()}>{t("إعادة المحاولة")}</button>
    <button class="pill" onclick={() => ipc.backupExport().catch((e) => app.fail(e))}>{t("تنزيل نسخة احتياطية")}</button>
  </div>
{/if}
<Toasts />
{#if app.searching && app.ws}<ProjectSearch />{/if}
{#if app.settingsOpen && app.ws}<Settings />{/if}
<Dialogs />
{#if app.importing && app.palette}<ImportSheet found={app.importing} into={app.palette} onclose={() => (app.importing = null)} />{/if}
{#if app.matrix}<Matrix name={app.matrix.name} colors={app.matrix.colors} onclose={() => (app.matrix = null)} />{/if}
{#if app.code}<CodeSheet name={app.code.name} colors={app.code.colors} onclose={() => (app.code = null)} />{/if}

<style>
  .shell {
    /* The bottom bar's height without the phone's own bar (BottomBar.svelte). */
    --bar: 65px;
    position: relative;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    padding-left: var(--edge-left, 0px);
    padding-right: var(--edge-right, 0px);
  }
  @media (max-height: 520px) and (min-width: 560px) {
    .shell {
      --bar: 53px;
    }
  }
  .shell.typing {
    --bar: 0px;
  }
  .shell.typing > :global(.bottom) {
    display: none;
  }
  .shell.neutral {
    background: var(--canvas);
  }
  .top {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    padding-block: calc(var(--edge-top, env(safe-area-inset-top)) + 6px) 8px;
    padding-inline: 18px 14px;
  }
  .top:has(> :global(.round:first-child)) {
    padding-inline-start: 12px;
  }
  main {
    flex: 1;
    min-height: 0;
    overflow-x: hidden;
  }
  .full {
    display: flex;
    /* The view ends where the bar begins. */
    padding-bottom: calc(var(--bar) + var(--edge-bottom, env(safe-area-inset-bottom)));
  }
  .body {
    box-sizing: border-box;
    min-height: 100%;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 4px 16px calc(var(--bar) + 26px + var(--edge-bottom, env(safe-area-inset-bottom)));
  }
  /* The page's dock comes to rest where it floats. */
  .body:has(> :global(.dock)) {
    padding-bottom: calc(var(--bar) + 10px + var(--edge-bottom, env(safe-area-inset-bottom)));
  }
  .shell.typing :global(.dock) {
    display: none;
  }
  .recovery {
    position: fixed;
    inset-inline: 12px;
    bottom: calc(80px + var(--edge-bottom, 0px));
    z-index: var(--z-sheet);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 14px 16px;
    border-color: var(--danger);
  }
  .recovery strong {
    flex-basis: 100%;
    color: var(--danger);
  }
</style>
