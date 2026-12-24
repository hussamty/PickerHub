<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import Sheet from "./Sheet.svelte";
  import Menu from "./Menu.svelte";

  let value = $state("");
  $effect(() => { if (app.dialog?.kind === "prompt") value = app.dialog.value; });

  function close(result: unknown) {
    const d = app.dialog;
    app.dialog = null;
    if (!d) return;
    if (d.kind === "confirm") d.resolve(result === true);
    else if (d.kind === "prompt") d.resolve(typeof result === "string" ? result : null);
    else d.resolve(typeof result === "number" ? result : null);
  }
</script>

{#if app.dialog}
  {@const d = app.dialog}
  {#if d.kind === "choose"}
    <Menu title={t(d.title)} items={d.options} anchor={d.anchor} onpick={(i) => close(i)} />
  {:else}
    <Sheet title={t(d.title)} onclose={() => close(null)} width={420}>
      {#if d.kind === "confirm"}
        {#if d.body}<p class="muted">{t(d.body)}</p>{/if}
        <div class="row">
          <button class="pill" class:danger={d.danger} class:pill-accent={!d.danger} onclick={() => close(true)}>{t(d.action ?? (d.danger ? "حذف" : "متابعة"))}</button>
          <button class="pill" onclick={() => close(false)}>{t("إلغاء")}</button>
        </div>
      {:else}
        <form onsubmit={(e) => { e.preventDefault(); if (value.trim()) close(value.trim()); }}>
          <input class="field" dir="auto" aria-label={t(d.title)} bind:value placeholder={d.placeholder ? t(d.placeholder) : ""} maxlength="100" />
          <div class="row">
            <button class="pill pill-accent" type="submit" disabled={!value.trim()}>{t("حفظ")}</button>
            <button class="pill" type="button" onclick={() => close(null)}>{t("إلغاء")}</button>
          </div>
        </form>
      {/if}
    </Sheet>
  {/if}
{/if}

<style>
  .row {
    display: flex;
    gap: 8px;
    margin-top: 4px;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  p {
    margin: 0;
  }
  .danger {
    background: var(--danger);
    color: var(--canvas);
    border-color: transparent;
    font-weight: 600;
  }
  .danger:hover {
    background: color-mix(in srgb, var(--danger) 88%, var(--ink));
  }
</style>
