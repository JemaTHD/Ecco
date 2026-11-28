<script lang="ts">
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { ui } from "../store.svelte";
</script>

<div class="toasts">
  {#each ui.toasts as t (t.id)}
    <div class="toast glass" animate:flip={{ duration: 200 }} in:fly={{ y: 16, duration: 260 }} out:fly={{ y: -8, duration: 180 }}>{t.text}</div>
  {/each}
</div>

<style>
  .toasts { position: fixed; bottom: 110px; left: 50%; transform: translateX(-50%); z-index: 95; display: flex; flex-direction: column; align-items: center; gap: 8px; pointer-events: none; }
  .toast { padding: 10px 18px; border-radius: 999px; font-size: 13px; font-weight: 500; background: rgba(50,50,60,.7); }
</style>
