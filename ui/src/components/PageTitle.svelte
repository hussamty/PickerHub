<script lang="ts">
  // The title of a page in a narrow window: what the tool is for in one line beneath it or, inside something that was
  // opened there (a project, a theme), its name with the way back.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";
  let { title, about }: { title: string; about: string } = $props();
</script>

{#if app.level}<button class="round" onclick={app.level.back} title={t("رجوع")} aria-label={t("رجوع") + ": " + title}><Icon name="chevron-left" size={19} class="flip-rtl" /></button>{/if}
<div class="words">
  <h1 dir="auto">{app.level?.title || title}</h1>
  <p class="muted">{app.level ? title : about}</p>
</div>

<style>
  .words {
    flex: 1;
    min-width: 0;
    display: grid;
    align-content: center;
    min-height: 48px;
  }
  h1,
  p {
    margin: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  h1 {
    font-size: var(--text-heading);
    font-weight: 700;
    line-height: 1.65;
  }
  p {
    font-size: var(--text-caption);
    line-height: 1.6;
  }
</style>
