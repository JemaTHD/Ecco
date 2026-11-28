<script lang="ts">
  import { t } from "../i18n/index.svelte";
  let { playing = true }: { playing?: boolean } = $props();
</script>

<span class="eq" class:paused={!playing} aria-label={t("player.nowPlaying")}>
  <i></i><i></i><i></i>
</span>

<style>
  .eq { display: inline-flex; align-items: flex-end; gap: 2px; width: 14px; height: 14px; }
  i { flex: 1; background: var(--accent); border-radius: 1px; animation: b 0.9s ease-in-out infinite alternate; }
  i:nth-child(2) { animation-delay: -0.3s; }
  i:nth-child(3) { animation-delay: -0.6s; }
  .paused i { animation-play-state: paused; }
  @keyframes b { from { height: 25%; } to { height: 100%; } }
</style>
