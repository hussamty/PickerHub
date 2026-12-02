// The last analysed picture, kept while the user moves between pages.
import type { ImageResult } from "./types";
class Images {
  generation = 0;
  busy = $state(false);
  count = $state(16);
  comparisons = $state<{ name: string; colors: string[] }[]>([]);
  result = $state<ImageResult | null>(null);
  /** Leaders draw out once per picture; returning to the page shows them at rest. */
  drawn = $state(false);
  /** An image dropped anywhere in the window (DropImage), waiting for the Image analysis page. */
  pending = $state<File | null>(null);
}
export const images = new Images();

/** The images the core reads: PNG, JPEG and WebP, by type, or by name when the system gives none. */
export function isImage(file: File): boolean {
  return /^image\/(png|jpe?g|webp)$/i.test(file.type) || (!/^image\//i.test(file.type) && /\.(png|jpe?g|webp)$/i.test(file.name));
}
