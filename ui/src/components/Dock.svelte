<script lang="ts" module>
  /** One action in the dock. `label` is shown as it is, already translated. */
  export interface Act {
    icon: string;
    label: string;
    run: (e: MouseEvent) => unknown;
    disabled?: boolean;
    /** It opens a menu. */
    menu?: boolean;
  }
</script>

<script lang="ts">
  // What a page is for, in a narrow window: its main action in yellow, above the bottom bar, where a thumb reaches it
  // however far the page is scrolled. Beside it stand at most two more, under their names, as in the camera's panel;
  // the rest is in a menu. `lead` is a row above them for what is being worked on right now.
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n";
  import Icon from "./Icon.svelte";

  let { main, before, after, other, lead }: {
    /** `detail` names what the action goes to, on a second line. */
    main: Act & { detail?: string };
    before?: Act;
    after?: Act;
    /** The same main action with a choice, behind an arrow at its end. */
    other?: Pick<Act, "label" | "run">;
    lead?: Snippet;
  } = $props();
</script>

{#snippet act(a: Act)}
  <button class="act" disabled={a.disabled} aria-haspopup={a.menu ? "menu" : undefined} onclick={a.run}><Icon name={a.icon} size={20} /><span>{a.label}</span></button>
{/snippet}

<div class="dock glass glass-thick glass-opaque glass-floating" class:tall={!!lead} role="group" aria-label={t("أزرار الصفحة")}>
  {#if lead}<div class="lead">{@render lead()}</div>{/if}
  <div class="acts">
    {#if before}{@render act(before)}{/if}
    <div class="main">
      <button class="pill pill-accent go" class:joined={!!other} disabled={main.disabled} aria-haspopup={main.menu ? "menu" : undefined} onclick={main.run}>
        <Icon name={main.icon} size={18} /><span class="label"><span dir="auto">{main.label}</span>{#if main.detail}<small dir="auto">{main.detail}</small>{/if}</span>
      </button>
      {#if other}<button class="pill pill-accent other" onclick={other.run} title={other.label} aria-label={other.label} aria-haspopup="menu"><Icon name="chevron-down" size={17} /></button>{/if}
    </div>
    {#if after}{@render act(after)}{/if}
  </div>
</div>

<style>
  .dock {
    position: sticky;
    bottom: calc(var(--bar, 65px) + var(--edge-bottom, env(safe-area-inset-bottom)) + 10px);
    z-index: 6;
    /* A short page still has it at the bottom. */
    margin-top: auto;
    padding: 7px;
    border-radius: 34px;
  }
  .dock.tall {
    border-radius: 28px;
  }
  .lead {
    padding: 5px 7px 10px;
  }
  .acts {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .main {
    flex: 1;
    min-width: 0;
    display: flex;
  }
  .go {
    --tall: 52px;
    flex: 1;
    min-width: 0;
    min-height: var(--tall);
    font-size: var(--text-body);
  }
  .label {
    min-width: 0;
    display: grid;
    line-height: 1.65;
  }
  .label > * {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .label small {
    font-size: var(--text-caption);
    font-weight: 500;
  }
  .label:has(small) {
    line-height: 1.66;
    text-align: start;
  }
  .joined {
    border-start-end-radius: 0;
    border-end-end-radius: 0;
  }
  .other {
    --tall: 52px;
    flex: none;
    min-height: var(--tall);
    padding-inline: 14px 16px;
    border-start-start-radius: 0;
    border-end-start-radius: 0;
    border-inline-start: 1px solid rgb(17 17 17 / 0.28);
  }
  .act {
    flex: none;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 2px;
    --tall: 52px;
    min-width: 76px;
    max-width: 108px;
    min-height: var(--tall);
    padding: 0 5px;
    border-radius: 26px;
    font-size: var(--text-caption);
    font-weight: 500;
    line-height: 1.6;
    cursor: pointer;
    transition: background-color var(--dur-hover) var(--ease-out);
  }
  .act span {
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .act:active {
    background: var(--tint-strong);
  }
  @media (hover: hover) and (pointer: fine) {
    .act:hover:not(:disabled) {
      background: var(--tint);
    }
  }
  .act:disabled {
    opacity: 0.45;
    cursor: default;
  }
  /* On a small phone the words come first: the main one gives up its icon where others stand beside it. */
  @media (max-width: 400px) {
    .act {
      min-width: 62px;
      padding-inline: 3px;
    }
    .go {
      padding-inline: 12px;
    }
    .acts:has(> .act + .main + .act) .go > :global(.icon),
    .joined > :global(.icon) {
      display: none;
    }
  }
  /* A phone turned sideways: one lower row, with the names beside the icons. */
  @media (max-height: 520px) and (min-width: 560px) {
    .dock {
      width: min(100%, 560px);
      box-sizing: border-box;
      align-self: center;
      padding: 5px;
    }
    .act {
      grid-auto-flow: column;
      gap: 7px;
      max-width: 170px;
      padding-inline: 12px;
    }
    .act,
    .go,
    .other {
      --tall: 44px;
    }
    .label {
      grid-auto-flow: column;
      align-items: baseline;
      gap: 8px;
    }
  }
</style>
