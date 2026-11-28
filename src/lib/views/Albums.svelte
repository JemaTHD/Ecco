<script lang="ts">
  import { ArrowDownUp } from "@lucide/svelte";
  import Header from "../components/Header.svelte";
  import AlbumCard from "../components/AlbumCard.svelte";
  import VirtualGrid from "../components/VirtualGrid.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import { lib, ui, type Album } from "../store.svelte";
  import { t, tn, compare } from "../i18n/index.svelte";

  type Sort = "title" | "artist" | "added" | "year";
  const labels: Record<Sort, string> = $derived({ title: t("sort.title"), artist: t("sort.artist"), added: t("sort.added"), year: t("sort.year") });
  let sort = $state<Sort>("title");
  const cmp = compare;
  const albums = $derived.by(() => {
    const a = [...lib.albums];
    if (sort === "artist") a.sort((x, y) => cmp(x.artist, y.artist) || (x.year ?? 0) - (y.year ?? 0));
    else if (sort === "added") a.sort((x, y) => y.addedAt - x.addedAt);
    else if (sort === "year") a.sort((x, y) => (y.year ?? 0) - (x.year ?? 0));
    return a;
  });
</script>

{#if lib.loaded && !lib.tracks.length}
  <EmptyState />
{:else}
  <Header title={t("nav.albums")} sub={tn("count.albums", lib.albums.length)}>
    <button class="pill-btn" onclick={(e) => ui.openMenu(e, (Object.keys(labels) as Sort[]).map((k) => ({ label: (k === sort ? "✓ " : "") + labels[k], action: () => (sort = k) })))}>
      <ArrowDownUp size={15} /> {labels[sort]}
    </button>
  </Header>
  <VirtualGrid items={albums}>
    {#snippet cell(a: Album)}<AlbumCard album={a} />{/snippet}
  </VirtualGrid>
{/if}
