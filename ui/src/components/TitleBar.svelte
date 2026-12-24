<script lang="ts">
  // The bar is the title bar: its empty space moves the window, and the window actions close the row.
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  import ThemeSwitch from "./ThemeSwitch.svelte";
  // The mark as pixels drawn for each screen density (scripts/icons.py), not as an SVG image:
  // WebKitGTK builds a whole page for an SVG <img>, which held up the first frame by about a second.
  import mark1x from "../assets/mark@1x.png";
  import mark2x from "../assets/mark@2x.png";
  import mark3x from "../assets/mark@3x.png";

  let { onpick }: { onpick: () => void } = $props();
  import { onMount } from "svelte";
  let maximized = $state(false);
  const win = getCurrentWindow();
  onMount(() => {
    // A drag resizes the window many times a second: ask one question at a time, and once more after
    // it if the window changed meanwhile, so the last answer always wins.
    let asking = false;
    let again = false;
    const sync = async () => {
      if (asking) {
        again = true;
        return;
      }
      asking = true;
      try {
        do {
          again = false;
          maximized = await win.isMaximized();
        } while (again);
      } catch {
        // The window is closing.
      } finally {
        asking = false;
      }
    };
    void sync();
    const registration = win.onResized(sync);
    return () => {
      void registration.then((unlisten) => unlisten());
    };
  });
  const modeLabel = $derived(app.sharing ? "مشاركة الشاشة نشطة" : app.ws?.useWaylandScreenSharing ? "العدسة الحية جاهزة للاتصال" : "منتقي النظام");
</script>

<!-- The bar follows the reading direction like the rest of the window: in Arabic the name and the
     eyedropper sit on the right and the window buttons on the left, as Windows, GTK and macOS lay out
     a right-to-left window. -->
<header class="bar glass glass-thin glass-elevated" data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <img src={mark1x} srcset="{mark2x} 2x, {mark3x} 3x" alt="" width="26" height="26" />
    <span class="word" data-tauri-drag-region>PickerHub</span>
  </div>
  <button class="pill pill-accent pick" onclick={onpick} title={t("القطّارة") + " · F8"}>
    <Icon name="color-picker" size={17} />
    <span>{t("القطّارة")}</span>
    <kbd class="code">F8</kbd>
  </button>
  {#if app.portal}
    <!-- Wayland only: which eyedropper F8 opens, and the state of screen sharing. -->
    <button class="pill mode" class:sharing={app.sharing} onclick={() => (app.captureMenu = {})} title={t(modeLabel)} aria-label="{t('وضع الالتقاط')} · {t(modeLabel)}">
      <Icon name="settings" size={16} />
      <span>{t(modeLabel)}</span>
    </button>
  {/if}
  {#if app.ws}<span class="save-state" class:failed={app.saveFailure} aria-live="polite" title={t("حالة المكتبة")}>
    {app.saveFailure ? t("تعذّر حفظ المكتبة") : app.saving ? t("جارٍ الحفظ…") : t("محفوظ محلياً")}
  </span>{/if}
  <div class="grow" data-tauri-drag-region></div>
  <button class="round" disabled={!app.pageSteps?.canUndo && !app.canUndo} onclick={() => app.undo()} title={t("تراجع · Ctrl+Z")} aria-label={t("تراجع · Ctrl+Z")}>
    <Icon name="arrow-back-up" size={17} class="flip-rtl" />
  </button>
  <button class="round" disabled={!app.pageSteps?.canRedo && !app.canRedo} onclick={() => app.redo()} title={t("إعادة · Ctrl+Shift+Z")} aria-label={t("إعادة · Ctrl+Shift+Z")}>
    <Icon name="arrow-forward-up" size={17} class="flip-rtl" />
  </button>
  <ThemeSwitch />
  <span class="sep"></span>
  <button class="win" onclick={() => win.minimize()} aria-label={t("تصغير")}><Icon name="minus" size={16} /></button>
  <button class="win" onclick={() => win.toggleMaximize()} aria-label={t(maximized ? "استعادة حجم النافذة" : "تكبير")}><Icon name={maximized ? "restore" : "square"} size={14} /></button>
  <button class="win close" onclick={() => win.close()} aria-label={t("إغلاق")}><Icon name="x" size={16} /></button>
</header>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 56px;
    margin: 8px 8px 0;
    padding-inline: 12px 8px;
    border-radius: 20px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-inline-end: 8px;
  }
  .word {
    font-family: "Plus Jakarta Sans", sans-serif;
    font-weight: 700;
    font-size: 16px;
    letter-spacing: -0.01em;
  }
  .pick {
    min-height: max(38px, var(--hit));
  }
  .mode {
    min-height: max(38px, var(--hit));
    padding-inline: 12px;
    font-size: var(--text-caption);
    font-weight: 500;
    color: var(--muted);
  }
  .mode.sharing {
    color: var(--ink);
    border-color: var(--color-brand);
  }
  .mode.sharing :global(svg) {
    color: var(--accent-text);
  }
  /* On the yellow button the keycap is a shade of its ink, not the theme's keycap. */
  .pick kbd {
    background: rgb(17 17 17 / 0.12);
    border-color: rgb(17 17 17 / 0.16);
    color: var(--color-brand-ink);
  }
  .save-state {
    font-size: var(--text-caption);
    color: var(--muted);
    white-space: nowrap;
  }
  .save-state.failed {
    color: var(--danger);
    font-weight: 600;
  }
  @media (max-width: 760px) {
    .save-state {
      display: none;
    }
  }
  .grow {
    flex: 1;
    align-self: stretch;
  }
  .sep {
    width: 1px;
    height: 22px;
    background: var(--line);
    margin-inline: 4px;
  }
  .win {
    all: unset;
    display: grid;
    place-items: center;
    width: max(36px, var(--hit));
    height: max(36px, var(--hit));
    border-radius: 10px;
    cursor: pointer;
    color: var(--ink);
    transition: background-color var(--dur-hover) var(--ease-out), color var(--dur-hover) var(--ease-out);
  }
  .win:hover {
    background-color: var(--tint-strong);
  }
  .win.close:hover {
    background: #c42b1c;
    color: white;
  }
  @media (max-width: 640px) {
    .word,
    .mode span {
      display: none;
    }
  }
  /* A narrow window keeps the eyedropper, undo and the window's own buttons; the theme is in Settings. */
  @media (max-width: 520px) {
    .pick span,
    .pick kbd,
    .sep,
    .bar > :global(.switch) {
      display: none;
    }
    .pick {
      padding-inline: 14px;
    }
    .bar {
      gap: 6px;
      padding-inline: 10px 6px;
    }
  }
</style>
