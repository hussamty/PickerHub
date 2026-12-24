<script lang="ts">
  // The camera: point the ring at anything and read its color. A press keeps the color, several make a palette,
  // the whole view can be read as a picture, and a palette in a QR code is offered as soon as it is seen.
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { anchorOf, newPalette, sendColors } from "../lib/actions";
  import { shownName } from "../lib/color-names";
  import { inkForHex } from "../lib/color-tools";
  import { t } from "../lib/i18n";
  import { images } from "../lib/images.svelte";
  import Icon from "../components/Icon.svelte";
  import { camera } from "./viewfinder.svelte";

  let video: HTMLVideoElement;
  let stage = $state<HTMLElement>();
  let w = $state(1), h = $state(1);
  $effect(() => { camera.view = { w, h }; });
  const name = $derived(camera.row ? shownName(camera.row.name, camera.row) : "");

  // The camera is open only while this page is on show.
  onMount(() => {
    const follow = () => camera.follow(video);
    follow();
    document.addEventListener("visibilitychange", follow);
    return () => {
      document.removeEventListener("visibilitychange", follow);
      camera.stop();
    };
  });
  function aim(e: PointerEvent) {
    const r = stage!.getBoundingClientRect();
    camera.spot = [Math.min(0.97, Math.max(0.03, (e.clientX - r.left) / r.width)), Math.min(0.97, Math.max(0.03, (e.clientY - r.top) / r.height))];
  }
  function nudge(e: KeyboardEvent) {
    const step = { ArrowLeft: [-0.02, 0], ArrowRight: [0.02, 0], ArrowUp: [0, -0.02], ArrowDown: [0, 0.02] }[e.key];
    if (!step) return;
    e.preventDefault();
    camera.spot = [camera.spot[0] + step[0], camera.spot[1] + step[1]].map((v) => Math.min(0.97, Math.max(0.03, v))) as [number, number];
  }
  async function scene() {
    const file = await camera.shot();
    if (!file) return;
    images.pending = file;
    app.page = 3;
  }
  async function keep() {
    if (await newPalette("", camera.taken)) camera.taken = [];
  }
  async function saveCode() {
    const { name, colors } = camera.code!;
    if (await app.edit([{ op: "addPalette", name: name || t("لوحة من رمز QR"), colors }], "حُفظت اللوحة {0}", { args: [name || t("لوحة من رمز QR")] })) camera.putAside();
  }
</script>

<div class="camera">
  <!-- svelte-ignore a11y_media_has_caption -->
  <video bind:this={video} playsinline muted class:on={camera.status === "live"}></video>
  {#if camera.status === "live"}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div class="stage" bind:this={stage} bind:clientWidth={w} bind:clientHeight={h} role="application" tabindex="0" aria-label={t("العدسة: المس مكاناً لقراءة لونه، أو حرّك الحلقة بالأسهم")} onpointerdown={aim} onpointermove={(e) => e.buttons && aim(e)} onkeydown={nudge}>
      <span class="ring" style:left="{camera.spot[0] * 100}%" style:top="{camera.spot[1] * 100}%" style:--c={camera.hex || "#888"}><i></i></span>
    </div>
    <div class="tools">
      <button class="tool" class:on={!!camera.gains} aria-pressed={!!camera.gains} onclick={() => camera.white()}><Icon name="sun-high" size={20} /><span>{t("ورقة بيضاء")}</span></button>
      {#if camera.canLight}<button class="tool" class:on={camera.light} aria-pressed={camera.light} onclick={() => camera.torch()}><Icon name="bulb" size={20} /><span>{t("ضوء")}</span></button>{/if}
    </div>
    {#if camera.code}
      <section class="found glass glass-thick glass-opaque" aria-label={t("لوحة في رمز QR")}>
        <div class="about"><span class="muted">{t("لوحة في رمز QR")}</span><strong><bdi>{camera.code.name || t("بلا اسم")}</bdi></strong><span class="strip" aria-hidden="true">{#each camera.code.colors as hex, i (i)}<i style:background={hex}></i>{/each}</span></div>
        <button class="pill pill-accent" onclick={saveCode}>{t("حفظ")}</button>
        <button class="round" onclick={() => camera.putAside()} aria-label={t("إغلاق")}><Icon name="x" size={16} /></button>
      </section>
    {/if}
    <section class="panel glass glass-thick glass-opaque" aria-label={t("اللون تحت الحلقة")}>
      <button class="now" onclick={() => camera.hex && app.copy(camera.hex)} title={t("نسخ اللون")}>
        <span class="swatch" style:background={camera.hex || "transparent"}></span>
        <span class="about"><strong>{name || "…"}</strong><span class="code">{camera.hex}</span></span>
        <span class="muted how">{t(camera.gains ? "مضبوط على ورقة بيضاء" : "كما تراه الكاميرا")}</span>
      </button>
      <div class="acts">
        <button class="act" onclick={scene}><Icon name="photo" size={20} /><span>{t("ألوان المشهد")}</span></button>
        <button class="shutter" style:background={camera.hex || "#888"} style:color={inkForHex(camera.hex || "#888888")} onclick={() => camera.take()} aria-label={t("التقاط لون")}><Icon name="plus" size={26} /></button>
        <button class="act" disabled={!camera.hex} onclick={(e) => sendColors({ name, colors: [{ hex: camera.hex, name }] }, anchorOf(e))} aria-haspopup="menu"><Icon name="send" size={20} /><span>{t("إرسال إلى…")}</span></button>
      </div>
      {#if camera.taken.length}
        <div class="kept">
          <div class="strip" role="group" aria-label={t("الألوان الملتقطة")}>{#each camera.taken as hex, i (i)}<button style:background={hex} onclick={() => (camera.taken = camera.taken.filter((_, k) => k !== i))} aria-label={t("إزالة {0}", hex)}></button>{/each}</div>
          <button class="pill pill-accent" onclick={keep}>{t("حفظ كلوحة")}</button>
        </div>
      {/if}
    </section>
  {:else if camera.status === "refused" || camera.status === "none"}
    <section class="blank">
      <Icon name="camera" size={40} />
      <h2>{t(camera.status === "refused" ? "الكاميرا غير مسموح بها" : "لا كاميرا متاحة")}</h2>
      <p class="muted">{t(camera.status === "refused" ? "اسمح بها لتقرأ لون أي شيء أمامك، أو اقرأ الألوان من صورة. لا تُحفظ صور الكاميرا ولا تُرسل إلى أي مكان." : "اقرأ الألوان من صورة بدلاً منها.")}</p>
      <div class="row">
        <button class="pill pill-accent" onclick={() => (app.page = 3)}><Icon name="photo" size={16} />{t("ألوان من صورة")}</button>
        <button class="pill" onclick={() => (camera.status === "refused" ? camera.allow(video) : camera.start(video))}>{t(camera.status === "refused" ? "السماح بالكاميرا" : "إعادة المحاولة")}</button>
      </div>
    </section>
  {:else}
    <p class="blank muted" role="status">{t("جارٍ فتح الكاميرا…")}</p>
  {/if}
</div>

<style>
  .camera {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    background: #0b0b0a;
    color: var(--ink);
  }
  video,
  .stage {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  video {
    object-fit: cover;
    opacity: 0;
  }
  .on {
    opacity: 1;
  }
  .stage {
    touch-action: none;
    outline: none;
  }
  /* The loupe: the color itself as a thick ring between two thin lines, so it shows on anything, with the
     spot that is read left open in the middle. */
  .ring {
    position: absolute;
    width: 92px;
    height: 92px;
    translate: -50% -50%;
    border-radius: 50%;
    border: 15px solid var(--c);
    box-shadow: 0 0 0 2px #fff, 0 0 0 3.5px rgb(0 0 0 / 0.55), inset 0 0 0 2px #fff, inset 0 0 0 3.5px rgb(0 0 0 / 0.45);
    pointer-events: none;
  }
  .ring i {
    position: absolute;
    inset: 0;
    margin: auto;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    border: 2px solid #fff;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.7);
  }
  :global(:root.keyboard) .stage:focus-visible .ring {
    outline: 3px solid var(--color-brand);
    outline-offset: 5px;
  }
  .tools {
    position: absolute;
    top: 12px;
    inset-inline: 12px;
    display: flex;
    gap: 8px;
  }
  .tool {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 44px;
    padding: 0 15px;
    border-radius: 99px;
    background: rgb(17 17 17 / 0.78);
    color: #fff;
    font-size: var(--text-label);
    font-weight: 600;
  }
  .tool.on {
    background: var(--color-brand);
    color: var(--color-brand-ink);
  }
  .panel,
  .found {
    position: absolute;
    inset-inline: 10px;
  }
  .panel {
    bottom: 10px;
    display: grid;
    gap: 14px;
    padding: 14px 16px 16px;
    border-radius: 26px;
  }
  .now {
    display: flex;
    align-items: center;
    gap: 13px;
    width: 100%;
    text-align: start;
  }
  .swatch {
    flex: none;
    width: 54px;
    height: 54px;
    border-radius: 16px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .about {
    flex: 1;
    min-width: 0;
    display: grid;
    line-height: 1.45;
  }
  .about strong {
    font-size: var(--text-title);
    font-weight: 600;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .about .code {
    justify-self: start;
    font-size: 15px;
  }
  .how {
    flex: none;
    max-width: 96px;
    font-size: var(--text-caption);
    line-height: 1.4;
    text-align: end;
  }
  .acts {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 10px;
  }
  .act {
    display: grid;
    justify-items: center;
    gap: 3px;
    min-height: 52px;
    align-content: center;
    font-size: var(--text-label);
    font-weight: 500;
    border-radius: 16px;
  }
  .act:disabled {
    opacity: 0.45;
  }
  .shutter {
    display: grid;
    place-items: center;
    width: 74px;
    height: 74px;
    border-radius: 50%;
    border: 4px solid var(--canvas);
    box-shadow: 0 0 0 3px var(--ink);
    transition: transform var(--dur-press) var(--ease-out);
  }
  .shutter:active {
    transform: scale(0.93);
  }
  .kept {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .kept .strip {
    flex: 1;
    display: flex;
    height: 44px;
    border-radius: 14px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .kept .strip button {
    flex: 1;
    min-width: 0;
  }
  .found {
    top: 68px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-radius: 22px;
  }
  .found .muted {
    font-size: var(--text-caption);
  }
  .found .strip {
    display: flex;
    height: 12px;
    margin-top: 6px;
    border-radius: 6px;
    overflow: hidden;
  }
  .found .strip i {
    flex: 1;
  }
  /* A phone turned sideways: the panel stands beside the view instead of covering it. */
  @media (max-height: 520px) and (min-width: 560px) {
    .panel {
      inset-inline: auto 10px;
      top: 10px;
      width: 272px;
      align-content: center;
      gap: 10px;
      padding: 12px 14px;
    }
    .now {
      flex-wrap: wrap;
      row-gap: 4px;
    }
    .how {
      flex-basis: 100%;
      max-width: none;
      text-align: start;
    }
    .shutter {
      width: 62px;
      height: 62px;
    }
    .tools,
    .found {
      inset-inline: 12px 292px;
    }
  }
  .blank {
    height: 100%;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 12px;
    padding: 28px;
    margin: 0;
    text-align: center;
    background: var(--canvas);
  }
  .blank h2 {
    margin: 6px 0 0;
    font-size: var(--text-feature);
    font-weight: 600;
  }
  .blank p {
    margin: 0;
    max-width: 36ch;
    line-height: 1.7;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    margin-top: 8px;
  }
</style>
