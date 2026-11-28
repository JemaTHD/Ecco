<script lang="ts">
  import CollectionHero from "../components/CollectionHero.svelte";
  import TrackList from "../components/TrackList.svelte";
  import { lib, fmtTotal } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  const ids = $derived([...lib.favorites].filter((id) => lib.byId.has(id)));
  const covers = $derived([...new Set(ids.map((id) => lib.byId.get(id)?.cover).filter(Boolean))].slice(0, 4) as string[]);
</script>

<CollectionHero kind={t("kind.collection")} title={t("nav.favorites")} meta="{tn('count.tracks', ids.length)} · {fmtTotal(ids)}" {covers} {ids} />
{#if ids.length}
  <TrackList {ids} />
{:else}
  <p class="sub">{t("favorites.empty")}</p>
{/if}
