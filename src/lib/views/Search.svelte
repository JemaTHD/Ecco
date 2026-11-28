<script lang="ts">
  import Header from "../components/Header.svelte";
  import AlbumCard from "../components/AlbumCard.svelte";
  import Cover from "../components/Cover.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { lib, ui } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  // Accent- and case-insensitive search.
  const norm = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
  const q = $derived(norm(ui.search.trim()));
  const terms = $derived(q.split(/\s+/).filter(Boolean));
  const match = (s: string) => { const n = norm(s); return terms.every((w) => n.includes(w)); };

  const tracks = $derived(terms.length ? lib.tracks.filter((x) => match(`${x.title} ${x.artist} ${x.album}`)).map((x) => x.id) : []);
  const albums = $derived(terms.length ? lib.albums.filter((a) => match(`${a.title} ${a.artist}`)).slice(0, 12) : []);
  const artists = $derived(terms.length ? lib.artists.filter((a) => match(a.name)).slice(0, 10) : []);
</script>

<Header title={ui.search ? t("search.quoted", { q: ui.search }) : t("search.title")} sub="{tn('count.tracks', tracks.length)} · {tn('count.albums', albums.length)} · {tn('count.artists', artists.length)}" />

{#if artists.length}
  <h3 class="h2">{t("nav.artists")}</h3>
  <div class="artists">
    {#each artists as a (a.name)}
      <button class="ar" onclick={() => ui.go({ name: "artist", id: a.name.toLowerCase() })}>
        <Cover cover={a.cover} round size="96px" />
        <span class="ellipsis">{a.name}</span>
      </button>
    {/each}
  </div>
{/if}
{#if albums.length}
  <h3 class="h2">{t("nav.albums")}</h3>
  <div class="grid">{#each albums as a (a.key)}<AlbumCard album={a} />{/each}</div>
{/if}
{#if tracks.length}
  <h3 class="h2">{t("nav.songs")}</h3>
  <TrackList ids={tracks} />
{:else if terms.length}
  <p class="sub">{t("search.none")}</p>
{/if}

<style>
  .h2 { margin: 6px 0 14px; }
  .artists { display: flex; gap: 22px; overflow-x: auto; padding-bottom: 10px; margin-bottom: 20px; }
  .ar { display: flex; flex-direction: column; align-items: center; gap: 8px; width: 104px; flex-shrink: 0; font-weight: 600; font-size: 13px; }
  .ar span { max-width: 100%; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 22px; margin-bottom: 28px; }
</style>
