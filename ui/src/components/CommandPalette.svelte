<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { ipc } from "../lib/ipc";
  import { pick } from "../lib/pick";
  import { exportColors } from "../lib/actions";
  import { TOOLS } from "../lib/tools";
  import Sheet from "./Sheet.svelte";
  let { onclose }: { onclose: () => void } = $props();
  let query = $state(""),
    index = $state(0);
  type Command = { id: string; label: string; run: () => unknown };
  const matches = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const commands: Command[] = TOOLS.map((tool, i) => ({ id: "page-" + i, label: t(tool.title), run: () => (app.page = i) }));
    commands.push(
      { id: "pick", label: t("القطّارة"), run: pick },
      { id: "settings", label: t("الإعدادات"), run: () => (app.settingsOpen = true) },
      {
        id: "theme", label: t("المظهر"),
        run: () =>
          app.edit([
            { op: "setting", key: "followSystemTheme", value: false },
            { op: "setting", key: "theme", value: app.theme === "dark" ? "light" : "dark" },
          ]),
      },
      { id: "language", label: t("اللغة"), run: () => app.setting("language", app.language === "en" ? "ar" : "en") },
      { id: "backup", label: t("تنزيل نسخة احتياطية"), run: () => ipc.backupExport() },
      {
        id: "export", label: t("تصدير اللوحة"),
        run: () => {
          const p = app.palette;
          if (p)
            return exportColors(
              p.name,
              p.colors.map((c) => [c.name, c.hex]),
            );
        },
      },
    );
    for (const palette of app.ws!.palettes)
      commands.push({
        id: "palette-" + palette.id, label: palette.name,
        run: () => {
          app.paletteId = palette.id;
          app.page = 1;
        },
      });
    function copyCommand(name: string, hex: string, format: "HEX" | "RGB" | "OKLCH"): Command {
      return { id: "copy/" + hex + "/" + format, label: [name, hex, format].filter(Boolean).join(" · "),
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
    const results = commands.filter((command) => command.label.toLowerCase().includes(q)).slice(0, 40);
    if (q)
      for (const palette of app.ws!.palettes)
        for (const color of palette.colors) {
          if (results.length >= 40) return results;
          if (!(color.name + " " + color.hex).toLowerCase().includes(q)) continue;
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

<Sheet title={t("الأوامر")} {onclose}>
  <input
    class="field"
    aria-label={t("بحث")}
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
  <details>
    <summary>{t("اختصارات لوحة المفاتيح")}</summary>
    <dl>
      {#each [["الأوامر", app.platform === "macos" ? "⌘ K" : "Ctrl+K"], ["القطّارة","F8"], ["تراجع",app.platform === "macos" ? "⌘ Z" : "Ctrl+Z"], ["إعادة",app.platform === "macos" ? "⇧ ⌘ Z" : "Ctrl+Shift+Z / Ctrl+Y"], ["إغلاق","Esc"]] as [label, key]}
        <div><dt>{t(label)}</dt><dd><kbd dir="ltr">{key}</kbd></dd></div>
      {/each}
    </dl>
  </details>
  {#each matches as command, i}<button
      id={"command-" + i}
      class="pill"
      class:pill-accent={i === index}
      onclick={() => execute(command)}
    >
      {command.label}
    </button>{/each}
</Sheet>

<style>
  summary { cursor: pointer; }
  dl { margin: 8px 0; }
  dl div { display: flex; justify-content: space-between; gap: 12px; }
  dd { margin: 0; }
</style>
