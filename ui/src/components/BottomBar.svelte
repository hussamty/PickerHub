<script lang="ts">
  // The navigation of a narrow window: the four tools most work passes through, and the rest one press away in
  // the same three groups as the side bar, with the settings after them. Every place keeps its icon and its name
  // whatever is open. Wide windows have the side bar (Spine.svelte) instead.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { BAR, GROUPS, TOOLS } from "../lib/tools";
  import Icon from "./Icon.svelte";
  import Sheet from "./Sheet.svelte";

  type Tool = { title: string; icon: string };
  let { bar = BAR, groups = GROUPS, tools = TOOLS }: { bar?: readonly { page: number; name: string }[]; groups?: readonly { name: string; pages: readonly number[] }[]; tools?: readonly Tool[] } = $props();
  let open = $state(false);
  const listed = $derived(bar.some((x) => x.page === app.page));
  function go(page: number) {
    open = false;
    app.page = page;
  }
</script>

<nav class="bottom glass-surface glass-thick glass-opaque glass-elevated" aria-label={t("التنقل")}>
  {#each bar as x (x.page)}
    <button data-tool={x.page} class:on={app.page === x.page} aria-current={app.page === x.page ? "page" : undefined} onclick={() => go(x.page)}>
      <span class="mark"><Icon name={tools[x.page].icon} size={21} /></span><span class="name">{t(x.name)}</span>
    </button>
  {/each}
  <button class:on={!listed} aria-haspopup="dialog" aria-expanded={open} onclick={() => (open = true)}>
    <span class="mark"><Icon name="layout-grid" size={21} /></span><span class="name">{t("المزيد")}</span>
  </button>
</nav>

{#if open}
  <Sheet title={t("كل الأدوات")} onclose={() => (open = false)}>
    {#each groups as group (group.name)}
      <section aria-label={t(group.name)}>
        <h3 class="eyebrow">{t(group.name)}</h3>
        <div class="tiles">
          {#each group.pages as i (i)}<button data-tool={i} class:on={app.page === i} aria-current={app.page === i ? "page" : undefined} onclick={() => go(i)}><Icon name={tools[i].icon} size={22} /><span>{t(tools[i].title)}</span></button>{/each}
        </div>
      </section>
    {/each}
    <div class="tiles last">
      <button class="settings" onclick={() => { open = false; app.settingsOpen = true; }}><Icon name="settings" size={22} /><span>{t("الإعدادات")}</span></button>
    </div>
  </Sheet>
{/if}

<style>
  .bottom {
    position: absolute;
    z-index: var(--z-spine);
    inset-inline: 0;
    bottom: 0;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    padding: 6px 8px calc(6px + var(--edge-bottom, env(safe-area-inset-bottom)));
    border-top: 1px solid var(--glass-rim);
  }
  .bottom button {
    display: grid;
    justify-items: center;
    gap: 1px;
    min-width: 0;
    min-height: 52px;
    align-content: center;
    font-size: 11.5px;
    font-weight: 500;
    /* Room for the dots under a last ي: the names are cut to their line. */
    line-height: 1.68;
    color: var(--muted);
    border-radius: 14px;
    cursor: pointer;
  }
  .mark {
    display: grid;
    place-items: center;
    width: 54px;
    height: 30px;
    border-radius: 99px;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  .name {
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .bottom .on {
    color: var(--ink);
    font-weight: 600;
  }
  .bottom .on .mark {
    background: var(--color-brand);
    color: var(--color-brand-ink);
  }
  /* A phone turned sideways has little height to give: the names stand beside the icons. */
  @media (max-height: 520px) and (min-width: 560px) {
    .bottom {
      padding-block: 4px calc(4px + var(--edge-bottom, env(safe-area-inset-bottom)));
    }
    .bottom button {
      grid-auto-flow: column;
      align-items: center;
      justify-content: center;
      gap: 8px;
      min-height: 44px;
      font-size: 13px;
    }
    .mark {
      width: 40px;
    }
  }
  h3 {
    margin-bottom: 8px;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(148px, 1fr));
    gap: 8px;
  }
  .last {
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }
  .tiles button {
    display: flex;
    align-items: center;
    gap: 11px;
    --tall: 54px;
    min-height: var(--tall);
    padding: 6px 14px;
    border-radius: 16px;
    border: 1px solid var(--line);
    font-size: var(--text-control);
    font-weight: 500;
    line-height: 1.35;
    text-align: start;
    cursor: pointer;
  }
  .settings {
    grid-column: 1 / -1;
  }
  .tiles button:hover {
    background: var(--tint);
  }
  .tiles .on {
    background: var(--color-brand);
    color: var(--color-brand-ink);
    border-color: transparent;
    font-weight: 600;
  }
</style>
