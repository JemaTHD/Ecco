<script lang="ts">
  import { t, tn } from "../i18n/index.svelte";
  const keys: [string[], string][] = $derived([
    [[t("key.space")], t("shortcut.playPause")],
    [["Ctrl", "→"], t("shortcut.next")],
    [["Ctrl", "←"], t("shortcut.prev")],
    [["Ctrl", "F"], t("shortcut.search")],
    [["Alt", "←"], t("shortcut.back")],
    [[t("key.esc")], t("shortcut.closeLyrics")],
  ]);
</script>

<div class="keys">
  {#each keys as [combo, label]}
    <div class="k">
      <span class="sub">{label}</span>
      <span class="combo" dir="ltr">{#each combo as c}<kbd>{c}</kbd>{/each}</span>
    </div>
  {/each}
</div>

<style>
  .keys { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 6px 24px; }
  .k { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 0; border-bottom: 1px solid var(--stroke-soft); }
  .k .sub { color: var(--text); font-size: 14px; }
  .combo { display: flex; gap: 4px; }
  kbd { font: inherit; font-size: 12px; font-weight: 600; min-width: 26px; text-align: center; padding: 3px 8px; border-radius: 7px; background: rgba(255,255,255,.12); border: 1px solid var(--stroke); color: var(--text-2); }
</style>
