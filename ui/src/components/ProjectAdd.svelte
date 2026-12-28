<script lang="ts">
  // What goes into a project: things from the library, several at a time, or something new made for it.
  import { app } from "../lib/app.svelte";
  import { newPalette, openGradient, openRoles } from "../lib/actions";
  import { boards } from "../lib/boards.svelte";
  import { newThemeId } from "../lib/forge";
  import { fold } from "../lib/gallery";
  import { gradientFrom } from "../lib/gradient";
  import { t } from "../lib/i18n";
  import { KINDS, KIND_LABELS, things, type Kind, type Project } from "../lib/projects";
  import { projects } from "../lib/projects.svelte";
  import { BOARD_PAGE, FORGE_PAGE } from "../lib/tools";
  import { forge } from "../lib/forge.svelte";
  import Choice from "./Choice.svelte";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  let { project, kind = "palette", onclose }: { project: Project; kind?: Kind; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let shown = $state<Kind>(kind);
  let query = $state("");
  let chosen = $state<string[]>([]);
  const key = (x: { kind: string; id: string }) => `${x.kind}/${x.id}`;
  const all = $derived(things(app.ws!).filter((x) => x.project !== project.name));
  const rows = $derived(all.filter((x) => x.kind === shown && (!query.trim() || fold(x.name).includes(fold(query.trim())))));
  const first = $derived(project.palettes.find((p) => p.colors.length));

  /** Makes something new in the project and opens it where it is worked on. */
  const fresh = $derived.by((): { label: string; run: () => unknown } => {
    if (shown === "palette")
      return {
        label: t("لوحة جديدة…"),
        run: async () => {
          if (!(await newPalette("", []))) return;
          await app.edit([{ op: "setProject", kind: "palette", id: app.paletteId, project: project.name }]);
          app.page = 1;
        },
      };
    if (shown === "theme") return first ? { label: t("مظهر من {0}", first.name), run: () => openRoles(first) } : { label: t("مظهر من صورة"), run: () => { forge.themeId = ""; app.page = FORGE_PAGE; } };
    if (shown === "gradient") {
      const gradient = gradientFrom(first?.name ?? project.name, first ? first.colors.slice(0, 5).map((c) => c.hex) : [app.ws!.color]);
      return { label: first ? t("تدرج من {0}", first.name) : t("تدرج جديد"), run: () => openGradient({ ...gradient, collection: project.name }) };
    }
    return {
      label: t("لوحة إلهام جديدة"),
      run: async () => {
        const id = newThemeId();
        if (!(await app.edit([{ op: "saveBoard", board: { id, name: project.name, collection: project.name, items: [] } }]))) return;
        boards.id = id;
        app.page = BOARD_PAGE;
      },
    };
  });
  async function add() {
    const list = all.filter((x) => chosen.includes(key(x)));
    if (list.length && (await projects.put(list, project.name, list[0].name))) onclose();
  }
</script>

<Sheet title={t("إضافة إلى {0}", project.name)} {onclose} width={620}>
  <div class="top">
    <Choice options={KINDS.map((k) => KIND_LABELS[k])} value={KINDS.indexOf(shown)} onchange={(i) => (shown = KINDS[i])} label="النوع" />
    <button class="pill" onclick={() => { onclose(); fresh.run(); }}><Icon name="plus" size={16} />{fresh.label}</button>
  </div>
  {#if all.filter((x) => x.kind === shown).length > 8}
    <input class="field" type="search" bind:value={query} placeholder={t("بحث بالاسم")} aria-label={t("بحث بالاسم")} maxlength="80" />
  {/if}
  {#if rows.length}
    <ul class="scroll" aria-label={t(KIND_LABELS[shown])}>
      {#each rows as x (key(x))}
        <li>
          <label>
            <input class="tick" type="checkbox" value={key(x)} bind:group={chosen} />
            <span class="colors" aria-hidden="true">{#each x.colors.slice(0, 6) as hex, i (i)}<i style:background={hex}></i>{/each}</span>
            <span class="name"><strong dir="auto">{x.name}</strong>{#if x.project}<span class="muted">{t("في مشروع {0}", x.project)}</span>{/if}</span>
          </label>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="muted none">{t(query.trim() ? "لا شيء بهذا الاسم." : "كل ما في مكتبتك من هذا النوع في المشروع.")}</p>
  {/if}
  <div class="row">
    <button class="pill pill-accent" disabled={!chosen.length} onclick={add}>{chosen.length ? t("إضافة ({0})", chosen.length) : t("إضافة")}</button>
    <button class="pill" onclick={onclose}>{t("إلغاء")}</button>
  </div>
</Sheet>

<style>
  .top,
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .top {
    justify-content: space-between;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: min(46vh, 400px);
    overflow: auto;
    border-block: 1px solid var(--line);
  }
  label {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 50px;
    padding: 5px 8px;
    border-radius: 12px;
    cursor: pointer;
  }
  label:hover {
    background: var(--tint);
  }
  .colors {
    flex: none;
    display: flex;
    width: 88px;
    height: 32px;
    border-radius: 9px;
    overflow: hidden;
    background: var(--tint-strong);
    box-shadow: 0 0 0 1px var(--line);
  }
  .colors i {
    flex: 1;
  }
  .name {
    flex: 1;
    min-width: 0;
    line-height: 1.7;
  }
  .name > * {
    display: block;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  strong {
    font-weight: 600;
  }
  .name .muted {
    font-size: var(--text-caption);
  }
  .none {
    margin: 0;
    padding: 26px 0;
    white-space: normal;
    text-align: center;
  }
</style>
