<script lang="ts">
  // The theme's fonts: headings and body text, each for Arabic and for English. A specimen is drawn
  // with the font's own file; when that file is not here, the theme keeps the font's name and says so
  // rather than showing something else in its place.
  import { app } from "../lib/app.svelte";
  import { ipc } from "../lib/ipc";
  import { t } from "../lib/i18n";
  import { refocus } from "../lib/forge.svelte";
  import { fonts } from "../lib/fonts.svelte";
  import { SAMPLES, SCRIPT_NAMES } from "../lib/fonts";
  import { FONT_PAGE } from "../lib/tools";
  import type { FontScript, FoundFont, TextRole, ThemeDocument, ThemeFont } from "../lib/types";
  import Icon from "./Icon.svelte";
  import FontSpecimen from "./FontSpecimen.svelte";

  let { theme }: { theme: ThemeDocument } = $props();
  const ROLES: { id: TextRole; name: string; size: number }[] = [
    { id: "heading", name: "العناوين", size: 34 },
    { id: "body", name: "نص الفقرات", size: 20 },
  ];
  const slots = $derived(
    ROLES.map((r) => ({
      ...r,
      places: (["arabic", "latin"] as const).map((script) => ({ script, key: `${r.id}-${script}`, font: theme.typography?.[r.id]?.[script] })),
    })),
  );
  /** Where each chosen font is on this device: null when it is not, absent while that is unknown. */
  let found = $state.raw<Record<string, FoundFont | null>>({});
  $effect(() => {
    const wanted = slots.flatMap((r) => r.places).filter((p): p is typeof p & { font: ThemeFont } => !!p.font);
    let current = true;
    if (wanted.length)
      ipc
        .fontFind(wanted.map(({ font: { family, weight, italic, sha256, index } }) => ({ family, weight, italic, sha256, index })))
        .then((list) => current && (found = Object.fromEntries(wanted.map((p, i) => [p.key, list[i]]))))
        .catch(() => current && (found = {}));
    return () => {
      current = false;
    };
  });
  async function remove(role: TextRole, script: FontScript) {
    if (await app.edit([{ op: "setThemeFont", id: theme.id, role, script, font: null }], "أُزيل الخط من المظهر")) refocus(`[data-font="${role}-${script}"] button`);
  }
</script>

<div class="fonts">
  {#each slots as role (role.id)}
    <section aria-labelledby="forge-font-{role.id}">
      <h3 id="forge-font-{role.id}">{t(role.name)}</h3>
      {#each role.places as { script, key, font } (key)}
        {@const here = font && found[key]}
        <div class="slot" data-font={key}>
          <span class="muted script">{t(SCRIPT_NAMES[script])}</span>
          <div class="specimen" dir={!font ? undefined : script === "arabic" ? "rtl" : "ltr"}>
            {#if here}
              <FontSpecimen font={here} text={SAMPLES[role.id][script]} size={role.size} label={t("النص مرسوماً بخط {0} {1}", font!.family, font!.style)} />
            {:else if !font}
              <span class="muted">{t("لم يُختر خط")}</span>
            {/if}
          </div>
          {#if font}
            <div class="about">
              <span class="name"><bdi>{font.family}</bdi> <bdi class="muted">{font.style}</bdi></span>
              {#if here === null}
                <span class="note"><Icon name="alert-triangle" size={14} />{t("هذا الخط غير موجود على هذا الجهاز. اسمه وبياناته محفوظة في المظهر.")}</span>
              {:else if here && !here.exact}
                <span class="note"><Icon name="info-circle" size={14} />{t("نسخة أخرى من {0} هي المتاحة هنا.", font.family)}</span>
              {/if}
            </div>
          {/if}
          <div class="acts">
            <button class="pill pill-quiet" onclick={() => (app.page = FONT_PAGE)}><Icon name="typography" size={16} />{t(font ? "تغيير من صورة" : "اختيار خط من صورة")}</button>
            {#if font}
              <button class="round" onclick={() => remove(role.id, script)} title={t("إزالة الخط من المظهر")} aria-label={`${t("إزالة الخط من المظهر")}: ${font.family}`}><Icon name="trash" size={16} /></button>
            {/if}
          </div>
        </div>
      {/each}
    </section>
  {/each}
  {#if slots.some((r) => r.places.some((p) => p.font && found[p.key] === null))}
    <p class="muted">{t("إن كان الخط لديك في ملف، أضفه من مكتشف الخطوط.")} <button class="link" onclick={() => { fonts.libraryAsked = true; app.page = FONT_PAGE; }}>{t("إضافة خطوط")}</button></p>
  {/if}
</div>

<style>
  .fonts { display: grid; gap: 26px; }
  h3 { font-weight: 600; margin-bottom: 4px; }
  .slot { display: grid; grid-template-columns: 76px minmax(0, 1fr) auto; grid-template-areas: "script specimen acts" ". about acts"; align-items: center; gap: 4px 18px; padding: 14px 0; min-height: 76px; }
  .slot + .slot { border-top: 1px solid var(--line); }
  .script { grid-area: script; font-size: var(--text-label); }
  .specimen { grid-area: specimen; overflow: hidden; }
  .about { grid-area: about; display: grid; gap: 2px; font-size: var(--text-label); }
  .acts { grid-area: acts; display: flex; align-items: center; gap: 6px; }
  .name { font-weight: 600; }
  .name .muted { font-weight: 400; }
  .note { display: flex; align-items: center; gap: 6px; color: var(--muted); }
  p { font-size: var(--text-label); }
  .link { all: unset; cursor: pointer; color: var(--ink); text-decoration: underline; text-underline-offset: 3px; }
  :global(:root.keyboard) .link:focus-visible { outline: 2px solid var(--accent-stroke); outline-offset: 3px; border-radius: 4px; }
  @container (max-width: 600px) {
    .slot { grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: "script acts" "specimen specimen" "about about"; }
  }
</style>
