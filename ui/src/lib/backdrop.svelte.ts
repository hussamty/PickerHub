// What the contrast page tests text on, kept while the user moves between pages.
import type { Overlay } from "./backdrop";
import type { Gradient } from "./types";

class BackdropState {
  kind = $state<"color" | "gradient" | "picture">("color");
  picture = $state.raw<{ name: string; url: string } | null>(null);
  gradient = $state.raw<Gradient | null>(null);
  /** Where the text stands in the free space: 0 is the reading start and the top, 1 the other end. */
  place = $state.raw<[number, number]>([0, 1]);
  overlay = $state.raw<Overlay | null>(null);
  /** Marks where the text would fail, over the whole picture. */
  marked = $state(false);
  /** A picture dropped on the window while this page is open (components/DropImage.svelte). */
  pending = $state.raw<File | null>(null);

  show(name: string, picture: Blob) {
    if (this.picture) URL.revokeObjectURL(this.picture.url);
    this.picture = { name, url: URL.createObjectURL(picture) };
    this.kind = "picture";
    this.overlay = null;
  }
}
export const backdrop = new BackdropState();
