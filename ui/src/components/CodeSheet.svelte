<script lang="ts">
  // A small palette as a QR code: any phone's camera reads its name and its colors off the screen, and
  // importing a picture of the code brings the palette back.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { name, colors, onclose }: { name: string; colors: string[]; onclose: () => void } = $props();
  /** The empty border a reader needs around the code, in squares. */
  const QUIET = 4;
  let code = $state.raw<{ size: number; path: string; text: string } | null>(null);
  $effect(() => {
    ipc.paletteCode(name, colors).then((c) => (code = c), (e) => { app.fail(e); onclose(); });
  });
  async function save() {
    if (!code) return;
    const unit = Math.ceil(1200 / (code.size + QUIET * 2)), side = unit * (code.size + QUIET * 2);
    const canvas = Object.assign(document.createElement("canvas"), { width: side, height: side });
    const x = canvas.getContext("2d")!;
    x.fillStyle = "#fff";
    x.fillRect(0, 0, side, side);
    x.setTransform(unit, 0, 0, unit, QUIET * unit, QUIET * unit);
    x.fillStyle = "#111";
    x.fill(new Path2D(code.path));
    try {
      const png = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/png"));
      if (png && (await ipc.exportPng(`${name} QR`, png))) app.toast("حُفظ الملف");
    } catch (e) { app.fail(e); }
  }
</script>

<Sheet title={t("رمز QR للهاتف")} {onclose} width={400}>
  <figure>
    <!-- Always dark on white: many readers don't see a code the other way round. -->
    <div class="paper">
      {#if code}<svg viewBox="{-QUIET} {-QUIET} {code.size + QUIET * 2} {code.size + QUIET * 2}" shape-rendering="crispEdges" role="img" aria-label={t("رمز QR للوحة {0}", name)}><path d={code.path} /></svg>{/if}
    </div>
    <figcaption>
      <strong><bdi>{name}</bdi></strong>
      <span class="strip" aria-hidden="true">{#each colors as hex (hex)}<i style:background={hex}></i>{/each}</span>
    </figcaption>
  </figure>
  <p class="muted">{t("وجّه إليه كاميرا أي هاتف ليظهر اسم اللوحة ورموز ألوانها. ولإعادتها إلى PickerHub استورد صورة الرمز.")}</p>
  <div class="row">
    <button class="pill pill-accent" onclick={save} disabled={!code}><Icon name="download" size={16} />{t("حفظ كصورة")}</button>
    <button class="pill" onclick={() => code && app.copy(code.text, true)} disabled={!code}><Icon name="copy" size={16} />{t("نسخ النص")}</button>
  </div>
</Sheet>

<style>
  figure {
    margin: 0;
    display: grid;
    gap: 14px;
  }
  .paper {
    aspect-ratio: 1;
    max-width: 320px;
    width: 100%;
    margin-inline: auto;
    border-radius: 18px;
    overflow: hidden;
    background: #fff;
    box-shadow: 0 0 0 1px var(--line);
  }
  svg {
    display: block;
    width: 100%;
    height: 100%;
  }
  path {
    fill: #111;
  }
  strong {
    display: block;
    text-align: center;
    font-size: var(--text-title);
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .strip {
    display: flex;
    height: 14px;
    margin-top: 10px;
    border-radius: 7px;
    overflow: hidden;
  }
  .strip i {
    flex: 1;
  }
  p {
    margin: 0;
    font-size: var(--text-label);
    line-height: 1.65;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
