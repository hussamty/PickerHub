<script lang="ts">
  // "Check for updates" and what comes of it: the same button and the same words in the settings of both apps.
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n";
  import { updates } from "../lib/updates.svelte";
  import Icon from "./Icon.svelte";

  updates.look();
  const offer = $derived(updates.offer);
  /** Notes that only repeat the version say nothing. */
  const notes = $derived(offer?.notes && offer.notes.trim() !== `PickerHub ${offer.version}` ? offer.notes : "");
  const percent = $derived(Math.floor(updates.done * 100));
</script>

{#snippet status()}
  <div class="status" aria-live="polite">
    {#if offer}
      <p>{offer.size ? t("الإصدار {0} متاح ({1} ميغابايت). نسختك {2}.", offer.version, (offer.size / 1048576).toFixed(1), offer.current) : t("الإصدار {0} متاح. نسختك {1}.", offer.version, offer.current)}</p>
      {#if notes}<p class="muted notes prose" dir="auto">{notes}</p>{/if}
    {:else if updates.checked}
      <p class="line"><Icon name="circle-check" size={17} />{t("لديك أحدث إصدار")}</p>
    {/if}
    {#if updates.problem}<p class="line problem"><Icon name="alert-triangle" size={17} />{t(updates.problem)}</p>{/if}
  </div>
{/snippet}

{#snippet working()}
  {#if updates.doing === "fetching"}
    <div class="working">
      <progress max={1} value={updates.done} aria-label={t("تقدّم التنزيل")}></progress>
      <span>{t("جارٍ التنزيل… {0}%", percent)}</span>
    </div>
  {:else if updates.doing === "installing"}
    <p>{t("جارٍ التثبيت…")}</p>
  {/if}
{/snippet}

{#if updates.supported === false}
  <p class="muted">{t("نزّل الإصدارات الجديدة من صفحة المشروع")}</p>
{:else if app.phone}
  <div class="phone">
    {@render status()}
    {#if updates.doing === "fetching" || updates.doing === "installing"}
      {@render working()}
    {:else if offer}
      <button class="pill pill-accent" onclick={() => updates.install()}><Icon name="download" size={18} />{t("تنزيل التحديث وتثبيته")}</button>
      <p class="muted">{t("يطلب أندرويد موافقتك قبل التثبيت. وفي أول مرة يطلب أيضاً أن تسمح لتطبيق PickerHub بتثبيت التطبيقات. تبقى مكتبتك كما هي.")}</p>
    {:else}
      <button class="pill" disabled={!updates.supported || !!updates.doing} onclick={() => updates.check()}><Icon name="refresh" size={18} />{t(updates.doing ? "جارٍ البحث…" : "البحث عن التحديثات")}</button>
    {/if}
  </div>
{:else}
  <div class="row">
    <button class="pill" disabled={!updates.supported || !!updates.doing} onclick={() => updates.check()}><Icon name="refresh" size={16} />{t(updates.doing === "checking" ? "جارٍ البحث…" : "البحث عن التحديثات")}</button>
    {#if offer}
      <button class="pill pill-accent" disabled={!!updates.doing} onclick={() => updates.install()}>{t("تثبيت {0} وإعادة التشغيل", offer.version)}</button>
    {/if}
  </div>
  {@render status()}
  {@render working()}
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding-block: 8px;
  }
  .phone {
    display: grid;
  }
  .phone .pill {
    --tall: 50px;
    min-height: var(--tall);
    width: 100%;
    font-size: var(--text-body);
  }
  p {
    margin: 0;
    font-size: var(--text-label);
  }
  .status {
    display: grid;
    gap: 4px;
  }
  /* It stays on the page while it has nothing to say, so that what it says is read out, and takes no room then. */
  .phone .status:has(p),
  .phone .pill {
    margin-bottom: 12px;
  }
  .phone .pill:last-child {
    margin-bottom: 0;
  }
  .phone .status p:not(.muted) {
    font-size: var(--text-control);
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .problem {
    color: var(--danger);
  }
  .notes {
    white-space: pre-line;
    max-height: 8em;
    overflow-y: auto;
  }
  .working {
    display: grid;
    gap: 6px;
    max-width: 360px;
    font-size: var(--text-label);
    font-variant-numeric: tabular-nums;
  }
  .phone .working {
    max-width: none;
    padding-block: 4px;
  }
  progress {
    display: block;
    width: 100%;
    height: 8px;
    appearance: none;
    border: 0;
    border-radius: 99px;
    overflow: hidden;
    background: var(--tint-strong);
  }
  progress::-webkit-progress-bar {
    background: transparent;
  }
  progress::-webkit-progress-value {
    border-radius: 99px;
    background: var(--accent-stroke);
    transition: inline-size var(--dur-hover) linear;
  }
</style>
