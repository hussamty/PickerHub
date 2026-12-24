// The projects page's state and what can be done with a project from anywhere (lib/projects.ts says what one is).
import { app, type MenuItem } from "./app.svelte";
import { artFor } from "./art";
import { shownNames } from "./color-names";
import { newThemeId } from "./forge";
import { t, tr } from "./i18n";
import { ipc } from "./ipc";
import { projectFiles, type Cover } from "./project-page";
import { lead, projectsIn, size, type Kind, type Project, type Thing } from "./projects";
import { PROJECT_PAGE } from "./tools";
import type { Op } from "./types";

class Projects {
  /** The project on show, by name; empty for all of them. */
  open = $state("");
  readonly list = $derived(app.ws ? projectsIn(app.ws, app.language) : []);
  readonly current = $derived(this.list.find((p) => p.name === this.open) ?? null);
  #covers = $state<Record<string, Cover>>({});
  #asked = new Set<string>();

  /** A project's poster: its own colors in a composition its name decides. Nothing until the engine has said
   *  which color does what, and for a project without colors. */
  cover(p: Project): Cover | null {
    const colors = lead(p);
    const key = colors.join();
    if (colors.length && !this.#asked.has(key)) {
      this.#asked.add(key);
      queueMicrotask(() => ipc.paletteAssign(colors).then(({ view }) => (this.#covers[key] = { art: artFor([p.name, key]), five: view.colors }), () => {}));
    }
    return this.#covers[key] ?? null;
  }
  show(name: string) {
    this.open = name;
    app.page = PROJECT_PAGE;
  }
  /** Asks for a name no project has yet. */
  async #name(title: string, value = ""): Promise<string | null> {
    const name = (await app.prompt(title, value, "اسم المشروع"))?.trim().slice(0, 100);
    if (!name || name === value) return null;
    if (name.toLowerCase() !== value.toLowerCase() && this.list.some((p) => p.name.toLowerCase() === name.toLowerCase())) {
      app.fail("يوجد مشروع بهذا الاسم. اختر اسماً آخر.");
      return null;
    }
    return name;
  }
  /** A project starts with its moodboard: a name is only there with something in it, and work starts there. */
  async make() {
    const name = await this.#name("مشروع جديد");
    if (!name) return;
    if (await app.edit([{ op: "saveBoard", board: { id: newThemeId(), name, collection: name, items: [] } }])) this.show(name);
  }
  async rename(p: Project) {
    const name = await this.#name("إعادة التسمية", p.name);
    if (name && (await app.edit([{ op: "renameProject", from: p.name, to: name }], "صار اسم المشروع {0}", { args: [name] })) && this.open === p.name) this.open = name;
  }
  /** The page goes back to all projects, as this one is gone; if the edit is taken back, it is on show again. */
  remove(p: Project, contents: boolean) {
    return app.edit([{ op: "deleteProject", name: p.name, contents }], contents ? "حُذف المشروع {0} وما فيه" : "فُكّ المشروع {0}، وما كان فيه باقٍ في المكتبة", { args: [p.name] });
  }
  /** Puts things in a project, or out of every one with an empty name. */
  put(list: Pick<Thing, "kind" | "id">[], project: string, name: string): Promise<boolean> {
    const ops = list.map(({ kind, id }): Op => ({ op: "setProject", kind, id, project }));
    if (!project) return app.edit(ops, "أُخرج {0} من المشروع", { args: [name] });
    return app.edit(ops, list.length > 1 ? "أُضيفت العناصر ({0}) إلى {1}" : "أُضيف {0} إلى {1}", { args: [list.length > 1 ? list.length : name, project] });
  }
  /** "Project…" in another tool's menu: which one, a new one, or none. */
  async choose(kind: Kind, id: string, name: string, now: string, anchor?: DOMRect) {
    const others = this.list.filter((p) => p.name !== now);
    const rows: MenuItem[] = [...others.map((p) => ({ label: p.name, raw: true, hint: String(size(p)), colors: lead(p) })), "مشروع جديد…", ...(now ? [t("إخراجه من {0}", now)].map((label) => ({ label, raw: true })) : [])];
    const i = await app.choose("المشروع", rows, anchor);
    if (i == null) return;
    if (i < others.length) return this.put([{ kind, id }], others[i].name, name);
    if (i > others.length) return this.put([{ kind, id }], "", name);
    const fresh = await this.#name("مشروع جديد");
    if (fresh) await this.put([{ kind, id }], fresh, name);
  }
  async export(p: Project) {
    try {
      const colors = lead(p);
      const cover = colors.length ? { art: artFor([p.name, colors.join()]), five: (await ipc.paletteAssign(colors)).view.colors } : null;
      const own = $state.snapshot(p) as Project;
      const swatches = own.palettes.flatMap((x) => x.colors);
      const names = await shownNames(swatches);
      swatches.forEach((c, i) => (c.name = names[i]));
      const { pages, places } = projectFiles(own, cover, app.language, (text, ...args) => tr(app.language, text, ...args));
      const saved = await ipc.projectExport(p.name, pages, places);
      if (!saved) return;
      if (saved.missing) app.toast("حُفظ {0}، وينقصه من الصور {1}: ليست على هذا الجهاز.", undefined, [saved.file, saved.missing]);
      else app.toast("حُفظ {0}", undefined, [saved.file]);
    } catch (e) { app.fail(e); }
  }
  async import() {
    try {
      const added = await ipc.projectOpen();
      if (!added) return;
      app.set(added.snapshot);
      this.show(added.name);
      app.toast(added.missing ? "أُضيف المشروع {0}. صور لم تُقرأ: {1}" : "أُضيف المشروع {0}", undefined, [added.name, added.missing], app.takeBack());
    } catch (e) { app.fail(e); }
  }
}
export const projects = new Projects();
