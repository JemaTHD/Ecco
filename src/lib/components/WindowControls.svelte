<script lang="ts">
  // macOS-style window buttons: red closes, orange minimizes, green toggles fullscreen.
  // The glyphs only show when hovering the group, like on macOS.
  import { onMount } from "svelte";
  import { windowAction, isFullscreen, onWindowResized } from "../api";
  import { t, tn } from "../i18n/index.svelte";

  let focused = $state(true);
  let full = $state(false);

  onMount(() => {
    isFullscreen().then((v) => (full = v));
    let off: (() => void) | undefined;
    onWindowResized(async () => (full = await isFullscreen())).then((u) => (off = u));
    return () => off?.();
  });

  async function toggleFull() {
    await windowAction("toggleFullscreen");
    full = await isFullscreen();
  }
</script>

<svelte:window onfocus={() => (focused = true)} onblur={() => (focused = false)} />

<div class="lights" class:blurred={!focused} role="group" aria-label={t("window.group")}>
  <button class="l close" aria-label={t("action.close")} title={t("action.close")} onclick={() => windowAction("close")}>
    <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.6 3.6l4.8 4.8M8.4 3.6L3.6 8.4" /></svg>
  </button>
  <button class="l min" aria-label={t("window.minimize")} title={t("window.minimize")} onclick={() => windowAction("minimize")}>
    <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 6h6" /></svg>
  </button>
  <button
    class="l full"
    aria-label={full ? t("window.exitFullscreen") : t("window.fullscreen")}
    title={full ? t("window.exitFullscreen") : t("window.fullscreen")}
    onclick={toggleFull}
  >
    {#if full}
      <svg viewBox="0 0 12 12" aria-hidden="true" class="fill"><path d="M6.3 5.7V2.4l3.3 3.3zM5.7 6.3v3.3L2.4 6.3z" /></svg>
    {:else}
      <svg viewBox="0 0 12 12" aria-hidden="true" class="fill"><path d="M3.2 3.2h4.1L3.2 7.3zM8.8 8.8H4.7l4.1-4.1z" /></svg>
    {/if}
  </button>
</div>

<style>
  .lights {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 4px 6px;
  }
  .l {
    --c: #ff5f57;
    --edge: rgba(0, 0, 0, .18);
    --glyph: rgba(77, 0, 0, .78);
    position: relative;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    padding: 0;
    display: grid;
    place-items: center;
    background:
      radial-gradient(circle at 50% 28%, rgba(255, 255, 255, .38), rgba(255, 255, 255, 0) 58%),
      var(--c);
    box-shadow:
      inset 0 0 0 .5px var(--edge),
      0 1px 2px rgba(0, 0, 0, .28);
    transition: background .2s, filter .15s, transform .12s;
  }
  .min  { --c: #febc2e; --glyph: rgba(153, 87, 0, .85); }
  .full { --c: #28c840; --glyph: rgba(0, 86, 0, .8); }

  /* Hit area wider than the dot, without overlapping the next one. */
  .l::before {
    content: "";
    position: absolute;
    inset: -4.5px;
    border-radius: 50%;
  }

  .l svg { width: 11px; height: 11px; opacity: 0; transition: opacity .12s; }
  .l svg path { fill: none; stroke: var(--glyph); stroke-width: 1.4; stroke-linecap: round; }
  .l svg.fill path { fill: var(--glyph); stroke: none; }

  /* Show the glyphs when hovering the whole group, like macOS. */
  .lights:hover svg,
  .l:focus-visible svg { opacity: 1; }
  .l:active { filter: brightness(.82); transform: scale(.94); }
  .l:focus-visible { outline: 2px solid rgba(255, 255, 255, .55); outline-offset: 2px; }

  /* Muted by default: translucent grey dots, colors come back on hover. */
  .lights:not(:hover):not(:focus-within) .l {
    background: rgba(255, 255, 255, .16);
    box-shadow: inset 0 0 0 .5px rgba(255, 255, 255, .12);
  }
  .blurred:not(:hover) .l { opacity: .7; }
</style>
