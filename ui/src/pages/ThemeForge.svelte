<script lang="ts">
  // Theme Forge: an image in, a color system out. The page reads an image with the same extraction
  // as Image analysis, shows its colors to keep or leave out, and asks Rust to make the theme;
  // after that it shows the theme, which Rust alone changes (src/forge).
  import { untrack } from "svelte";
  import { app } from "../lib/app.svelte";
  import { ipc, superseded } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { images, isImage } from "../lib/images.svelte";
  import { forge, refocus } from "../lib/forge.svelte";
  import { health, newThemeId, themeInput, themeName } from "../lib/forge";
  import type { ImageResult } from "../lib/types";
  import ForgeStart from "../components/ForgeStart.svelte";
  import ForgeDraft from "../components/ForgeDraft.svelte";
  import ForgeTheme from "../components/ForgeTheme.svelte";

  /** Colors read from an image: enough for a page, its text, two brand colors and a state or two,
   *  few enough that each one is a choice the designer can see. */
  const COUNT = 8;

  const themes = $derived(app.ws?.themes ?? []);
  const theme = $derived(themes.find((d) => d.id === forge.themeId) ?? null);

  /** Reads an image. Only the latest read counts: an answer to one that was replaced or cancelled
   *  is dropped, and its preview let go. A read replaced by a newer one, here or in Image analysis,
   *  ends quietly. */
  async function read(run: (ticket: number) => Promise<ImageResult | null>) {
    const ticket = forge.extraction.next();
    forge.busy = true;
    const started = performance.now();
    try {
      const r = await run(ticket);
      if (!forge.extraction.current(ticket)) {
        if (r) URL.revokeObjectURL(r.preview);
        return;
      }
      if (r) {
        app.timed("image-to-theme-colors", started);
        if (forge.draft) URL.revokeObjectURL(forge.draft.result.preview);
        // Largest share first; equal shares keep the engine's order.
        const colors = r.colors.map((c, i) => ({ c, i })).sort((a, b) => b.c.percent - a.c.percent || a.i - b.i).map((x) => x.c);
        // The engine names a pasted picture in the source language; it is kept in the interface's.
        const name = r.name === "صورة ملصقة" ? t("صورة ملصقة") : r.name;
        forge.draft = { result: { ...r, name, colors }, kept: colors.map(() => true), name: themeName(name, t("سمة جديدة")) };
      }
    } catch (e) {
      if (forge.extraction.current(ticket) && !superseded(e)) app.fail(e);
    }
    if (forge.extraction.current(ticket)) forge.busy = false;
  }
  function fromFile(file: File) {
    if (!isImage(file)) return app.fail("اختر صورة واحدة بصيغة PNG أو JPG أو WEBP.");
    if (file.size > 32 << 20) return app.fail("اختر صورة أصغر من 32 ميغابايت.");
    read(async (ticket) => {
      const buffer = await file.arrayBuffer();
      if (!forge.extraction.current(ticket)) return null;
      return ipc.analyzeImage(new Uint8Array(buffer), file.name, COUNT);
    });
  }
  const choose = () => read(() => ipc.analyzeImageFile(COUNT));
  const pasteImage = () => read(() => ipc.pasteImage(COUNT));
  function cancel() {
    // Stops the engine only for this page's own read: it reads one image at a time for every page.
    const reading = forge.busy;
    forge.extraction.cancel();
    forge.busy = false;
    if (reading) ipc.cancelImage().catch((e) => app.fail(e));
  }
  /** A copy of a preview, for this page to keep: Image analysis lets go of its own preview when it
   *  reads another picture. */
  async function ownPreview(url: string): Promise<string> {
    const picture = new Image();
    picture.src = url;
    await picture.decode().catch(() => Promise.reject({ code: "image_unreadable", message: "تعذّر قراءة الصورة." }));
    const canvas = document.createElement("canvas");
    canvas.width = picture.naturalWidth;
    canvas.height = picture.naturalHeight;
    canvas.getContext("2d")!.drawImage(picture, 0, 0);
    const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve));
    if (!blob) throw { code: "image_unreadable", message: "تعذّر قراءة الصورة." };
    return URL.createObjectURL(blob);
  }
  /** The colors Image analysis already found, without reading the picture again. */
  function fromAnalysis() {
    const r = images.result;
    if (r) read(async () => ({ ...r, preview: await ownPreview(r.preview) }));
  }
  /** A small moodboard drawn here: a warm page, dark ink and four brand colors. */
  function example() {
    const image = document.createElement("canvas");
    image.width = 480;
    image.height = 320;
    const ctx = image.getContext("2d")!;
    const blocks: [string, number, number, number, number][] = [
      ["#F3EBDD", 0, 0, 480, 320],
      ["#2B211C", 0, 0, 480, 60],
      ["#C8553D", 24, 84, 200, 120],
      ["#E8B04B", 240, 84, 100, 120],
      ["#7A9E7E", 356, 84, 100, 120],
      ["#4F6D9A", 24, 228, 140, 68],
    ];
    for (const [color, x, y, w, h] of blocks) {
      ctx.fillStyle = color;
      ctx.fillRect(x, y, w, h);
    }
    image.toBlob((blob) => {
      if (blob) fromFile(new File([blob], t("لوحة إلهام") + ".png", { type: "image/png" }));
    });
  }
  /** Text the engine reads as a picture's location: a file URI or an absolute path. */
  const namesFile = (text: string) => text.split(/\r?\n/).some((line) => /^(file:|\/|\\\\|[A-Za-z]:[\\/])/.test(line.trim()));
  function paste(e: ClipboardEvent) {
    const target = e.target as HTMLElement | null;
    if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target?.isContentEditable) return;
    // Dialogs, Settings and this page's own sheets (Export) keep their pastes.
    if (app.dialog || app.settingsOpen || document.querySelector("[aria-modal='true']")) return;
    const data = e.clipboardData;
    const file = [...(data?.files ?? [])][0];
    if (file) {
      e.preventDefault();
      fromFile(file);
      return;
    }
    // Copied text that names no file (a color code, say) is not a picture: it is left alone, and
    // the theme on show stays.
    const text = data?.getData("text/plain") ?? "";
    if (text.trim() && !namesFile(text)) return;
    e.preventDefault();
    pasteImage();
  }
  // An image dropped anywhere in the window while this page is open (components/DropImage.svelte).
  $effect(() => {
    const file = forge.pending;
    if (!file) return;
    forge.pending = null;
    untrack(() => fromFile(file));
  });

  async function generate() {
    const draft = forge.draft;
    if (!draft) return;
    const { source, colors } = themeInput(draft.result, draft.kept);
    if (!colors.length) return app.fail("اختر لوناً واحداً على الأقل لتوليد السمة.");
    const id = newThemeId();
    const name = draft.name.trim() || t("سمة جديدة");
    if (!(await app.edit([{ op: "createTheme", id, name, source, colors }]))) return;
    const made = app.ws?.themes?.find((d) => d.id === id);
    forge.discard();
    forge.themeId = id;
    if (!made) return;
    // The theme replaces the draft: focus goes to its name, not back to the top of the window.
    refocus("#forge-theme-title");
    // A dark picture opens in its dark mode: the designer sees the mode their image is in first.
    forge.mode = made.source.natural === "dark" ? "dark" : "light";
    forge.pair = "";
    // The first pair below target, if any, opens in the matrix with its repairs.
    forge.details = true;
    const failing = health(made).failing;
    if (failing) app.toast("وُلّدت السمة. {0} من الأزواج أقل من التباين المطلوب، وإصلاحها في «التباين».", undefined, [failing]);
    else app.toast("وُلّدت السمة، وكل الأزواج تحقق التباين المطلوب.");
  }
</script>

<svelte:window onpaste={paste} />

{#if forge.draft}
  <ForgeDraft draft={forge.draft} busy={forge.busy} ongenerate={generate} onchoose={choose} oncancel={cancel} ondiscard={() => forge.discard()} />
{:else if theme && !forge.busy}
  <ForgeTheme {theme} />
{:else}
  <ForgeStart
    {themes}
    busy={forge.busy}
    analysis={images.result}
    onchoose={choose}
    onpaste={pasteImage}
    onexample={example}
    onanalysis={fromAnalysis}
    oncancel={cancel}
    onopen={(id) => (forge.themeId = id)}
  />
{/if}
