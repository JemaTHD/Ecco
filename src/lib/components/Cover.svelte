<script lang="ts">
  import { Music } from "@lucide/svelte";
  import { coverUrl } from "../api";

  let { cover, size = "100%", radius = "var(--radius-md)", round = false, alt = "" }:
    { cover: string | null | undefined; size?: string; radius?: string; round?: boolean; alt?: string } = $props();

  const src = $derived(coverUrl(cover));
  let loaded = $state(false);
  $effect(() => { src; loaded = false; });
</script>

<div class="cover" style:width={size} style:border-radius={round ? "50%" : radius}>
  {#if src}
    <img {src} {alt} loading="lazy" decoding="async" class:loaded onload={() => (loaded = true)} />
  {:else}
    <div class="ph"><Music size="38%" strokeWidth={1.6} /></div>
  {/if}
</div>

<style>
  .cover {
    position: relative;
    aspect-ratio: 1;
    overflow: hidden;
    flex-shrink: 0;
    background: linear-gradient(135deg, rgba(255,255,255,.14), rgba(255,255,255,.04));
    box-shadow: 0 10px 30px -12px rgba(0,0,0,.6);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    opacity: 0;
    transition: opacity .35s var(--ease);
  }
  img.loaded { opacity: 1; }
  .ph { position: absolute; inset: 0; display: grid; place-items: center; color: var(--text-3); }
</style>
