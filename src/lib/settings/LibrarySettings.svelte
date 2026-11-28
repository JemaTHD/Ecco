<script lang="ts">
  import { FolderPlus, Folder, RefreshCw, Trash2, ListMusic } from "@lucide/svelte";
  import { lib, ui } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  async function remove(id: number, path: string) {
    if (await ui.confirm(t("folders.removeConfirm"), `${path}\n${t("folders.removeHint")}`, t("action.remove"))) {
      await lib.removeFolder(id);
    }
  }
</script>

<p class="sub">{t("folders.text")}</p>

<div class="actions">
  <button class="pill-btn primary" onclick={() => lib.addFolders()}><FolderPlus size={15} /> {t("empty.addFolder")}</button>
  <button class="pill-btn" onclick={() => lib.rescan()} disabled={lib.scan.running}><RefreshCw size={15} /> {t("folders.rescan")}</button>
  <button class="pill-btn" onclick={() => lib.importFolderPlaylists()}><ListMusic size={15} /> {t("folders.asPlaylist")}</button>
</div>

{#if lib.scan.running}
  <div class="progress">
    <div class="pt">{t("folders.scanning")} {lib.scan.total ? tn("folders.files", lib.scan.total, { done: lib.scan.done }) : t("folders.listing")}</div>
    <div class="bar"><div style:width="{lib.scan.total ? (lib.scan.done / lib.scan.total) * 100 : 8}%"></div></div>
  </div>
{/if}

<div class="list">
  {#each lib.folders as f (f.id)}
    <div class="f">
      <div class="ic"><Folder size={18} /></div>
      <div class="m">
        <div class="p ellipsis" title={f.path}>{f.path}</div>
        <div class="sub">{tn("count.tracks", f.trackCount)}</div>
      </div>
      <button class="icon-btn" aria-label={t("action.remove")} onclick={() => remove(f.id, f.path)}><Trash2 size={16} /></button>
    </div>
  {:else}
    <p class="sub">{t("folders.none")}</p>
  {/each}
</div>

<style>
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin: 14px 0 16px; }
  .list { display: flex; flex-direction: column; gap: 8px; }
  .f { display: flex; align-items: center; gap: 14px; padding: 10px 12px; border-radius: 14px; background: rgba(0,0,0,.14); border: 1px solid var(--stroke-soft); }
  .ic { width: 38px; height: 38px; border-radius: 11px; display: grid; place-items: center; background: rgba(255,255,255,.1); flex-shrink: 0; }
  .m { flex: 1; min-width: 0; }
  .p { font-weight: 600; }
  .progress { padding: 14px; border-radius: 14px; background: rgba(0,0,0,.14); margin-bottom: 14px; }
  .pt { font-size: 13px; margin-bottom: 10px; }
  .bar { height: 6px; border-radius: 6px; background: rgba(255,255,255,.12); overflow: hidden; }
  .bar div { height: 100%; background: var(--accent); border-radius: inherit; transition: width .3s var(--ease); }
  button:disabled { opacity: .4; pointer-events: none; }
</style>
