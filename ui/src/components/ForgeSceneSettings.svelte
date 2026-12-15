<script lang="ts">
  // The settings sample: a side list that scrolls to each part, an account card, a form whose address
  // is checked when it is saved (with radios, a switch and a checkbox), and a danger zone whose
  // confirmation opens over the page. Nothing is sent anywhere.
  import { tick } from "svelte";
  import { tr } from "../lib/i18n";
  import type { SampleState } from "../lib/forge";
  import Icon from "./Icon.svelte";

  let { language, sample = $bindable() }: { language: string; sample: SampleState } = $props();
  const tx = (text: string, ...args: (string | number)[]) => tr(language, text, ...args);
  const uid = $props.id();
  const AREAS = ["الحساب", "الإشعارات", "حذف المشروع"];
  const FREQUENCIES = ["يومياً", "أسبوعياً", "شهرياً"];
  /** The message shown once the project is deleted, by its source text. */
  const DELETED = "حُذف المشروع";

  const valid = $derived(/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(sample.email.trim()));
  const status = $derived(sample.submitted ? (valid ? "success" : "danger") : sample.dirty ? "warning" : "");
  const NOTICE: Record<string, [string, string]> = {
    success: ["circle-check", "حُفظت التغييرات"],
    danger: ["alert-triangle", "أدخل عنوان بريد صالحاً."],
    warning: ["clock", "لم تُحفظ التغييرات."],
  };

  function edited() {
    sample.dirty = true;
    sample.submitted = false;
  }
  function save(e: SubmitEvent) {
    e.preventDefault();
    sample.submitted = true;
    if (valid) sample.dirty = false;
  }
  function reset() {
    Object.assign(sample, { email: "", frequency: 1, digest: true, mentions: false, submitted: false, dirty: false });
  }

  // A part chosen in the side list scrolls this pane's frame to it.
  let parts: HTMLElement[] = $state([]);
  $effect(() => {
    const target = parts[sample.area];
    const screen = target?.closest<HTMLElement>(".screen");
    if (target && screen) screen.scrollTop = sample.area === 0 ? 0 : target.offsetTop - 16;
  });

  // The confirmation takes focus in the pane where it was asked for, and gives it back.
  let opener: HTMLElement | null = null;
  let keep = $state<HTMLButtonElement>();
  async function ask(e: MouseEvent) {
    opener = e.currentTarget as HTMLElement;
    sample.confirm = true;
    await tick();
    keep?.focus();
  }
  function answer(remove: boolean) {
    sample.confirm = false;
    if (remove) sample.toast = DELETED;
    opener?.focus();
    opener = null;
  }
  function dialogKey(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopPropagation();
    answer(false);
  }
</script>

<div class="settings" data-bg="background" data-uses="background">
  <div class="areas" role="group" aria-label={tx("أقسام الإعدادات")}>
    <h3 data-uses="text">{tx("الإعدادات")}</h3>
    {#each AREAS as area, i}
      <button class="area" aria-current={sample.area === i ? "true" : undefined} data-bg={sample.area === i ? "surface" : undefined}
        data-uses={sample.area === i ? "surface text primary" : "muted"} onclick={() => (sample.area = i)}>{tx(area)}</button>
    {/each}
  </div>

  <div class="column">
    <div class="card account" role="group" data-bg="surface" data-uses="surface border" bind:this={parts[0]} aria-label={tx("الحساب")}>
      <span class="avatar large" data-bg="accent" data-uses="accent onAccent" aria-hidden="true">{tx("نع")}</span>
      <div class="who">
        <strong data-uses="text">{tx("نور عزيز")}</strong>
        <span class="sub" data-uses="muted" dir="ltr">noor@atlas.example</span>
      </div>
      <span class="badge accent" data-bg="accent" data-uses="accent onAccent">{tx("مسؤولة")}</span>
    </div>

    <!-- Unnamed, so it is no landmark: two panes would name two forms alike. -->
    <form class="card form" novalidate data-bg="surface" data-uses="surface border" bind:this={parts[1]} onsubmit={save}>
      <div class="intro">
        <h4 id="{uid}-title" data-uses="text">{tx("إشعارات الفريق")}</h4>
        <p class="sub" data-uses="muted">{tx("اختر ما يصلك من أخبار المشروع ومتى.")}</p>
      </div>

      <div class="entry">
        <label class="label" for="{uid}-email" data-uses="text">{tx("البريد الإلكتروني")}</label>
        <div class="input" data-bg="background" data-uses={status === "danger" ? "background danger text" : "background border text"}>
          <input id="{uid}-email" type="email" dir="ltr" autocomplete="off" spellcheck="false" placeholder="name@example.com" bind:value={sample.email} oninput={edited}
            aria-invalid={status === "danger"} aria-describedby="{uid}-email-hint" />
        </div>
        <p id="{uid}-email-hint" class="hint" class:error={status === "danger"} data-uses={status === "danger" ? "danger" : "muted"}>
          {status === "danger" ? tx("أدخل عنوان بريد صالحاً.") : tx("نرسل الملخص إلى هذا العنوان.")}
        </p>
      </div>

      <fieldset class="entry">
        <legend class="label" data-uses="text">{tx("عدد مرات الإرسال")}</legend>
        <div class="options">
          {#each FREQUENCIES as frequency, i}
            <label class="choice-row" data-uses="text">
              <input type="radio" name="{uid}-frequency" checked={sample.frequency === i} onchange={() => { sample.frequency = i; edited(); }} />
              <span class="dot" data-uses={sample.frequency === i ? "primary" : "muted"}></span>{tx(frequency)}
            </label>
          {/each}
        </div>
      </fieldset>

      <label class="choice-row apart" data-uses="text">
        <span class="stack">
          <span>{tx("ملخص أسبوعي للمشاريع")}</span>
          <span class="hint" data-uses="muted">{tx("كل أحد صباحاً، بتوقيتك.")}</span>
        </span>
        <input type="checkbox" role="switch" bind:checked={sample.digest} onchange={edited} />
        <span class="knob" data-uses={sample.digest ? "primary onPrimary" : "muted background"}></span>
      </label>
      <label class="choice-row" data-uses="text">
        <input type="checkbox" bind:checked={sample.mentions} onchange={edited} />
        <span class="box" data-uses={sample.mentions ? "primary onPrimary" : "muted"}></span>{tx("الإشارات إليّ فقط")}
      </label>

      <!-- Announced as it changes: what saving did, or that there is something left to save. -->
      <div class="live" role="status">
        {#if status}
          <p class="notice alert {status}" data-uses="{status} border text">
            <Icon name={NOTICE[status][0]} size={18} />
            <strong>{tx(NOTICE[status][1])}</strong>
          </p>
        {/if}
      </div>

      <div class="actions">
        <button type="button" class="btn quiet" data-uses="text" onclick={reset}>{tx("إلغاء")}</button>
        <button type="submit" class="btn primary" disabled={status === "success"} data-bg={status === "success" ? "surface" : "primary"}
          data-uses={status === "success" ? "surface border muted" : "primary onPrimary"}>{tx("حفظ")}</button>
      </div>
    </form>

    <div class="card zone" role="group" data-bg="surface" data-uses="surface border" bind:this={parts[2]} aria-labelledby="{uid}-zone">
      <div class="intro">
        <h4 id="{uid}-zone" data-uses="text">{tx("حذف المشروع")}</h4>
        <p class="sub" data-uses="muted">{tx("يبقى في المحذوفات ٣٠ يوماً، ثم يُحذف نهائياً.")}</p>
      </div>
      <button class="btn danger-line" data-uses="danger" aria-haspopup="dialog" onclick={ask}><Icon name="trash" size={16} />{tx("حذف المشروع")}</button>
    </div>
  </div>

  {#if sample.confirm}
    <div class="scrim" data-uses="text">
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div class="dialog" role="alertdialog" aria-labelledby="{uid}-confirm" aria-describedby="{uid}-confirm-text" data-bg="surface" data-uses="surface border" tabindex="-1" onkeydown={dialogKey}>
        <h4 id="{uid}-confirm" data-uses="text">{tx("حذف المشروع؟")}</h4>
        <p id="{uid}-confirm-text" class="sub" data-uses="muted">{tx("يُنقل «تحديث الهوية» وملفاته إلى المحذوفات.")}</p>
        <div class="actions">
          <button class="btn secondary" bind:this={keep} data-uses="border text" onclick={() => answer(false)}>{tx("إلغاء")}</button>
          <button class="btn danger" data-bg="danger" data-uses="danger background" onclick={() => answer(true)}>{tx("حذف")}</button>
        </div>
      </div>
    </div>
  {/if}
  {#if sample.toast === DELETED}
    <div class="toast" role="status" data-bg="text" data-uses="text background">
      <Icon name="circle-check" size={18} />{tx(DELETED)}
      <button onclick={() => (sample.toast = "")}>{tx("تراجع")}</button>
    </div>
  {/if}
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 200px minmax(0, 1fr);
    align-items: start;
    gap: 24px;
    min-block-size: 100%;
    padding: 22px 20px 28px;
  }
  .areas {
    position: sticky;
    top: 0;
    display: grid;
    gap: 2px;
  }
  h3 {
    padding: 0 10px 10px;
    font-size: var(--text-feature);
    font-weight: 700;
    line-height: 1.25;
  }
  .area {
    position: relative;
    padding: 8px 12px;
    border-radius: 10px;
    text-align: start;
    color: var(--t-muted);
    font-weight: 550;
    font-size: var(--text-control);
  }
  .area:hover {
    color: var(--t-text);
    background: color-mix(in srgb, var(--t-text) 6%, transparent);
  }
  .area[aria-current] {
    color: var(--t-text);
    font-weight: 650;
    background: var(--t-surface);
    box-shadow: inset 0 0 0 1px var(--t-border);
  }
  .area[aria-current]::before {
    content: "";
    position: absolute;
    inset-block: 9px;
    inset-inline-start: 0;
    inline-size: 3px;
    border-radius: 3px;
    background: var(--t-primary);
  }
  .column {
    display: grid;
    gap: 16px;
    max-inline-size: 620px;
  }
  .account {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px 18px;
  }
  .avatar.large {
    inline-size: 44px;
    block-size: 44px;
    font-size: var(--text-label);
  }
  .who {
    display: grid;
    flex: 1;
    min-inline-size: 0;
  }
  .who .sub {
    font-size: var(--text-label);
    text-align: start;
  }
  .form {
    display: grid;
    gap: 20px;
    padding: 22px;
  }
  .intro {
    display: grid;
    gap: 4px;
  }
  h4 {
    font-size: var(--text-title);
    font-weight: 650;
    line-height: 1.35;
  }
  .intro .sub {
    font-size: var(--text-label);
  }
  .entry {
    display: grid;
    gap: 6px;
    border: 0;
    padding: 0;
    margin: 0;
    min-inline-size: 0;
  }
  legend {
    padding: 0;
    margin-block-end: 6px;
  }
  .options {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 22px;
  }
  .apart {
    justify-content: space-between;
  }
  .stack {
    display: grid;
  }
  .live:empty {
    display: none;
  }
  .notice {
    align-items: center;
  }
  .notice strong {
    font-size: var(--text-body);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: 10px;
  }
  .zone {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px;
    padding: 18px 22px;
  }
  .dialog h4 {
    font-size: var(--text-heading);
  }
  .dialog .actions {
    margin-block-start: 10px;
  }
  @container (max-width: 640px) {
    .settings {
      grid-template-columns: minmax(0, 1fr);
      padding-inline: 14px;
    }
    .areas {
      position: static;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
    }
    h3 {
      inline-size: 100%;
      padding-inline: 0;
    }
    .area[aria-current]::before {
      display: none;
    }
    .form {
      padding: 18px;
    }
  }
</style>
