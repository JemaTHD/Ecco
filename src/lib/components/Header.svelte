<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, sub = "", children }: { title: string; sub?: string; children?: Snippet } = $props();
</script>

<div class="hdr">
  <div>
    <h1 class="h1">{title}</h1>
    {#if sub}<div class="sub">{sub}</div>{/if}
  </div>
  {#if children}<div class="act">{@render children()}</div>{/if}
</div>

<style>
  .hdr { display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; margin: 6px 0 22px; }
  .sub { margin-top: 3px; }
  .act { display: flex; align-items: center; gap: 8px; }
</style>
