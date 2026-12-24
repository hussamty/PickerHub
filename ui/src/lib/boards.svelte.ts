// The open moodboard and its pictures. Boards are saved whole, one edit for each change, so the library's own
// undo takes back a move or a deletion here like anywhere else.
import { app } from "./app.svelte";
import { MAX_ITEMS, sizeFor, type Board, type BoardItem, type BoardPicture } from "./boards";
import { newThemeId } from "./forge";
import { t } from "./i18n";
import { ipc } from "./ipc";
import { isImage, readable } from "./pictures";

class Boards {
  id = $state("");
  /** Pictures on their way in. */
  adding = $state(0);
  /** Files dropped on the window while the page is open (components/DropImage.svelte). */
  pending = $state.raw<File[]>([]);
  #urls = $state<Record<string, string>>({});
  #asked = new Set<string>();

  get list(): Board[] {
    return app.ws?.boards ?? [];
  }
  get current(): Board | undefined {
    return this.list.find((b) => b.id === this.id) ?? this.list[0];
  }
  /** The address of a picture, once it is read; "" while it is, "missing" when this device doesn't have it. */
  url(file: string): string {
    if (!this.#asked.has(file)) {
      this.#asked.add(file);
      queueMicrotask(() =>
        ipc.boardPicture(file).then(
          (bytes) => (this.#urls[file] = URL.createObjectURL(new Blob([bytes], { type: file.endsWith("png") ? "image/png" : "image/jpeg" }))),
          () => (this.#urls[file] = "missing"),
        ),
      );
    }
    return this.#urls[file] ?? "";
  }
  /** Forgets that a picture was missing: a restored library may have brought it. */
  again() {
    for (const [file, url] of Object.entries(this.#urls)) if (url === "missing") { delete this.#urls[file]; this.#asked.delete(file); }
  }
  save(board: Board, done?: string, args?: string[]) {
    return app.edit([{ op: "saveBoard", board: $state.snapshot(board) as Board }], done, args ? { args } : undefined);
  }
  async make(name: string, items: BoardItem[] = []): Promise<boolean> {
    const id = newThemeId();
    if (!(await this.save({ id, name, items }))) return false;
    this.id = id;
    return true;
  }
  /** The board things are added to; the first one is made when there is none. */
  async #open(): Promise<Board | undefined> {
    if (!this.current) await this.make(t("لوحة إلهام"));
    return this.current;
  }
  async add(items: Omit<BoardItem, "id">[], done?: string): Promise<boolean> {
    const board = await this.#open();
    if (!board || !items.length) return false;
    if (board.items.length + items.length > MAX_ITEMS) {
      app.fail("اللوحة ممتلئة: 200 عنصر على الأكثر.");
      return false;
    }
    return this.save({ ...board, items: [...board.items, ...items.map((i) => ({ ...i, id: newThemeId() }))] }, done, done ? [board.name] : undefined);
  }
  /** Keeps pictures and puts them on the board, one after the other. What can't be read is named. */
  async addPictures(files: readonly File[]) {
    const left: string[] = [];
    this.adding += files.length;
    for (const file of files) {
      try {
        if (!isImage(file)) throw new Error();
        const bytes = await (await readable(file)).arrayBuffer();
        await this.#place(await ipc.boardPictureAdd(new Uint8Array(bytes)), file.name.replace(/\.[^.]*$/, ""));
      } catch (e) {
        if ((e as { code?: string })?.code === "pictures_full") { app.fail(e); this.adding = 0; return; }
        left.push(file.name);
      } finally { this.adding = Math.max(0, this.adding - 1); }
    }
    if (left.length) app.toast("لم تُضف: {0}", undefined, [left.slice(0, 3).join(app.language === "ar" ? "، " : ", ") + (left.length > 3 ? "…" : "")]);
  }
  async paste() {
    this.adding++;
    try {
      const picture = await ipc.boardPicturePaste();
      if (picture) await this.#place(picture, t("صورة ملصقة"));
    } catch (e) { app.fail(e); }
    this.adding = Math.max(0, this.adding - 1);
  }
  #place(p: BoardPicture, name: string) {
    return this.add([{ kind: "picture", size: sizeFor(p.width, p.height), picture: { ...p, name: name.slice(0, 80) } }]);
  }
  change(item: BoardItem, change: Partial<BoardItem>) {
    const board = this.current!;
    return this.save({ ...board, items: board.items.map((i) => (i.id === item.id ? { ...i, ...change } : i)) });
  }
  remove(item: BoardItem) {
    const board = this.current!;
    return this.save({ ...board, items: board.items.filter((i) => i.id !== item.id) }, "حُذف من {0}", [board.name]);
  }
  /** The picture's own bytes, for the tools that read pictures. */
  async file(p: BoardPicture): Promise<File> {
    const type = p.file.endsWith("png") ? "image/png" : "image/jpeg";
    return new File([await ipc.boardPicture(p.file)], (p.name || t("صورة")) + (type === "image/png" ? ".png" : ".jpg"), { type });
  }
}
export const boards = new Boards();
