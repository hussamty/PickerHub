<script lang="ts">
  // Every pair of a palette: which combinations are readable, for text or for interface elements,
  // with approximate color-vision previews. Rows are the front color, columns the ground. A large
  // palette is shown 12 colors at a time; the filter and the file cover all of it.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { contrastWCAG21 } from "../lib/color-tools";
  import { ratioNumber } from "../lib/contrast";
  import Sheet from "./Sheet.svelte";
  import Choice from "./Choice.svelte";
  import Select from "./Select.svelte";
  import Icon from "./Icon.svelte";

  let { colors, name, onclose }: { colors: { hex: string; name: string }[]; name: string; onclose: () => void } = $props();
  const PAGE = 12;
  const GOALS = [
    { needs: 4.5, label: "نص عادي AA · 4.5" },
    { needs: 7, label: "نص عادي AAA · 7" },
    { needs: 3, label: "نص كبير وواجهة · 3" },
  ];
  let goal = $state(0);
  let only = $state(false);
  let mode = $state(0);
  let row = $state(0);
  let column = $state(0);
  let sims = $state<Record<string, string[]>>({});

  const needs = $derived(GOALS[goal].needs);
  // The same color twice says nothing twice.
  const unique = $derived(colors.filter((c, i) => colors.findIndex((o) => o.hex === c.hex) === i));
  const parts = $derived(Math.ceil(unique.length / PAGE));
  const fronts = $derived(unique.slice(row * PAGE, (row + 1) * PAGE));
  const grounds = $derived(unique.slice(column * PAGE, (column + 1) * PAGE));
  const range = (i: number) => `${i * PAGE + 1}–${Math.min(unique.length, (i + 1) * PAGE)}`;
  // Contrast is the same both ways round, so half the table is counted.
  const passing = $derived.by(() => {
    let n = 0;
    for (let i = 0; i < unique.length; i++) for (let j = i + 1; j < unique.length; j++) if (contrastWCAG21(unique[i].hex, unique[j].hex) >= needs) n++;
    return n;
  });
  const pairs = $derived((unique.length * (unique.length - 1)) / 2);

  $effect(() => {
    if (!mode) return;
    const missing = [...new Set([...fronts, ...grounds].map((c) => c.hex))].filter((h) => !sims[h]);
    if (!missing.length) return;
    ipc
      .visions(missing)
      .then((rows) => (sims = { ...sims, ...Object.fromEntries(missing.map((h, i) => [h, rows[i]])) }))
      .catch((e) => app.fail(e));
  });
  const shown = (hex: string) => (mode ? (sims[hex]?.[mode - 1] ?? hex) : hex);
  const cell = (value: string) => (/^[=+\-@\t]/.test(value) ? `"'${value.replaceAll('"', '""')}"` : `"${value.replaceAll('"', '""')}"`);
  async function save() {
    const lines = [["text", "background", "text_hex", "background_hex", "ratio", "AA", "AA_large_and_UI", "AAA"].join(",")];
    for (const fg of unique)
      for (const bg of unique) {
        if (fg === bg) continue;
        const r = contrastWCAG21(fg.hex, bg.hex);
        if (only && r < needs) continue;
        lines.push([cell(fg.name), cell(bg.name), fg.hex, bg.hex, ratioNumber(r), r >= 4.5, r >= 3, r >= 7].join(","));
      }
    try {
      if (await ipc.exportText(`${name} contrast.csv`, lines.join("\n") + "\n")) app.toast("حُفظ الملف");
    } catch (e) {
      app.fail(e);
    }
  }
</script>

<Sheet title={t("جدول التباين")} {onclose} width={960}>
  <div class="bar">
    <Select label="المطلوب" options={GOALS.map((g) => g.label)} value={goal} onchange={(i) => (goal = i)} width={190} />
    <Select label="محاكاة عمى الألوان" options={["بلا محاكاة", "عمى الأحمر (Protanopia)", "عمى الأخضر (Deuteranopia)", "عمى الأزرق (Tritanopia)", "عمى الألوان الكلي (Achromatopsia)"]} value={mode} onchange={(i) => (mode = i)} />
    <label class="only"><input class="tick" type="checkbox" bind:checked={only} />{t("الواضحة فقط")}</label>
    <span class="grow"></span>
    <button class="pill" onclick={save}><Icon name="download" size={16} />CSV</button>
  </div>
  <p class="muted small">{t("الواضحة: {0} من {1}. لون النص في الصف، ولون الخلفية في العمود.", passing, pairs)}{#if mode}{" "}{t("المحاكاة تقريبية، والقياس للألوان الأصلية.")}{/if}</p>
  {#if parts > 1}
    <div class="bar">
      <span class="muted small">{t("النص")}</span>
      <Select raw label="النص" options={Array.from({ length: parts }, (_, i) => range(i))} value={row} onchange={(i) => (row = i)} />
      <span class="muted small">{t("الخلفية")}</span>
      <Select raw label="الخلفية" options={Array.from({ length: parts }, (_, i) => range(i))} value={column} onchange={(i) => (column = i)} />
    </div>
  {/if}
  <div class="wrap scroll">
    <table>
      <thead>
        <tr><td class="corner"></td>{#each grounds as c (c.hex)}<th scope="col" title="{c.name} · {c.hex}"><span class="chip" style:background={shown(c.hex)}></span><span class="named" dir="auto">{c.name}</span></th>{/each}</tr>
      </thead>
      <tbody>
        {#each fronts as fg (fg.hex)}
          <tr>
            <th scope="row" title="{fg.name} · {fg.hex}"><span class="line"><span class="chip" style:background={shown(fg.hex)}></span><span class="named" dir="auto">{fg.name}</span></span></th>
            {#each grounds as bg (bg.hex)}
              {@const ratio = contrastWCAG21(fg.hex, bg.hex)}
              {@const ok = ratio >= needs}
              <td>
                {#if fg.hex === bg.hex}
                  <span class="same" aria-hidden="true">—</span>
                {:else if only && !ok}
                  <span class="same code" aria-label={t("غير مناسب")}>{ratioNumber(ratio, 1)}</span>
                {:else}
                  <button style:background={shown(bg.hex)} style:color={shown(fg.hex)} aria-label="{fg.name} / {bg.name}: {ratioNumber(ratio)} · {t(ok ? 'مناسب' : 'غير مناسب')}" title="{fg.hex} / {bg.hex}" onclick={() => { app.contrastFg = fg.hex; app.contrastBg = bg.hex; onclose(); app.page = 2; }}>
                    <span class="aa" aria-hidden="true" data-specimen>Aa</span>
                    <span class="ratio code" class:ok aria-hidden="true">{ratioNumber(ratio, 1)}<Icon name={ok ? "check" : "x"} size={12} /></span>
                  </button>
                {/if}
              </td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</Sheet>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 10px;
  }
  .only {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: var(--text-control);
    cursor: pointer;
  }
  .wrap {
    overflow: auto;
    max-height: 58vh;
  }
  table {
    border-collapse: separate;
    border-spacing: 4px;
  }
  th {
    font-weight: 500;
    font-size: var(--text-caption);
    text-align: start;
  }
  thead th {
    max-width: 72px;
  }
  tbody th {
    max-width: 132px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .named {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chip {
    display: inline-block;
    width: 22px;
    height: 22px;
    border-radius: 7px;
    box-shadow: inset 0 0 0 1px var(--line);
    flex: none;
  }
  td button {
    all: unset;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    width: 72px;
    height: 58px;
    border-radius: 10px;
    box-shadow: inset 0 0 0 1px var(--line);
    cursor: pointer;
    --focus-offset: 1px;
  }
  .aa {
    font-weight: 600;
    line-height: 1.2;
  }
  .ratio {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 1px 6px;
    border-radius: 6px;
    background: var(--canvas);
    color: var(--danger);
    font-size: var(--text-caption);
    line-height: 1.4;
  }
  .ratio.ok {
    color: var(--ink);
  }
  .same {
    display: grid;
    place-items: center;
    width: 72px;
    height: 58px;
    color: var(--muted);
    font-size: var(--text-caption);
  }
  .small {
    font-size: var(--text-label);
    margin: 0;
  }
</style>
