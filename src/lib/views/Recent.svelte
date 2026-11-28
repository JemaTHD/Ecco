<script lang="ts">
  import Header from "../components/Header.svelte";
  import AlbumCard from "../components/AlbumCard.svelte";
  import VirtualGrid from "../components/VirtualGrid.svelte";
  import { lib, type Album } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";
</script>

<Header title={t("recent.title")} sub={t("recent.sub")} />
<VirtualGrid items={lib.recentlyAdded}>
  {#snippet cell(a: Album)}<AlbumCard album={a} />{/snippet}
</VirtualGrid>
