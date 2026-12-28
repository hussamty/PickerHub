<script lang="ts">
  // Drop an image anywhere in the window: Image analysis opens and reads it, unless the page on show
  // is Theme Forge, which turns it into a theme, or Font Finder, which looks at its text. The whole window is the
  // target, so a drop that misses the page's own area is never lost, and every drop of a file or a
  // link is held here: left to itself the WebView would navigate away to show the dropped file.
  // Drags made inside the page (the library's swatches) carry neither and pass through untouched.
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { images } from "../lib/images.svelte";
  import { backdrop } from "../lib/backdrop.svelte";
  import { boards } from "../lib/boards.svelte";
  import { isImage } from "../lib/pictures";
  import { forge } from "../lib/forge.svelte";
  import { fonts } from "../lib/fonts.svelte";
  import { BOARD_PAGE, FONT_PAGE, FORGE_PAGE } from "../lib/tools";
  import Icon from "./Icon.svelte";

  let active = $state(false);

  onMount(() => {
    let depth = 0;
    let idle = 0;
    const kinds = (e: DragEvent) => Array.from(e.dataTransfer?.types ?? []);
    const carriesFiles = (e: DragEvent) => kinds(e).includes("Files");
    const carriesLink = (e: DragEvent) => !carriesFiles(e) && kinds(e).includes("text/uri-list");
    // A confirmation or a prompt is waiting for an answer: nothing behind it changes meanwhile.
    const busy = () => !!app.dialog;
    const end = () => {
      depth = 0;
      active = false;
      clearTimeout(idle);
    };

    const enter = (e: DragEvent) => {
      if (!carriesFiles(e)) return;
      e.preventDefault();
      depth++;
      active = !busy();
    };
    const over = (e: DragEvent) => {
      if (carriesLink(e)) {
        // A dragged link would replace the whole interface; it is refused instead.
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = "none";
        return;
      }
      if (!carriesFiles(e)) return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = busy() ? "none" : "copy";
      active = !busy();
      // dragover repeats while a drag stays over the window; WebKitGTK may never send the last
      // dragleave of a drag that ends elsewhere, so the layer also goes when they stop coming.
      clearTimeout(idle);
      idle = window.setTimeout(end, 350);
    };
    const leave = (e: DragEvent) => {
      if (!carriesFiles(e)) return;
      depth = Math.max(0, depth - 1);
      if (!depth) end();
    };
    const drop = (e: DragEvent) => {
      if (carriesLink(e)) {
        e.preventDefault();
        return;
      }
      if (!carriesFiles(e)) return;
      e.preventDefault();
      end();
      if (busy()) return;
      const files = Array.from(e.dataTransfer?.files ?? []);
      if (app.page === BOARD_PAGE && files.some(isImage)) {
        app.settingsOpen = false;
        boards.pending = files;
        return;
      }
      const file = files.find(isImage);
      if (!file) {
        app.fail("اختر صورة بصيغة PNG أو JPG أو WEBP أو AVIF أو SVG أو GIF أو BMP.");
        return;
      }
      app.settingsOpen = false;
      if (app.page === FORGE_PAGE) forge.pending = file;
      else if (app.page === FONT_PAGE) fonts.pending = file;
      else if (app.page === 2 && backdrop.kind === "picture") backdrop.pending = file;
      else {
        images.pending = file;
        app.page = 3;
      }
    };
    const escape = (e: KeyboardEvent) => e.key === "Escape" && end();

    const options = { capture: true };
    addEventListener("dragenter", enter, options);
    addEventListener("dragover", over, options);
    addEventListener("dragleave", leave, options);
    addEventListener("drop", drop, options);
    addEventListener("dragend", end, options);
    addEventListener("keydown", escape, options);
    return () => {
      clearTimeout(idle);
      removeEventListener("dragenter", enter, options);
      removeEventListener("dragover", over, options);
      removeEventListener("dragleave", leave, options);
      removeEventListener("drop", drop, options);
      removeEventListener("dragend", end, options);
      removeEventListener("keydown", escape, options);
    };
  });
</script>

{#if active}
  <div class="drop" aria-hidden="true">
    <div class="note glass glass-thick glass-floating">
      <Icon name="photo" size={20} />
      <span>{app.page === FORGE_PAGE ? t("أفلت الصورة لإنشاء مظهر منها") : app.page === FONT_PAGE ? t("أفلت الصورة لمعرفة خطها") : t("أفلت الصورة لاستخراج ألوانها")}</span>
    </div>
  </div>
{/if}

<style>
  /* Over the page and its sheets, under the toasts and the cursor; it never takes the pointer, so
     the drag events keep reaching the window. */
  .drop {
    position: fixed;
    inset: 0;
    z-index: calc(var(--z-sheet) + 1);
    display: grid;
    place-items: center;
    padding: 12px;
    background: var(--scrim);
    pointer-events: none;
    animation: drop-in var(--dur-menu) var(--ease-out);
  }
  .drop::before {
    content: "";
    position: absolute;
    inset: 12px;
    border: 2px dashed var(--accent-stroke);
    border-radius: var(--radius-pane);
  }
  .note {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 20px;
    border-radius: 999px;
    font-size: var(--text-lead);
    font-weight: 500;
  }
  .note :global(.icon) {
    color: var(--accent-text);
  }
  @keyframes drop-in {
    from {
      opacity: 0;
    }
  }
</style>
