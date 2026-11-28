<script lang="ts">
  import { Ellipsis, Wand2 } from "@lucide/svelte";
  import CollectionHero from "../components/CollectionHero.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { lib, ui, trackMenu, fmtTotal } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let { id }: { id: string } = $props();
  const album = $derived(lib.albumsByKey.get(id));
  const ids = $derived.by(() => {
    if (!album) return [];
    return [...album.trackIds].sort((a, b) => {
      const x = lib.byId.get(a)!, y = lib.byId.get(b)!;
      return (x.discNo ?? 0) - (y.discNo ?? 0) || (x.trackNo ?? 0) - (y.trackNo ?? 0);
    });
  });
</script>

{#if album}
  <CollectionHero
    kind={t("kind.album")}
    title={album.title}
    meta="{album.artist}{album.year ? ` · ${album.year}` : ''} · {tn('count.tracks', ids.length)} · {fmtTotal(ids)}"
    covers={[album.cover]}
    {ids}
  >
    <button class="pill-btn" onclick={() => (ui.fixer = { mode: "album", trackIds: ids })}><Wand2 size={15} /> {t("album.fix")}</button>
    <button class="icon-btn filled" aria-label={t("action.more")} onclick={(e) => ui.openMenu(e, trackMenu(ids))}><Ellipsis size={16} /></button>
  </CollectionHero>
  <TrackList {ids} numbered showCover={false} showAlbum={false} />
{:else}
  <p class="sub">{t("notFound.album")}</p>
{/if}
