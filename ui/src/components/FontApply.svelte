<script lang="ts">
  // Puts a font in a theme: which theme, for which text, in which script.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { SCRIPT_NAMES } from "../lib/fonts";
  import { forge } from "../lib/forge.svelte";
  import { FORGE_PAGE } from "../lib/tools";
  import type { FontCandidate, FontScript, TextRole } from "../lib/types";
  import Sheet from "./Sheet.svelte";
  import Select from "./Select.svelte";
  import Toggle from "./Toggle.svelte";
  import Icon from "./Icon.svelte";

  let { candidate, script, onclose }: { candidate: FontCandidate; script: FontScript; onclose: () => void } = $props();
  const ROLES: { id: TextRole; name: string }[] = [
    { id: "heading", name: "العناوين" },
    { id: "body", name: "نص الفقرات" },
  ];
  const themes = $derived(app.ws?.themes ?? []);
  let chosen = $state(Math.max(0, (app.ws?.themes ?? []).findIndex((d) => d.id === forge.themeId)));
  const theme = $derived(themes[Math.min(chosen, themes.length - 1)]);
  let roles = $state<Record<TextRole, boolean>>({ heading: true, body: false });
  // svelte-ignore state_referenced_locally
  let scripts = $state<Record<FontScript, boolean>>({ latin: script === "latin", arabic: script === "arabic" });
  const covered = $derived((["arabic", "latin"] as const).filter((s) => candidate.scripts.includes(s)));
  const places = $derived(ROLES.filter((r) => roles[r.id]).flatMap((r) => covered.filter((s) => scripts[s]).map((s) => ({ role: r.id, script: s }))));
  const replaced = $derived([...new Set(places.map((p) => theme?.typography?.[p.role]?.[p.script]?.family).filter((f) => f && f !== candidate.family))]);
  let busy = $state(false);

  async function apply() {
    if (!theme || !places.length || busy) return;
    busy = true;
    try {
      const { faceId, style, weight, italic, axes } = candidate;
      const font = await ipc.fontPortable(faceId, { style, weight, italic, axes: { ...axes } });
      if (await app.edit(places.map((p) => ({ op: "setThemeFont" as const, id: theme.id, ...p, font })))) {
        app.toast("أُضيف {0} إلى «{1}»", undefined, [candidate.family, theme.name]);
        onclose();
      }
    } catch (e) {
      app.fail(e);
    } finally {
      busy = false;
    }
  }
  function toForge() {
    onclose();
    app.page = FORGE_PAGE;
  }
</script>

<Sheet title={t("استخدام {0} في مظهر", candidate.family)} {onclose} width={480}>
  {#if theme}
    <div class="pick"><span class="eyebrow">{t("المظهر")}</span><Select options={themes.map((d) => d.name)} raw value={chosen} onchange={(i) => (chosen = i)} label="المظهر" /></div>
    <fieldset>
      <legend class="eyebrow">{t("مكان الاستخدام")}</legend>
      {#each ROLES as r}<Toggle label={r.name} checked={roles[r.id]} onchange={(v) => (roles[r.id] = v)} />{/each}
    </fieldset>
    {#if covered.length > 1}
      <fieldset>
        <legend class="eyebrow">{t("للنصوص")}</legend>
        {#each covered as s}<Toggle label={SCRIPT_NAMES[s]} checked={scripts[s]} onchange={(v) => (scripts[s] = v)} />{/each}
      </fieldset>
    {/if}
    {#if replaced.length}<p class="muted">{t("سيحل محل {0}، ويمكنك التراجع.", replaced.join(t("، ")))}</p>{/if}
    <div class="row">
      <button class="pill pill-accent" disabled={!places.length || busy} onclick={apply}><Icon name="check" size={16} />{t("إضافة إلى المظهر")}</button>
      {#if !places.length}<span class="muted">{t("اختر موضعاً واحداً على الأقل.")}</span>{/if}
    </div>
  {:else}
    <p>{t("لا مظاهر في مكتبتك بعد. أنشئ مظهراً من صورة، ثم عد لإضافة الخط إليه.")}</p>
    <div class="row"><button class="pill pill-accent" onclick={toForge}><Icon name="wand" size={16} />{t("فتح تصميم المظهر")}</button></div>
  {/if}
</Sheet>

<style>
  .pick { display: grid; gap: 6px; }
  fieldset { display: flex; flex-wrap: wrap; gap: 4px 28px; border: 0; padding: 0; margin: 0; }
  p, .row span { font-size: var(--text-label); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
</style>
