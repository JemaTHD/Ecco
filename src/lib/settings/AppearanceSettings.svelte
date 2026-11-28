<script lang="ts">
  import { ui } from "../store.svelte";
  import { APP_ICONS, saveAppIcon, type AppIcon } from "../appicons";
  import { t, tn } from "../i18n/index.svelte";

  async function pickIcon(id: AppIcon) {
    if (id === ui.appIcon) return;
    const prev = ui.appIcon;
    ui.appIcon = id;
    try {
      await saveAppIcon(id);
      ui.toast(t("toast.iconUpdated"));
    } catch (e) {
      ui.appIcon = prev;
      ui.toast(String(e));
    }
  }
</script>

<p class="sub">{t("appearance.iconText")}</p>
<div class="icons" role="radiogroup" aria-label={t("settings.appIcon")}>
  {#each APP_ICONS as ic}
    <button class="ico" class:on={ui.appIcon === ic.id} role="radio" aria-checked={ui.appIcon === ic.id} onclick={() => pickIcon(ic.id)}>
      <img src={ic.src} alt="" />
      <span>{t(ic.label)}</span>
    </button>
  {/each}
</div>

<style>
  .icons { display: flex; gap: 12px; margin-top: 14px; flex-wrap: wrap; }
  .ico { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 14px 18px 12px; border-radius: 18px; background: rgba(0,0,0,.14); border: 1px solid var(--stroke-soft); color: var(--text-2); font-size: 13px; font-weight: 600; transition: background .2s, border-color .2s, transform .25s var(--spring); }
  .ico img { width: 64px; height: 64px; filter: drop-shadow(0 8px 16px rgba(0,0,0,.35)); }
  .ico:hover { background: rgba(255,255,255,.08); transform: translateY(-2px); }
  .ico.on { border-color: rgba(255,255,255,.55); background: rgba(255,255,255,.12); color: var(--text); }
</style>
