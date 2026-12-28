<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { shownNames } from "../lib/color-names";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import { pick } from "../lib/pick";
  import { addTo, checkContrast, exportColors, makeTheme, newPalette, openGradient } from "../lib/actions";
  import { fold } from "../lib/gallery";
  import { gradientFrom } from "../lib/gradient";
  import { projects } from "../lib/projects.svelte";
  import { studio } from "../lib/studio.svelte";
  import { TOOLS } from "../lib/tools";
  import type { Palette } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";
  let { onclose }: { onclose: () => void } = $props();
  let query = $state(""),
    index = $state(0);
  type Command = { id: string; label: string; icon?: string; run: () => unknown };
  /** What can be done with a palette, from anywhere. */
  function tasks(p: Palette): Command[] {
    const source = async () => { const names = await shownNames(p.colors); return { name: p.name, colors: p.colors.map((c, i) => ({ hex: c.hex, name: names[i] })) }; };
    const hexes = () => p.colors.map((c) => c.hex);
    const has = p.colors.length > 0;
    return has
      ? [
          { id: "contrast-" + p.id, icon: "contrast-2", label: t("فحص تباين {0}", p.name), run: async () => checkContrast(await source()) },
          { id: "theme-" + p.id, icon: "wand", label: t("مظهر من {0}", p.name), run: async () => makeTheme(await source()) },
          { id: "gradient-" + p.id, icon: "color-swatch", label: t("تدرج من {0}", p.name), run: () => openGradient(gradientFrom(p.name, hexes())) },
          { id: "work-" + p.id, icon: "eye", label: t("معاينة {0} في تصميم", p.name), run: () => studio.show(p.name, hexes()) },
          { id: "export-" + p.id, icon: "download", label: t("تصدير {0}", p.name), run: async () => exportColors(p.name, (await source()).colors.map((c) => [c.name, c.hex])) },
        ]
      : [];
  }
  const matches = $derived.by(() => {
    const q = fold(query.trim());
    const p = app.palette!;
    // What to do first, then where to go.
    const commands: Command[] = [];
    commands.push(
      { id: "pick", icon: "color-picker", label: t("القطّارة"), run: pick },
      { id: "new", icon: "plus", label: t("لوحة جديدة"), run: () => newPalette("", []) },
      { id: "add", icon: "plus", label: t("إضافة {0} إلى {1}", app.ws!.color, p.name), run: () => addTo(p.id, [app.ws!.color]) },
      { id: "search", icon: "search", label: t("بحث في كل الألوان"), run: () => { app.page = 1; app.searching = true; } },
      { id: "import", icon: "upload", label: t("استيراد لوحة"), run: () => app.importPalette() },
      { id: "project-new", icon: "folder", label: t("مشروع جديد"), run: () => projects.make() },
      { id: "project-open", icon: "folder", label: t("فتح مشروع…"), run: () => projects.import() },
      ...tasks(p),
      ...TOOLS.map((tool, i) => ({ id: "page-" + i, icon: tool.icon, label: t(tool.title), run: () => (app.page = i) })),
      { id: "gallery", icon: "layout-grid", label: t("معرض اللوحات"), run: () => { app.daily.place = "gallery"; app.page = 6; } },
      { id: "settings", icon: "settings", label: t("الإعدادات"), run: () => (app.settingsOpen = true) },
      {
        id: "theme", icon: "sun", label: t("المظهر"),
        run: () =>
          app.edit([
            { op: "setting", key: "followSystemTheme", value: false },
            { op: "setting", key: "theme", value: app.theme === "dark" ? "light" : "dark" },
          ]),
      },
      { id: "language", icon: "typography", label: t("اللغة"), run: () => app.setting("language", app.language === "en" ? "ar" : "en") },
      { id: "backup", icon: "device-floppy", label: t("تنزيل نسخة احتياطية"), run: () => ipc.backupExport() },
      ...(app.ws!.history.length ? [{ id: "clear-history", icon: "trash", label: t("مسح السجل"), run: () => app.edit([{ op: "clearHistory" }], "مُسح السجل ({0})", { args: [app.ws!.history.length] }) }] : []),
    );
    for (const project of projects.list)
      commands.push(
        { id: "project-" + project.name, icon: "folder", label: t("مشروع {0}", project.name), run: () => projects.show(project.name) },
        { id: "project-export-" + project.name, icon: "download", label: t("تصدير مشروع {0}", project.name), run: () => projects.export(project) },
      );
    for (const palette of app.ws!.palettes) {
      commands.push({ id: "palette-" + palette.id, icon: "palette", label: palette.name, run: () => { app.paletteId = palette.id; app.page = 1; } });
      // The other palettes' tasks come up when they are asked for by name.
      if (q && palette.id !== p.id && fold(palette.name).split(/\s+/).some((word) => word.length > 1 && q.includes(word))) commands.push(...tasks(palette));
    }
    function copyCommand(name: string, hex: string, format: "HEX" | "RGB" | "OKLCH"): Command {
      return { id: "copy/" + hex + "/" + format, icon: "copy", label: [name, hex, format].filter(Boolean).join(" · "),
        run: async () => app.copy((await ipc.describe(hex)).formats[format], true) };
    }
    if (!q) {
      const recent: Command[] = [];
      for (const id of app.recentCommands) {
        const action = commands.find((item) => item.id === id);
        if (action) recent.push(action);
        else {
          const [, hex, format] = id.split("/");
          if (id.startsWith("copy/") && /^#[A-Fa-f0-9]{6}$/.test(hex) && (format === "HEX" || format === "RGB" || format === "OKLCH"))
            recent.push(copyCommand("", hex, format));
        }
      }
      return [...recent, ...commands.filter((item) => !app.recentCommands.includes(item.id))].slice(0, 40);
    }
    const results = commands.filter((command) => { const label = fold(command.label); return q.split(/\s+/).every((word) => label.includes(word)); }).slice(0, 40);
    if (q)
      for (const palette of app.ws!.palettes)
        for (const color of palette.colors) {
          if (results.length >= 40) return results;
          if (!fold(color.name + " " + color.hex).includes(q)) continue;
          for (const format of ["HEX", "RGB", "OKLCH"] as const)
            if (results.length < 40) results.push(copyCommand(color.name, color.hex, format));
        }
    return results;
  });
  async function execute(command?: Command) {
    if (command) {
      onclose();
      try {
        await command.run();
        app.recentCommands = [command.id, ...app.recentCommands.filter((id) => id !== command.id)].slice(0, 5);
      } catch (e) {
        app.fail(e);
      }
    }
  }
</script>

<Sheet title={t("الأوامر")} {onclose} width={520}>
  <input
    class="field"
    role="combobox"
    aria-label={t("بحث")}
    aria-expanded="true"
    aria-controls="command-list"
    aria-activedescendant={matches.length ? "command-" + index : undefined}
    aria-autocomplete="list"
    placeholder={t("ابحث عن أداة أو لوحة أو لون")}
    bind:value={query}
    oninput={() => (index = 0)}
    onkeydown={(e) => {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        index = Math.max(0, Math.min(matches.length - 1, index + (e.key === "ArrowDown" ? 1 : -1)));
        document.getElementById("command-" + index)?.scrollIntoView({ block: "nearest" });
      }
      if (e.key === "Enter") {
        e.preventDefault();
        execute(matches[index]);
      }
    }}
  />
  {#if matches.length}
    <ul id="command-list" class="list" role="listbox" aria-label={t("الأوامر")}>
      {#each matches as command, i}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id={"command-" + i} role="option" aria-selected={i === index} class:active={i === index} onclick={() => execute(command)} onpointermove={() => (index = i)}>
          {#if command.icon}<Icon name={command.icon} size={17} />{/if}
          <span class="label" dir="auto">{command.label}</span>
          {#if !query && app.recentCommands.includes(command.id)}<span class="hint">{t("حديثاً")}</span>{/if}
        </li>
      {/each}
    </ul>
  {:else}
    <p class="muted empty">{t("لا نتائج. جرّب اسم أداة أو لوحة أو رمز لون.")}</p>
  {/if}
  <details>
    <summary>{t("اختصارات لوحة المفاتيح")}</summary>
    <dl>
      {#each [["الأوامر", app.platform === "macos" ? "⌘ K" : "Ctrl+K"], ["القطّارة", "F8"], ["فتح أداة", app.platform === "macos" ? "⌘ 1…9, 0" : "Ctrl+1…9, 0"], ["الإعدادات", app.platform === "macos" ? "⌘ ," : "Ctrl+,"], ["تراجع", app.platform === "macos" ? "⌘ Z" : "Ctrl+Z"], ["إعادة", app.platform === "macos" ? "⇧ ⌘ Z" : "Ctrl+Shift+Z / Ctrl+Y"], ["إغلاق", "Esc"]] as [label, key]}
        <div><dt>{t(label)}</dt><dd><kbd>{key}</kbd></dd></div>
      {/each}
    </dl>
  </details>
</Sheet>

<style>
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: min(48vh, 420px);
    overflow-y: auto;
    scrollbar-width: thin;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 40px;
    padding: 0 14px;
    border-radius: 12px;
    font-size: var(--text-control);
    font-weight: 500;
    cursor: pointer;
    --hand: pointer;
  }
  li.active {
    background: var(--color-brand);
    color: var(--color-brand-ink);
  }
  .label {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .hint {
    font-size: var(--text-caption);
    opacity: 0.7;
  }
  .empty {
    margin: 8px 4px;
  }
  summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-label);
  }
  dl {
    margin: 10px 0 0;
    display: grid;
    gap: 6px;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
</style>
