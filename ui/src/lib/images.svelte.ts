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
}
export const images = new Images();
