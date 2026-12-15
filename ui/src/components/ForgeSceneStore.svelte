<script lang="ts">
  // The store sample: a product page whose cover comes in the picture's own colors, with a rating,
  // a quantity, a cart that counts what was added, a wish list and a delivery note. Sample data.
  import { tr } from "../lib/i18n";
  import type { SampleState } from "../lib/forge";
  import type { ThemeDocument } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { language, colors, theme, sample = $bindable() }: { language: string; colors: string[]; theme: ThemeDocument; sample: SampleState } = $props();
  const tx = (text: string, ...args: (string | number)[]) => tr(language, text, ...args);
  const uid = $props.id();
  /** The message shown once the product is in the cart, by its source text. */
  const ADDED = "أُضيف دفتر الرسم إلى السلة.";
  const PRICE = 24;

  const money = $derived(new Intl.NumberFormat(language, { style: "currency", currency: "USD", maximumFractionDigits: 0 }));
  const count = $derived(new Intl.NumberFormat(language));
  const decimal = $derived(new Intl.NumberFormat(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 }));
  /** The picture's colors as cover options, as shown (a color-vision simulation may be on). */
  const covers = $derived(theme.primitives.slice(0, 6).map((p, i) => ({ hex: p.hex, shown: colors[i] ?? p.hex })));
  /** Until one is chosen, the cover is the picture color the primary role came from. */
  const chosen = $derived(
    sample.cover >= 0 && sample.cover < covers.length
      ? sample.cover
      : Math.max(0, theme.primitives.slice(0, 6).findIndex((p) => p.id === theme.modes.light?.primary?.source)),
  );
  const cover = $derived(covers[chosen] ?? { hex: "", shown: "var(--t-primary)" });
  const inCart = $derived(sample.added ? sample.quantity : 0);

  function toggleCart() {
    sample.added = !sample.added;
    sample.toast = sample.added ? ADDED : "";
  }
  function setQuantity(n: number) {
    sample.quantity = n;
    sample.added = false;
    if (sample.toast === ADDED) sample.toast = "";
  }
</script>

<div class="store" data-bg="background" data-uses="background">
  <header class="bar" data-bg="surface" data-uses="surface border">
    <strong class="brand" data-uses="text">{tx("ورق ومداد")}</strong>
    <div class="crumbs" role="group" aria-label={tx("مسار التصفح")}>
      <span data-uses="muted">{tx("الدفاتر")}</span>
      <!-- Forward along the samples' own reading direction, whatever the interface's. -->
      <Icon name={language === "ar" ? "chevron-left" : "chevron-right"} size={14} />
      <span aria-current="page" data-uses="text">{tx("دفاتر الرسم")}</span>
    </div>
    <span class="cart" data-uses="text">
      <Icon name="shopping-bag" size={20} />
      {#if inCart}<span class="count num" data-bg="primary" data-uses="primary onPrimary" aria-hidden="true">{count.format(inCart)}</span>{/if}
      <span class="sr-only" aria-live="polite">{tx("في السلة: {0}", count.format(inCart))}</span>
    </span>
  </header>

  <div class="product">
    <div class="art card" data-bg="surface" data-uses="surface border">
      <svg viewBox="0 0 320 320" role="img" aria-label={tx("دفتر الرسم بغلافه المختار")}>
        <g transform="rotate(-12 160 160)">
          <rect x="80" y="49" width="175" height="240" rx="6" fill="var(--t-border)" />
          <rect x="75" y="45" width="175" height="240" rx="6" fill="var(--t-text)" />
          <rect x="80" y="272" width="168" height="10" rx="3" fill="var(--t-background)" />
          <rect x="75" y="38" width="175" height="235" rx="6" fill={cover.shown} />
          <circle cx="163" cy="147" r="62" fill="var(--t-accent)" />
          {#each [0, 1, 2, 3, 4, 5, 6, 7, 8] as i}
            <path d="M107 148Q163 72 219 148" transform="translate(0 {i * 7})" fill="none" stroke="var(--t-on-accent)" stroke-width="3" />
          {/each}
          <path d="M230 38V273" stroke="var(--t-text)" stroke-width="8" />
        </g>
      </svg>
    </div>

    <div class="details">
      <div class="title">
        <h3 data-uses="text">{tx("دفتر الرسم")}</h3>
        <span class="badge accent" data-bg="accent" data-uses="accent onAccent">{tx("جديد")}</span>
      </div>
      <p class="rating" data-uses="muted">
        <span class="stars" data-uses="accent" aria-hidden="true">{#each [0, 1, 2, 3, 4] as i (i)}<Icon name="star" size={16} />{/each}</span>
        {tx("{0} من {1}، {2} مراجعة", decimal.format(4.8), count.format(5), count.format(126))}
      </p>
      <p class="sub" data-uses="muted">{tx("غلاف صلب وورق غير مسطّر، ١٦٠ صفحة.")}</p>

      <fieldset class="covers">
        <legend data-uses="text">{tx("لون الغلاف")} <span class="code hex" data-uses="muted">{cover.hex}</span></legend>
        <div class="swatches">
          {#each covers as c, i (c.hex + i)}
            <label class="swatch" title={c.hex}>
              <input type="radio" name="{uid}-cover" checked={chosen === i} onchange={() => (sample.cover = i)} aria-label={c.hex} />
              <span style:background={c.shown} data-uses={chosen === i ? "background text" : undefined}></span>
            </label>
          {/each}
        </div>
      </fieldset>

      <strong class="price num" data-uses="text" aria-live="polite">{money.format(sample.quantity * PRICE)}</strong>

      <div class="buy">
        <div class="quantity" data-uses="border text">
          <button aria-label={tx("إنقاص الكمية")} disabled={sample.quantity === 1} onclick={() => setQuantity(sample.quantity - 1)}><Icon name="minus" /></button>
          <span class="num" aria-live="polite">{count.format(sample.quantity)}</span>
          <button aria-label={tx("زيادة الكمية")} disabled={sample.quantity === 9} onclick={() => setQuantity(sample.quantity + 1)}><Icon name="plus" /></button>
        </div>
        <button class="btn primary add" aria-pressed={sample.added} data-bg="primary" data-uses="primary onPrimary" onclick={toggleCart}>
          {#if sample.added}<Icon name="check" size={18} />{/if}
          {sample.added ? tx("إزالة من السلة") : tx("إضافة إلى السلة")}
        </button>
        <button class="btn secondary icon wish" aria-pressed={sample.wished} aria-label={tx("المفضلة")} title={tx("المفضلة")}
          data-bg={sample.wished ? "accent" : undefined} data-uses={sample.wished ? "accent onAccent" : "border text"} onclick={() => (sample.wished = !sample.wished)}>
          <Icon name="heart" size={18} />
        </button>
      </div>

      <p class="delivery card" data-bg="surface" data-uses="surface border">
        <span class="success" data-uses="success"><Icon name="truck" size={20} /></span>
        <span>
          <strong class="success" data-uses="success">{tx("توصيل مجاني")}</strong>
          <span data-uses="text">{tx("يصل يوم الخميس إن طلبته اليوم.")}</span>
        </span>
      </p>
    </div>
  </div>

  {#if sample.toast === ADDED}
    <div class="toast" role="status" data-bg="text" data-uses="text background">
      <Icon name="circle-check" size={18} />{tx(ADDED)}
      <button onclick={() => { sample.added = false; sample.toast = ""; }}>{tx("تراجع")}</button>
    </div>
  {/if}
</div>

<style>
  .store {
    min-block-size: 100%;
  }
  .bar {
    position: sticky;
    z-index: 2;
    top: 0;
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 12px 20px;
    background: var(--t-surface);
    border-block-end: 1px solid var(--t-border);
  }
  .brand {
    font-size: var(--text-title);
    font-weight: 700;
    white-space: nowrap;
  }
  .crumbs {
    display: flex;
    align-items: center;
    gap: 6px;
    min-inline-size: 0;
    color: var(--t-muted);
    font-size: var(--text-label);
  }
  .crumbs [aria-current] {
    color: var(--t-text);
    font-weight: 600;
  }
  .cart {
    position: relative;
    display: grid;
    place-items: center;
    inline-size: 38px;
    block-size: 38px;
    margin-inline-start: auto;
  }
  .count {
    position: absolute;
    inset-block-start: 2px;
    inset-inline-end: 0;
    display: grid;
    place-items: center;
    min-inline-size: 17px;
    block-size: 17px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--t-primary);
    color: var(--t-on-primary);
    font-size: 11px;
    font-weight: 700;
    line-height: 1;
  }
  .product {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: start;
    gap: 32px;
    padding: 24px 20px 32px;
    max-inline-size: 980px;
    margin-inline: auto;
  }
  .art {
    display: grid;
    place-items: center;
    padding: 12px;
    aspect-ratio: 1;
  }
  .art svg {
    inline-size: 100%;
    max-inline-size: 340px;
  }
  .details {
    display: grid;
    justify-items: start;
    gap: 14px;
  }
  .title {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }
  h3 {
    font-size: var(--text-feature);
    font-weight: 700;
    line-height: 1.25;
  }
  .rating {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    color: var(--t-muted);
    font-size: var(--text-label);
  }
  .stars {
    display: inline-flex;
    gap: 1px;
    color: var(--t-accent);
  }
  .stars :global(svg path) {
    fill: currentColor;
  }
  .covers {
    display: grid;
    gap: 8px;
    border: 0;
    padding: 0;
    margin: 0;
  }
  legend {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 0;
    margin-block-end: 8px;
    font-weight: 600;
    font-size: var(--text-label);
  }
  .hex {
    color: var(--t-muted);
    font-size: var(--text-caption);
    font-weight: 500;
  }
  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .swatch {
    position: relative;
    cursor: pointer;
  }
  .swatch input {
    position: absolute;
    opacity: 0;
    inline-size: 1px;
    block-size: 1px;
    pointer-events: none;
  }
  .swatch span {
    display: block;
    inline-size: 30px;
    block-size: 30px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--t-text) 16%, transparent);
    transition: box-shadow var(--dur-hover) var(--ease-out);
  }
  .swatch input:checked + span {
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--t-text) 16%, transparent),
      0 0 0 3px var(--t-background),
      0 0 0 5px var(--t-text);
  }
  :global(:root.keyboard) .swatch input:focus-visible + span {
    outline: 2px solid var(--t-focus);
    outline-offset: 6px;
  }
  .price {
    font-size: var(--text-feature);
    font-weight: 700;
  }
  .buy {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }
  .quantity {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px;
    border: 1px solid var(--t-border);
    border-radius: 10px;
  }
  .quantity button {
    display: grid;
    place-items: center;
    inline-size: 34px;
    block-size: 34px;
    border-radius: 8px;
  }
  .quantity button:enabled:hover {
    background: color-mix(in srgb, var(--t-text) 7%, transparent);
  }
  .quantity button:disabled {
    color: var(--t-muted);
    cursor: default;
  }
  .quantity span {
    min-inline-size: 22px;
    text-align: center;
    font-weight: 650;
  }
  .add {
    min-inline-size: 168px;
  }
  .wish[aria-pressed="true"] :global(svg path) {
    fill: currentColor;
  }
  .delivery {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    font-size: var(--text-label);
  }
  .delivery > span:last-child {
    display: grid;
  }
  @container (max-width: 640px) {
    .product {
      grid-template-columns: minmax(0, 1fr);
      gap: 20px;
      padding-inline: 14px;
    }
    .art {
      aspect-ratio: auto;
      max-block-size: 240px;
    }
    .art svg {
      max-block-size: 214px;
    }
    .bar {
      padding-inline: 14px;
      gap: 12px;
    }
  }
  @container (max-width: 420px) {
    .crumbs {
      display: none;
    }
    .add {
      min-inline-size: 0;
      flex: 1;
    }
  }
</style>
