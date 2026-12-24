// The last analysed picture, kept while the user moves between pages.
import type { Compared } from "./shared-colors";
import type { ImageResult } from "./types";
class Images {
  generation = 0;
  busy = $state(false);
  count = $state(16);
  comparisons = $state<Compared[]>([]);
  /** Files a comparison left out, and why. */
  leftOut = $state<{ name: string; why: string }[]>([]);
  result = $state<ImageResult | null>(null);
  /** Leaders draw out once per picture; returning to the page shows them at rest. */
  drawn = $state(false);
  /** An image dropped anywhere in the window (DropImage), waiting for the Image analysis page. */
  pending = $state<File | null>(null);
}
export const images = new Images();
