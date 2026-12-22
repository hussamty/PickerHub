<script lang="ts">
  // Font Finder: which font a picture's text is set in, and an open one to use instead. The picture
  // and the font files stay in Rust; this page marks regions, corrects the text and shows answers.
  import { onMount, untrack } from "svelte";
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { CHOICE_NAMES, REASONS } from "../lib/fonts";
  import { fonts } from "../lib/fonts.svelte";
  import { refocus } from "../lib/forge.svelte";
  import { isImage } from "../lib/images.svelte";
  import type { FontCandidate, FontScript } from "../lib/types";
  import Icon from "../components/Icon.svelte";
  import Choice from "../components/Choice.svelte";
  import FontStage from "../components/FontStage.svelte";
  import FontResult from "../components/FontResult.svelte";
  import FontLibrary from "../components/FontLibrary.svelte";
  import FontLicense from "../components/FontLicense.svelte";
  import FontCode from "../components/FontCode.svelte";
  import FontApply from "../components/FontApply.svelte";
  import example from "../assets/font-example.png";

  type Open = null | { kind: "library" } | { kind: "license" | "code" | "apply"; candidate: FontCandidate; script: FontScript };
  let sheet = $state.raw<Open>(null);
  const region = $derived(fonts.active);
  const answer = $derived(region?.answer ?? null);
  const script = $derived(answer?.runs[region!.run]?.script ?? "latin");
  const doubtful = $derived(answer?.transcription.origin === "ocr" && answer.transcription.warnings.length > 0);
  const paste = app.platform === "macos" ? "⌘V" : "Ctrl+V";

  // Reading the fonts starts once the page is up: a first visit has them ready by the time a picture
  // is chosen.
  onMount(() => {
    const timer = setTimeout(() => {
      if (!fonts.library && !fonts.indexing) void fonts.refresh(false);
    }, 250);
    return () => clearTimeout(timer);
  });

  async function show(read: Parameters<typeof fonts.open>[0]) {
    await fonts.open(read);
    if (fonts.source) refocus("#font-source-title");
  }
  const choose = () => show(ipc.fontOpenFile);
  const pasteImage = () => show(ipc.fontPaste);
  const capture = () => show(ipc.fontCapture);
  function fromFile(file: File) {
    if (!isImage(file)) return app.fail("اختر صورة واحدة بصيغة PNG أو JPG أو WEBP.");
    if (file.size > 32 << 20) return app.fail("اختر صورة أصغر من 32 ميغابايت.");
    void show(async () => ipc.fontOpen(new Uint8Array(await file.arrayBuffer()), file.name));
  }
  /** The poster on the first screen, read like any other picture. */
  function tryExample() {
    void show(async () => {
      const picture = new Image();
      picture.src = example;
      await picture.decode();
      const canvas = document.createElement("canvas");
      canvas.width = picture.naturalWidth;
      canvas.height = picture.naturalHeight;
      canvas.getContext("2d")!.drawImage(picture, 0, 0);
      const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve));
      if (!blob) throw { code: "image_unreadable", message: "تعذّر قراءة الصورة." };
      return ipc.fontOpen(new Uint8Array(await blob.arrayBuffer()), t("قهوة الصباح") + ".png");
    });
  }
  // A picture dropped in the window, or handed over by another page.
  $effect(() => {
    const given = fonts.pending;
    if (!given) return;
    fonts.pending = null;
    untrack(() => (typeof given === "string" ? void show(() => ipc.fontAdopt(given)) : fromFile(given)));
  });
  $effect(() => {
    if (!fonts.libraryAsked) return;
    fonts.libraryAsked = false;
    sheet = { kind: "library" };
  });
  /** Text that names a file: a file URI or an absolute path. */
  const namesFile = (text: string) => text.split(/\r?\n/).some((line) => /^(file:|\/|\\\\|[A-Za-z]:[\\/])/.test(line.trim()));
  function pasted(e: ClipboardEvent) {
    const target = e.target as HTMLElement | null;
    if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target?.isContentEditable) return;
    if (app.dialog || app.settingsOpen || document.querySelector("[aria-modal='true']")) return;
    const file = [...(e.clipboardData?.files ?? [])][0];
    if (file) {
      e.preventDefault();
      return fromFile(file);
    }
    const text = e.clipboardData?.getData("text/plain") ?? "";
    if (text.trim() && !namesFile(text)) return;
    e.preventDefault();
    void pasteImage();
  }
  function close() {
    fonts.close();
    refocus("#font-start-title");
  }
  const open = (kind: "license" | "code" | "apply") => (candidate: FontCandidate) => (sheet = { kind, candidate, script });
</script>

<svelte:window onpaste={pasted} />

{#snippet library()}
  <button class="pill pill-quiet" onclick={() => (sheet = { kind: "library" })}>
    <Icon name="books" size={16} />
    {#if fonts.indexing && fonts.indexing.total}{t("قراءة الخطوط {0}/{1}", fonts.indexing.done, fonts.indexing.total)}{:else if fonts.library}{t("الخطوط ({0} عائلة)", fonts.library.families)}{:else}{t("الخطوط")}{/if}
  </button>
{/snippet}
{#snippet sources(first: boolean)}
  <button class="pill" class:pill-accent={first} disabled={fonts.opening} onclick={choose}><Icon name="upload" size={16} />{first ? t("اختيار صورة") : t("تغيير الصورة")}</button>
  <button class="pill" disabled={fonts.opening} onclick={pasteImage}><Icon name="copy" size={16} />{t("لصق صورة")}{#if first}<kbd>{paste}</kbd>{/if}</button>
  <button class="pill" disabled={fonts.opening} onclick={capture}><Icon name="screenshot" size={16} />{t("التقاط منطقة نص")}</button>
{/snippet}
{#snippet refused()}
  {#if fonts.refused}<p class="refused" role="alert"><Icon name="alert-triangle" size={16} />{t(fonts.refused.message)}</p>{/if}
{/snippet}

{#if !fonts.source}
  <section class="glass start" aria-labelledby="font-start-title">
    <div class="target">
      <div class="prompt">
        <h2 id="font-start-title" tabindex="-1">{t("أفلت صورة فيها نص")}</h2>
        <p class="muted">{t("حدّد سطراً، وقارن حروفه بخطوطك وبخطوط مفتوحة. يعمل للعربية والإنجليزية، ودون إنترنت.")}</p>
        <div class="row">{@render sources(true)}</div>
        {#if fonts.opening}
          <div class="row" role="status"><span class="progress" aria-hidden="true"></span>{t("جارٍ فتح الصورة…")}<button class="pill" onclick={() => fonts.stopOpening()}>{t("إلغاء")}</button></div>
        {/if}
        {@render refused()}
        <span class="muted small">{t("PNG أو JPG أو WEBP، حتى 32 ميغابايت")}</span>
      </div>
      <button class="example" disabled={fonts.opening} onclick={tryExample}>
        <img src={example} alt="" />
        <span><Icon name="typography" size={16} />{t("تجربة مثال")}</span>
      </button>
    </div>
    <footer>
      <span class="muted small"><Icon name="lock" size={15} />{t("تُحلَّل الصورة على جهازك ولا تُحفظ.")}</span>
      {@render library()}
    </footer>
  </section>
{:else}
  <section class="glass work" aria-label={t("الصورة والنص")}>
    <header>
      <div class="title">
        <h2 id="font-source-title" tabindex="-1" dir="auto" title={fonts.source.name}>{fonts.source.name}</h2>
        <span class="muted code small">{fonts.source.width} × {fonts.source.height}</span>
      </div>
      <div class="row">
        {@render sources(false)}
        <button class="round" onclick={close} title={t("إغلاق الصورة")} aria-label={t("إغلاق الصورة")}><Icon name="x" size={16} /></button>
      </div>
    </header>
    {@render refused()}
    <div class="columns">
      <FontStage />
      <div class="reading">
        {#if fonts.regions.length > 1}
          <div class="regions" role="group" aria-label={t("المناطق المحددة")}>
            {#each fonts.regions as r, i (r.id)}
              <span class="chip" class:on={r === region}>
                <button aria-pressed={r === region} onclick={() => fonts.select(r)} title={r.text || t("المنطقة {0}", i + 1)}><span class="code">{i + 1}</span> <bdi>{r.text || "…"}</bdi></button>
                <button class="drop" onclick={() => fonts.drop(r)} aria-label={t("حذف المنطقة {0}", i + 1)} title={t("حذف المنطقة {0}", i + 1)}><Icon name="x" size={14} /></button>
              </span>
            {/each}
          </div>
        {/if}
        {#if region}
          <div class="field-group">
            <label class="eyebrow" for="font-text">{t("النص في المنطقة")}</label>
            <input
              id="font-text"
              class="field"
              type="text"
              dir="auto"
              autocomplete="off"
              spellcheck="false"
              maxlength="200"
              value={region.text}
              oninput={(e) => fonts.type(region, e.currentTarget.value)}
              onkeydown={(e) => e.key === "Enter" && fonts.analyse(region, 0)}
              placeholder={region.busy && region.typed === null ? t("جارٍ قراءة النص…") : t("اكتب النص كما يظهر في الصورة")}
              aria-describedby="font-text-note"
            />
            <p id="font-text-note" class="small" class:warn={doubtful} class:muted={!doubtful}>
              {#if region.typed !== null}{t("نصّك هو المعتمد في المطابقة.")}
              {:else if doubtful && !answer?.transcription.text}{t(REASONS.noInk)}
              {:else if doubtful}{t("قراءة غير مؤكدة. صحّح أي حرف خاطئ قبل الاعتماد على النتيجة.")}
              {:else}{t("صحّح أي حرف خاطئ: دقة المطابقة من دقة النص.")}{/if}
            </p>
          </div>
          <div class="field-group">
            <span class="eyebrow">{t("لغة النص")}</span>
            <Choice options={CHOICE_NAMES} value={region.choice} onchange={(i) => fonts.choose(region, i)} label="لغة النص" />
          </div>
          <div class="row status">
            {#if region.busy}
              <span class="progress" aria-hidden="true"></span>
              <span role="status">{fonts.indexing?.total ? t("قراءة الخطوط {0}/{1}", fonts.indexing.done, fonts.indexing.total) : t("جارٍ المطابقة…")}</span>
              <button class="pill" onclick={() => fonts.stop(region)}>{t("إلغاء")}</button>
            {:else if region.typed !== null}
              <button class="pill" onclick={() => fonts.reread(region)}><Icon name="restore" size={16} />{t("قراءة النص من الصورة")}</button>
            {:else}
              <button class="pill" onclick={() => fonts.analyse(region, 0)}><Icon name="refresh" size={16} />{t("إعادة التحليل")}</button>
            {/if}
            {#if fonts.regions.length === 1}<button class="pill pill-quiet" onclick={() => fonts.drop(region)}><Icon name="trash" size={16} />{t("حذف المنطقة")}</button>{/if}
          </div>
          {#if region.error}
            <div class="refused" role="alert">
              <Icon name="alert-triangle" size={16} /><span>{t(region.error.message)}</span>
              {#if region.error.code === "source_missing"}<button class="pill" onclick={close}>{t("فتح صورة أخرى")}</button>{/if}
            </div>
          {/if}
        {:else if fonts.finding}
          <div class="row" role="status"><span class="progress" aria-hidden="true"></span>{t("جارٍ البحث عن أسطر النص…")}<button class="pill" onclick={() => fonts.stopFinding()}>{t("إلغاء")}</button></div>
        {:else}
          <div class="hint">
            <strong>{fonts.searched && !fonts.lines.length && !fonts.refused ? t("لم نجد نصاً واضحاً في الصورة") : t("حدّد سطراً واحداً")}</strong>
            <p class="muted small">{t("ارسم مستطيلاً حول سطر واحد في الصورة. كلما طال النص زادت دقة النتيجة.")}</p>
          </div>
        {/if}
        <div class="end">{@render library()}</div>
      </div>
    </div>
  </section>
  {#if region && answer}
    <div class="answer" class:stale={region.busy} aria-busy={region.busy}>
      <FontResult {region} {answer} onlibrary={() => (sheet = { kind: "library" })} onlicense={open("license")} oncode={open("code")} onapply={open("apply")} />
    </div>
  {/if}
{/if}

{#if sheet?.kind === "library"}<FontLibrary onclose={() => (sheet = null)} />
{:else if sheet?.kind === "license"}<FontLicense candidate={sheet.candidate} onclose={() => (sheet = null)} />
{:else if sheet?.kind === "code"}<FontCode candidate={sheet.candidate} script={sheet.script} onclose={() => (sheet = null)} />
{:else if sheet?.kind === "apply"}<FontApply candidate={sheet.candidate} script={sheet.script} onclose={() => (sheet = null)} />{/if}

<style>
  .start { container-type: inline-size; padding: 12px; }
  .target { display: grid; grid-template-columns: 1.35fr 1fr; gap: 28px; align-items: center; padding: 34px 5%; border-radius: 16px; border: 1.5px dashed var(--glass-control-line); background: var(--tint); }
  .prompt { display: grid; gap: 12px; justify-items: start; }
  .prompt h2 { font-size: var(--text-display); font-weight: 700; line-height: 1.3; }
  .prompt p { max-width: 46ch; }
  .row, footer, footer span, .refused { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .small { font-size: var(--text-label); }
  footer { justify-content: space-between; padding: 12px 12px 0; }
  .example { all: unset; cursor: pointer; display: grid; justify-items: center; gap: 14px; font-size: var(--text-control); font-weight: 600; border-radius: 12px; }
  .example:disabled { cursor: default; opacity: 0.6; }
  .example img { width: 100%; max-width: 340px; border-radius: 8px; box-shadow: 0 2px 4px rgb(0 0 0 / 14%), 0 12px 28px rgb(0 0 0 / 20%); transition: transform var(--dur-enter) var(--ease-out); }
  .example:is(:hover, :focus-visible):enabled img { transform: translateY(-4px); }
  .example span { display: flex; align-items: center; gap: 8px; }
  @container (max-width: 620px) { .target { grid-template-columns: 1fr; } .example { justify-self: start; } .example img { max-width: 240px; } }
  .progress { width: 56px; height: 5px; border-radius: 5px; overflow: hidden; background: var(--tint-strong); }
  .progress::after { content: ""; display: block; width: 45%; height: 100%; background: var(--ink); animation: read 850ms alternate infinite var(--ease-out); }
  @keyframes read { to { margin-inline-start: 55%; } }
  .refused { color: var(--danger); font-size: var(--text-label); }
  .work { container-type: inline-size; padding: 18px 20px 20px; display: grid; gap: 14px; }
  .work header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; }
  .title { display: flex; align-items: baseline; gap: 12px; min-width: 0; flex: 1 1 160px; }
  .title h2 { font-size: var(--text-title); font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .title .small { white-space: nowrap; }
  .columns { display: grid; grid-template-columns: minmax(0, 1.75fr) minmax(270px, 1fr); gap: 22px; }
  @container (max-width: 700px) { .columns { grid-template-columns: minmax(0, 1fr); } }
  .reading { display: flex; flex-direction: column; gap: 18px; min-width: 0; }
  .field-group { display: grid; gap: 7px; justify-items: start; }
  .field-group p.warn { color: var(--danger); }
  .status { min-height: 40px; }
  .end { margin-top: auto; }
  .hint { display: grid; gap: 4px; }
  .regions { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { display: inline-flex; align-items: center; max-width: 100%; border: 1px solid var(--line); border-radius: 10px; }
  .chip.on { border-color: var(--accent-stroke); background: var(--tint); }
  .chip button { all: unset; cursor: pointer; padding: 6px 10px; font-size: var(--text-label); max-width: 150px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; border-radius: 9px; }
  .chip .drop { display: grid; place-items: center; padding: 8px; }
  .answer { display: grid; gap: 20px; transition: opacity var(--dur-hover) var(--ease-out); }
  .answer.stale { opacity: 0.55; }
</style>
