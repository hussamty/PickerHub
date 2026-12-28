<script lang="ts">
  import { t } from "../lib/i18n";
  import { themeVars } from "../lib/forge";
  import type { ThemeToken } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { roles, mode, spot }: { roles: Record<string, ThemeToken>; mode: string; spot: string } = $props();
</script>

<figure class="preview" style={themeVars(roles)} style:color-scheme={mode} data-spot={spot || undefined} aria-label={t("معاينة مباشرة على واجهة جاهزة")}>
  <div class="ui" data-specimen aria-hidden="true" data-uses="background">
    <div class="sample" data-uses="surface border">
      <div class="row">
        <span class="avatar" data-uses="accent onAccent">{t("رن")}</span>
        <span class="title">
          <strong data-uses="text">{t("فريق التصميم")}</strong>
          <span data-uses="muted">{t("مراجعة الألوان")}</span>
        </span>
        <span class="btn primary" data-uses="primary onPrimary focus">{t("مشاركة")}</span>
      </div>
      <div class="row states">
        <span data-uses="success"><Icon name="circle-check" size={15} />{t("نشط")}</span>
        <span data-uses="warning"><Icon name="clock" size={15} />{t("قيد المراجعة")}</span>
        <span data-uses="danger"><Icon name="alert-triangle" size={15} />{t("متأخر")}</span>
      </div>
    </div>
  </div>
</figure>

<style>
  figure { min-width: 0; border-radius: 16px; }
  .ui { position: relative; padding: 12px; background: var(--t-background); border-radius: inherit; font-size: var(--text-label); }
  .sample { background: var(--t-surface); border: 1px solid var(--t-border); border-radius: 12px; padding: 14px 16px; }
  .row, .states span { display: flex; align-items: center; flex-wrap: wrap; gap: 12px; }
  .title { display: grid; margin-inline-end: auto; color: var(--t-muted); }
  strong { color: var(--t-text); font-size: var(--text-body); }
  .avatar { display: grid; place-items: center; background: var(--t-accent); color: var(--t-on-accent); width: 40px; height: 40px; border-radius: 50%; font-weight: 700; }
  .primary { background: var(--t-primary); color: var(--t-on-primary); padding: 7px 16px; border-radius: 8px; font-weight: 600; outline: 2px solid var(--t-focus); outline-offset: 2px; }
  .states { margin-top: 12px; gap: 8px 20px; }
  .states span { gap: 5px; font-weight: 550; }
  [data-uses="success"] { color: var(--t-success); }
  [data-uses="warning"] { color: var(--t-warning); }
  [data-uses="danger"] { color: var(--t-danger); }
  .preview [data-uses] {
    transition: box-shadow var(--dur-hover) var(--ease-out);
  }
  .preview[data-spot="surface"] [data-uses~="surface"],
  .preview[data-spot="border"] [data-uses~="border"],
  .preview[data-spot="text"] [data-uses~="text"],
  .preview[data-spot="muted"] [data-uses~="muted"],
  .preview[data-spot="primary"] [data-uses~="primary"],
  .preview[data-spot="onPrimary"] [data-uses~="onPrimary"],
  .preview[data-spot="accent"] [data-uses~="accent"],
  .preview[data-spot="onAccent"] [data-uses~="onAccent"],
  .preview[data-spot="focus"] [data-uses~="focus"],
  .preview[data-spot="success"] [data-uses~="success"],
  .preview[data-spot="warning"] [data-uses~="warning"],
  .preview[data-spot="danger"] [data-uses~="danger"] {
    box-shadow:
      0 0 0 2px #111111,
      0 0 0 4px #fff000;
  }
  /* The page itself: a ring inside its edge, drawn over the parts that sit on it. */
  .ui::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: var(--radius-pane);
    pointer-events: none;
    box-shadow:
      inset 0 0 0 3px #fff000,
      inset 0 0 0 5px #111111;
    opacity: 0;
    transition: opacity var(--dur-hover) var(--ease-out);
  }
  .preview[data-spot="background"] .ui::after {
    opacity: 1;
  }
</style>
