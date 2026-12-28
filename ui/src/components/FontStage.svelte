<script lang="ts">
  // The picture, and the regions marked on it. Everything here is measured in the picture's own
  // pixels and drawn at a zoom; the container's own scrolling is the pan. Left to right in both
  // languages, like the picture it shows.
  import { tick, untrack } from "svelte";
  import { t } from "../lib/i18n";
  import { between, fitting, resize, same, within, zoomed } from "../lib/fonts";
  import { fonts, type Region } from "../lib/fonts.svelte";
  import type { Rect } from "../lib/types";
  import Icon from "./Icon.svelte";

  const HANDLES = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];
  const source = $derived(fonts.source!);
  let view = $state<HTMLElement>();
  let zoom = $state(1);
  let fitted = $state(true);
  let drawing = $state.raw<Rect | null>(null);
  let panning = $state(false);
  let space = $state(false);

  function fit() {
    if (!view) return;
    zoom = fitting(source.width, source.height, view.clientWidth - 2, view.clientHeight - 2);
    fitted = true;
  }
  // A new picture is shown whole; a resized window keeps it whole until the person zooms.
  $effect(() => {
    void source.id;
    if (!view) return;
    untrack(fit);
    const seen = new ResizeObserver(() => fitted && fit());
    seen.observe(view);
    return () => seen.disconnect();
  });
  /** Zooms about a point of the view (its middle by default), which stays under the pointer. */
  async function zoomTo(next: number, at?: { x: number; y: number }) {
    if (!view) return;
    next = zoomed(next);
    const [x, y] = [at?.x ?? view.clientWidth / 2, at?.y ?? view.clientHeight / 2];
    const [px, py] = [(view.scrollLeft + x - left) / zoom, (view.scrollTop + y - top) / zoom];
    zoom = next;
    fitted = false;
    await tick();
    view.scrollLeft = px * next - x + left;
    view.scrollTop = py * next - y + top;
  }
  let size = $state({ w: 0, h: 0 });
  $effect(() => {
    if (!view) return;
    const seen = new ResizeObserver(() => (size = { w: view!.clientWidth, h: view!.clientHeight }));
    seen.observe(view);
    return () => seen.disconnect();
  });
  // A picture smaller than the view is centered in it.
  const left = $derived(Math.max(0, (size.w - source.width * zoom) / 2));
  const top = $derived(Math.max(0, (size.h - source.height * zoom) / 2));
  // Not passive, so that Ctrl and the wheel zoom the picture and not the page.
  $effect(() => {
    const el = view;
    if (!el) return;
    const wheel = (e: WheelEvent) => {
      if (!e.ctrlKey && !e.metaKey) return;
      e.preventDefault();
      const box = el.getBoundingClientRect();
      void zoomTo(zoom * Math.exp(-e.deltaY / 400), { x: e.clientX - box.left, y: e.clientY - box.top });
    };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => el.removeEventListener("wheel", wheel);
  });

  const point = (e: PointerEvent): [number, number] => {
    const box = view!.getBoundingClientRect();
    return [(e.clientX - box.left + view!.scrollLeft - left) / zoom, (e.clientY - box.top + view!.scrollTop - top) / zoom];
  };
  /** Follows the pointer until it is let go; Escape gives the gesture up. */
  function follow(e: PointerEvent, move: (x: number, y: number) => void, done: (kept: boolean) => void) {
    e.preventDefault();
    const target = view!;
    target.setPointerCapture(e.pointerId);
    const moved = (e: PointerEvent) => move(...point(e));
    const end = (kept: boolean) => {
      target.removeEventListener("pointermove", moved);
      target.removeEventListener("pointerup", up);
      target.removeEventListener("pointercancel", lost);
      removeEventListener("keydown", escape, true);
      done(kept);
    };
    const up = () => end(true);
    const lost = () => end(false);
    const escape = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      end(false);
    };
    target.addEventListener("pointermove", moved);
    target.addEventListener("pointerup", up);
    target.addEventListener("pointercancel", lost);
    addEventListener("keydown", escape, true);
  }
  function pan(e: PointerEvent) {
    e.preventDefault();
    const start = { x: e.clientX, y: e.clientY, l: view!.scrollLeft, t: view!.scrollTop };
    const target = view!;
    target.setPointerCapture(e.pointerId);
    panning = true;
    const move = (e: PointerEvent) => {
      target.scrollLeft = start.l - (e.clientX - start.x);
      target.scrollTop = start.t - (e.clientY - start.y);
    };
    const end = () => {
      panning = false;
      target.removeEventListener("pointermove", move);
      target.removeEventListener("pointerup", end);
      target.removeEventListener("pointercancel", end);
    };
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", end);
    target.addEventListener("pointercancel", end);
  }
  /** Draws a new region. A plain click marks the proposed line under it, if there is one. */
  function begin(e: PointerEvent) {
    if (e.button === 1 || (e.button === 0 && space)) return pan(e);
    if (e.button !== 0) return;
    const [x0, y0] = point(e);
    let far = false;
    follow(
      e,
      (x, y) => {
        far ||= Math.hypot(x - x0, y - y0) * zoom > 5;
        if (far) drawing = between(x0, y0, x, y, source.width, source.height);
      },
      (kept) => {
        const rect = drawing;
        drawing = null;
        if (!kept) return;
        if (rect) return void focus(fonts.add(rect));
        const line = fonts.lines.find((r) => x0 >= r[0] && y0 >= r[1] && x0 <= r[0] + r[2] && y0 <= r[1] + r[3]);
        if (line) void focus(fonts.add(line));
      },
    );
  }
  let dragged = $state.raw<{ id: string; rect: Rect } | null>(null);
  function drag(e: PointerEvent, region: Region, handle: string) {
    if (e.button !== 0 || space) return;
    e.stopPropagation();
    fonts.select(region);
    const from = region.rect;
    const [x0, y0] = point(e);
    follow(
      e,
      (x, y) => {
        const rect = handle
          ? resize(from, handle, x - x0, y - y0, source.width, source.height)
          : within([from[0] + x - x0, from[1] + y - y0, from[2], from[3]], source.width, source.height);
        dragged = { id: region.id, rect };
      },
      (kept) => {
        const rect = dragged?.rect;
        dragged = null;
        if (kept && rect) fonts.move(region, rect);
        void focus(region);
      },
    );
  }
  async function focus(region: Region) {
    await tick();
    view?.querySelector<HTMLElement>(`[data-region="${region.id}"]`)?.focus({ preventScroll: true });
  }

  function keys(e: KeyboardEvent, region: Region) {
    const step = e.ctrlKey || e.metaKey ? 10 : 1;
    const arrow = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (arrow) {
      e.preventDefault();
      const [x, y, w, h] = region.rect;
      const [dx, dy] = arrow;
      const next: Rect = e.shiftKey ? [x, y, w + dx, h + dy] : [x + dx, y + dy, w, h];
      const rect = within(next, source.width, source.height);
      // Growing stops at the picture's edge rather than pushing the region back.
      if (e.shiftKey && (rect[0] !== x || rect[1] !== y)) return;
      fonts.move(region, rect, 350);
      void tick().then(() => view?.querySelector(`[data-region="${region.id}"]`)?.scrollIntoView({ block: "nearest", inline: "nearest" }));
    } else if (e.key === "Enter") {
      e.preventDefault();
      fonts.analyse(region, 0);
    } else if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      fonts.drop(region);
      if (fonts.active) void focus(fonts.active);
      else view?.focus();
    }
  }
  function viewKeys(e: KeyboardEvent) {
    if (e.key === " " && e.target === view) {
      e.preventDefault();
      space = true;
    } else if (e.key === "+" || e.key === "=") void zoomTo(zoom * 1.25);
    else if (e.key === "-") void zoomTo(zoom / 1.25);
    else if (e.key === "0" && !e.ctrlKey && !e.metaKey) fit();
    else return;
    e.preventDefault();
  }
  const line = $derived(fonts.active ? fonts.lines.findIndex((r) => same(r, fonts.active!.rect)) : -1);
  /** The next proposed line takes the open region's place, so walking through them leaves no trail. */
  function step(by: number) {
    const n = fonts.lines.length;
    if (!n) return;
    const next = fonts.lines[line < 0 ? (by > 0 ? 0 : n - 1) : (line + by + n) % n];
    const region = fonts.active;
    if (region && line >= 0 && region.typed === null && !fonts.regions.some((r) => r !== region && same(r.rect, next))) fonts.move(region, next);
    else fonts.add(next);
  }
  /** A region in the middle of what is in view, for the keyboard to place. */
  function insert() {
    if (!view) return;
    const w = Math.min(source.width, (view.clientWidth / zoom) * 0.6);
    const h = Math.min(source.height, (view.clientHeight / zoom) * 0.2);
    const x = (view.scrollLeft - left + view.clientWidth / 2) / zoom - w / 2;
    const y = (view.scrollTop - top + view.clientHeight / 2) / zoom - h / 2;
    void focus(fonts.add(within([x, y, w, h], source.width, source.height)));
  }
</script>

<svelte:window onkeyup={(e) => e.key === " " && (space = false)} onblur={() => (space = false)} />

<div class="stage">
  <!-- The scrolling picture is reached from the keyboard, to pan and zoom it without a pointer. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="view"
    class:panning
    class:space
    dir="ltr"
    role="group"
    tabindex="0"
    aria-label={t("الصورة: ارسم مستطيلاً حول سطر واحد")}
    aria-describedby="font-stage-help"
    bind:this={view}
    onpointerdown={begin}
    onkeydown={viewKeys}
  >
    <div class="sheet" style:width="{source.width * zoom}px" style:height="{source.height * zoom}px" style:margin="{top}px 0 0 {left}px">
      <img src={source.preview} alt={source.name} draggable="false" class:sharp={zoom >= 3} />
      {#each fonts.lines as r}
        {#if !fonts.regions.some((region) => same(region.rect, r))}
          <span class="line" style:left="{r[0] * zoom}px" style:top="{r[1] * zoom}px" style:width="{r[2] * zoom}px" style:height="{r[3] * zoom}px"></span>
        {/if}
      {/each}
      {#each fonts.regions as region, i (region.id)}
        {@const r = dragged?.id === region.id ? dragged.rect : region.rect}
        {@const on = region.id === fonts.activeId}
        <button
          class="region"
          class:on
          data-region={region.id}
          style:left="{r[0] * zoom}px"
          style:top="{r[1] * zoom}px"
          style:width="{r[2] * zoom}px"
          style:height="{r[3] * zoom}px"
          aria-pressed={on}
          aria-label={t("المنطقة {0}: من {1}، {2} بقياس {3} × {4}", i + 1, r[0], r[1], r[2], r[3])}
          aria-describedby="font-stage-help"
          onclick={() => fonts.select(region)}
          onpointerdown={(e) => drag(e, region, "")}
          onkeydown={(e) => keys(e, region)}
        >
          {#if on}{#each HANDLES as h}<span class="handle {h}" onpointerdown={(e) => drag(e, region, h)} aria-hidden="true"></span>{/each}{/if}
          {#if fonts.regions.length > 1}<span class="number code" aria-hidden="true">{i + 1}</span>{/if}
        </button>
      {/each}
      {#if drawing}<span class="region on ghost" style:left="{drawing[0] * zoom}px" style:top="{drawing[1] * zoom}px" style:width="{drawing[2] * zoom}px" style:height="{drawing[3] * zoom}px"></span>{/if}
    </div>
  </div>
  <div class="tools">
    <div class="group" role="group" aria-label={t("تكبير الصورة")}>
      <button class="round small" onclick={() => zoomTo(zoom / 1.25)} title={t("تصغير")} aria-label={t("تصغير")}><Icon name="zoom-out" size={16} /></button>
      <span class="code percent" aria-live="off">{Math.round(zoom * 100)}%</span>
      <button class="round small" onclick={() => zoomTo(zoom * 1.25)} title={t("تكبير")} aria-label={t("تكبير")}><Icon name="zoom-in" size={16} /></button>
      <button class="round small" disabled={fitted} onclick={fit} title={t("إظهار الصورة كاملة")} aria-label={t("إظهار الصورة كاملة")}><Icon name="maximize" size={16} /></button>
      <button class="pill pill-quiet actual" disabled={zoom === 1} onclick={() => zoomTo(1)} title={t("الحجم الفعلي")} aria-label={t("الحجم الفعلي")}><span class="code">1:1</span></button>
    </div>
    <div class="group">
      {#if fonts.lines.length > 1}
        <button class="round small" onclick={() => step(-1)} title={t("السطر السابق")} aria-label={t("السطر السابق")}><Icon name="arrow-up" size={16} /></button>
        <span class="muted lines">{line < 0 ? t("الأسطر المقترحة: {0}", fonts.lines.length) : t("السطر {0} من {1}", line + 1, fonts.lines.length)}</span>
        <button class="round small" onclick={() => step(1)} title={t("السطر التالي")} aria-label={t("السطر التالي")}><Icon name="arrow-down" size={16} /></button>
      {/if}
      <button class="pill pill-quiet" onclick={insert}><Icon name="plus" size={16} />{t("سطر جديد")}</button>
    </div>
  </div>
  <p id="font-stage-help" class="sr-only">{t("الأسهم تنقل المنطقة، وShift معها يغيّر حجمها، وCtrl معها يسرّعها. Enter يعيد القراءة، وDelete يحذف المنطقة، و+ و- يكبّران الصورة ويصغّرانها.")}</p>
</div>

<style>
  .stage { display: grid; gap: 10px; min-width: 0; }
  .view {
    position: relative;
    height: clamp(230px, 42vh, 430px);
    overflow: auto;
    border-radius: 14px;
    background: var(--canvas);
    border: 1px solid var(--line);
    cursor: crosshair;
    touch-action: none;
    --focus-offset: -2px;
  }
  .view.space { cursor: grab; }
  .view.panning { cursor: grabbing; }
  .sheet { position: relative; }
  img { display: block; width: 100%; height: 100%; max-width: none; pointer-events: none; }
  img.sharp { image-rendering: pixelated; }
  .line {
    position: absolute;
    border: 1px dashed #fff;
    outline: 1px dashed #111;
    border-radius: 2px;
    opacity: 0.6;
    pointer-events: none;
  }
  .region {
    all: unset;
    box-sizing: border-box;
    position: absolute;
    border: 1.5px solid #fff;
    box-shadow: 0 0 0 1.5px #111;
    cursor: move;
    touch-action: none;
  }
  .view.space .region { cursor: inherit; }
  .region.on { border-color: var(--color-brand); }
  .ghost { pointer-events: none; }
  .number {
    position: absolute;
    top: -9px;
    left: -9px;
    min-width: 18px;
    height: 18px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    font-size: 11px;
    background: #111;
    color: #fff;
  }
  .region.on .number { background: var(--color-brand); color: var(--color-brand-ink); }
  /* Drawn small, taken hold of within 20 px. */
  .handle { position: absolute; width: 20px; height: 20px; margin: -10px; display: grid; place-items: center; }
  .handle::before { content: ""; width: 9px; height: 9px; background: var(--color-brand); border: 1.5px solid #111; border-radius: 2px; }
  .nw { left: 0; top: 0; cursor: nwse-resize; }
  .n { left: 50%; top: 0; cursor: ns-resize; }
  .ne { left: 100%; top: 0; cursor: nesw-resize; }
  .e { left: 100%; top: 50%; cursor: ew-resize; }
  .se { left: 100%; top: 100%; cursor: nwse-resize; }
  .s { left: 50%; top: 100%; cursor: ns-resize; }
  .sw { left: 0; top: 100%; cursor: nesw-resize; }
  .w { left: 0; top: 50%; cursor: ew-resize; }
  .tools, .group { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .tools { justify-content: space-between; }
  .round.small { width: 32px; height: 32px; }
  .tools .pill { min-height: 32px; padding-inline: 12px; }
  .percent { min-width: 44px; text-align: center; font-size: var(--text-label); }
  .lines { font-size: var(--text-label); }
</style>
