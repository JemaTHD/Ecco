<script lang="ts">
  import { fade } from "svelte/transition";
  import { coverUrl } from "../api";
  import { player, lib } from "../store.svelte";

  // Ambient background: the current cover, heavily blurred, like a room behind the glass window.
  const fallback = $derived(lib.recentlyAdded[0]?.cover ?? null);
  const src = $derived(coverUrl(player.current?.cover ?? fallback));
</script>

<div class="ambient" aria-hidden="true">
  {#key src}
    {#if src}<img {src} alt="" transition:fade={{ duration: 1500 }} />{/if}
  {/key}
  <div class="tint"></div>
</div>

<style>
  .ambient { position: fixed; inset: 0; z-index: 0; overflow: hidden; background: radial-gradient(120% 90% at 15% 10%, #3a2a4a 0%, #16161d 55%, #0f0f14 100%); }
  img {
    position: absolute; inset: -15%;
    width: 130%; height: 130%;
    object-fit: cover;
    filter: blur(90px) saturate(1.7) brightness(.75);
    transform: scale(1.1);
  }
  .tint { position: absolute; inset: 0; background: linear-gradient(180deg, rgba(10,10,16,.15), rgba(10,10,16,.55)); }
</style>
