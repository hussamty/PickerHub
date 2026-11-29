<script lang="ts">
  // Semantic roles saved with a palette, independent of its swatches, with CSS and DTCG token export.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { isHex, normalHex } from "../lib/actions";
  import { ROLES, ROLE_LABELS, type Palette } from "../lib/types";
  import Sheet from "./Sheet.svelte";
  import { hex, repairPair, oklch, perceptual } from "../lib/color-tools";
  import { contrastWCAG21 } from "colorjs.io/fn";
  import Choice from "./Choice.svelte";

  import { tick } from "svelte";
  let { palette, onclose, focusRole }: { palette: Palette; focusRole?: string; onclose: () => void } = $props();
  let values = $state<Record<string, string>>(Object.fromEntries(ROLES.map((r) => [r, palette.roles[r] ?? ""])));
  let dark = $state(app.theme === "dark");
  let feedback = $state("");
  const primary = $derived(isHex(values.primary) ? normalHex(values.primary) : null);
  const primaryInk = $derived(primary === null ? "var(--ink)" :
    contrastWCAG21(primary, "#fff") > contrastWCAG21(primary, "#000") ? "#fff" : "#000");
  $effect(() => {
    const id = focusRole;
    if (id) tick().then(() => document.getElementById("role-" + id)?.focus());
  });

  function read(): Record<string, string> | null {
    const out: Record<string, string> = {};
    for (const r of ROLES) {
      const v = values[r].trim();
      if (!v) continue;
      if (!isHex(v)) { app.fail("أدخل ست خانات HEX."); return null; }
      out[r] = normalHex(v);
    }
    return out;
  }
  function generate() {
    const seed = oklch(app.ws!.color);
    const tone = (l: number, c: number) => hex(perceptual(l, c, seed[2]));
    const background = tone(dark ? 0.16 : 0.98, 0.018),
      primary = app.ws!.color;
    values = {
      background,
      surface: tone(dark ? 0.22 : 0.94, 0.025),
      text: tone(dark ? 0.95 : 0.16, 0.025),
      muted: tone(dark ? 0.76 : 0.43, 0.026),
      border: tone(dark ? 0.43 : 0.78, 0.03),
      primary: repairPair(primary, background, 1, 4.5, "fg") ?? primary,
      accent: tone(dark ? 0.78 : 0.46, 0.16),
    };
    check();
  }
  async function save() {
    const roles = read();
    if (roles && (await app.edit([{ op: "setRoles", id: palette.id, roles }]))) onclose();
  }
  async function exportAs(kind: "css" | "tokens" | "tailwind") {
    const roles = read();
    if (!roles) return;
    try {
      const [name, text] = await ipc.semantic(kind, { [dark ? "dark" : "light"]: roles });
      if (await ipc.exportText(name, text)) app.toast("حُفظ الملف");
    } catch (e) {
      app.fail(e);
    }
  }
  async function check() {
    const roles = read();
    if (!roles) return;
    const rows = await ipc.contrastChecks(roles);
    feedback = rows.length === 0 ? t("عيّن النص والخلفية لفحص التباين.")
      : rows.map((c) => `${c.foreground} / ${c.background}: ${c.ratio.toFixed(2)}:1 · AA ${c.aa ? "✓" : "×"}`).join("\n");
  }
</script>

<Sheet title={t("أدوار الألوان")} {onclose} width={520}>
  <p class="muted small">{t("أدوار محفوظة مستقلة. اترك الدور فارغاً لاستبعاده.")}</p>
  <div class="role-preview" style:background={isHex(values.background) ? normalHex(values.background) : "var(--canvas)"} style:color={isHex(values.text) ? normalHex(values.text) : "var(--ink)"}>
    {t("تصميم واضح للجميع")}
    <span style:background={primary ?? "var(--canvas)"} style:color={primaryInk}>Aa</span>
  </div>
  <span>{t("مظهر التصدير")}</span>
  <Choice options={["فاتح", "داكن"]} value={dark ? 1 : 0} onchange={(i) => (dark = i === 1)} />
  <button class="pill" onclick={generate}>{t("توليد الأدوار من اللون الحالي")}</button>
  <div class="rows">
    {#each ROLES as r}
      <label class="role">
        <span class="swatch" style:background={isHex(values[r]) ? normalHex(values[r]) : "transparent"}></span>
        <span class="label">{t(ROLE_LABELS[r])}</span>
        <input id={"role-"+r} class="field code" dir="ltr" bind:value={values[r]} placeholder="#RRGGBB" maxlength="7" />
        <button class="pill" type="button" onclick={() => (values[r] = app.ws!.color)}>{t("استخدام اللون المحدد")}</button>
      </label>
    {/each}
  </div>
  {#if feedback}<pre class="feedback code">{feedback}</pre>{/if}
  <div class="row">
    <button class="pill pill-accent" onclick={save}>{t("حفظ")}</button>
    <button class="pill" onclick={() => exportAs("css")}>CSS</button>
    <button class="pill" onclick={() => exportAs("tailwind")}>Tailwind v4</button>
    <button class="pill" onclick={() => exportAs("tokens")}>Design tokens</button>
    <button class="pill" onclick={check}>{t("فحص التباين")}</button>
  </div>
</Sheet>

<style>
  .role-preview { display: flex; align-items: center; justify-content: space-between; padding: 20px; border-radius: 14px; }
  .role-preview span { padding: 4px 10px; border-radius: 6px; }
  .rows {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .role {
    display: grid;
    grid-template-columns: 24px 110px 1fr auto;
    align-items: center;
    gap: 10px;
  }
  .swatch {
    width: 24px;
    height: 24px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .label {
    font-weight: 600;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .feedback {
    margin: 0;
    padding: 12px;
    border-radius: 12px;
    background: var(--tint);
    font-size: var(--text-label);
    white-space: pre-wrap;
  }
  .small {
    font-size: var(--text-label);
    margin: 0;
  }
</style>
