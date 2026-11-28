<script lang="ts">
  import { Pin, PinOff, Pencil, Trash2, ImagePlus, LayoutGrid } from "@lucide/svelte";
  import CollectionHero from "../components/CollectionHero.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { lib, fmtTotal } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let { id }: { id: number } = $props();
  const p = $derived(lib.playlist(id));
  const ids = $derived(p ? p.trackIds.filter((t) => lib.byId.has(t)) : []);
</script>

{#if p}
  <CollectionHero kind={t("kind.playlist")} title={p.name} meta="{p.sourceDir ? t('playlist.folder', { path: p.sourceDir }) + ' · ' : ''}{tn('count.tracks', ids.length)} · {fmtTotal(ids)}" covers={lib.playlistCovers(p)} {ids} onart={() => lib.changePlaylistPhoto(p.id)}>
    <button class="icon-btn filled" class:on={p.pinned} aria-label={p.pinned ? t("menu.unpin") : t("menu.pin")} title={p.pinned ? t("menu.unpin") : t("menu.pin")} onclick={() => lib.togglePlaylistPin(p.id)}>
      {#if p.pinned}<PinOff size={16} />{:else}<Pin size={16} />{/if}
    </button>
    <button class="icon-btn filled" aria-label={t("playlist.changePhoto")} title={t("playlist.changePhoto")} onclick={() => lib.changePlaylistPhoto(p.id)}><ImagePlus size={15} /></button>
    {#if p.cover}
      <button class="icon-btn filled" aria-label={t("playlist.backToMosaic")} title={t("playlist.backToMosaic")} onclick={() => lib.resetPlaylistPhoto(p.id)}><LayoutGrid size={15} /></button>
    {/if}
    <button class="icon-btn filled" aria-label={t("action.rename")} title={t("action.rename")} onclick={() => lib.renamePlaylist(p.id)}><Pencil size={15} /></button>
    <button class="icon-btn filled" aria-label={t("action.delete")} title={t("action.delete")} onclick={() => lib.deletePlaylist(p.id)}><Trash2 size={15} /></button>
  </CollectionHero>
  {#if ids.length}
    <TrackList {ids} playlistId={p.id} />
  {:else}
    <p class="sub">{#if p.sourceDir && lib.scan.running}{t("playlist.scanning")}{:else}{t("playlist.empty")}{/if}</p>
  {/if}
{:else}
  <p class="sub">{t("notFound.playlist")}</p>
{/if}
