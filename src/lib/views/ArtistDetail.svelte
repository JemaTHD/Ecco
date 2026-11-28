<script lang="ts">
  import CollectionHero from "../components/CollectionHero.svelte";
  import AlbumCard from "../components/AlbumCard.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { lib, fmtTotal } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let { id }: { id: string } = $props();
  const artist = $derived(lib.artists.find((a) => a.name.toLowerCase() === id));
  const albums = $derived(artist ? artist.albumKeys.map((k) => lib.albumsByKey.get(k)!).filter(Boolean).sort((a, b) => (b.year ?? 0) - (a.year ?? 0)) : []);
</script>

{#if artist}
  <CollectionHero kind={t("kind.artist")} title={artist.name} meta="{tn('count.albums', albums.length)} · {tn('count.tracks', artist.trackIds.length)} · {fmtTotal(artist.trackIds)}" covers={[artist.cover]} ids={artist.trackIds} round />
  <h3 class="h2">{t("nav.albums")}</h3>
  <div class="grid">
    {#each albums as a (a.key)}<AlbumCard album={a} />{/each}
  </div>
  <h3 class="h2">{t("nav.songs")}</h3>
  <TrackList ids={artist.trackIds} />
{:else}
  <p class="sub">{t("notFound.artist")}</p>
{/if}

<style>
  .h2 { margin: 8px 0 14px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(160px, 1fr)); gap: 22px; margin-bottom: 30px; }
</style>
