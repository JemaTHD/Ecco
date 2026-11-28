<script lang="ts">
  import Header from "../components/Header.svelte";
  import Cover from "../components/Cover.svelte";
  import VirtualGrid from "../components/VirtualGrid.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import { lib, ui, trackMenu, type Artist } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";
</script>

{#if lib.loaded && !lib.tracks.length}
  <EmptyState />
{:else}
  <Header title={t("nav.artists")} sub={tn("count.artists", lib.artists.length)} />
  <VirtualGrid items={lib.artists} minWidth={132} extra={40}>
    {#snippet cell(a: Artist)}
      <button
        class="artist"
        onclick={() => ui.go({ name: "artist", id: a.name.toLowerCase() })}
        oncontextmenu={(e) => ui.openMenu(e, trackMenu(a.trackIds))}
      >
        <div class="ring"><Cover cover={a.cover} round /></div>
        <div class="n ellipsis">{a.name}</div>
      </button>
    {/snippet}
  </VirtualGrid>
{/if}

<style>
  .artist { display: block; width: 100%; min-width: 0; text-align: center; }
  .ring { border-radius: 50%; padding: 4px; background: linear-gradient(160deg, rgba(255,255,255,.35), rgba(255,255,255,.05)); transition: transform .35s var(--spring); }
  .artist:hover .ring { transform: scale(1.04); }
  .artist:active .ring { transform: scale(.97); }
  .n { height: 40px; padding-top: 10px; font-weight: 600; font-size: 13px; }
</style>
