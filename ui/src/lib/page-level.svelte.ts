// What is open inside the page on show, one step down: a project, a theme, a palette of the gallery. Called while the
// page is set up, it follows `read()`; in a narrow window the page's title says where you are and leads back
// (components/PageTitle.svelte), and going back on a phone closes it before the page itself.
import { onDestroy } from "svelte";
import { app } from "./app.svelte";

export interface Level {
  title: string;
  back: () => void;
}
export function pageLevel(read: () => Level | null) {
  let own: Level | null = null;
  const leave = () => {
    if (own && app.level === own) app.level = null;
    own = null;
  };
  $effect(() => {
    const now = read();
    if (now) app.level = own = now;
    else leave();
  });
  onDestroy(leave);
}
