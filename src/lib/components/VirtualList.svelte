<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  // Virtualized list: only visible rows are in the DOM.
  // It follows the scroll of the parent `.scroller` container.
  let { items, rowHeight, overscan = 6, row }:
    { items: T[]; rowHeight: number; overscan?: number; row: Snippet<[T, number]> } = $props();

  let el: HTMLDivElement;
  let scrollTop = $state(0);
  let viewH = $state(900);
  let offset = $state(0);

  $effect(() => {
    const sc = el.closest(".scroller") as HTMLElement | null;
    if (!sc) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      offset = el.getBoundingClientRect().top - sc.getBoundingClientRect().top + sc.scrollTop;
      scrollTop = sc.scrollTop;
      viewH = sc.clientHeight;
    };
    const onScroll = () => { if (!raf) raf = requestAnimationFrame(update); };
    update();
    sc.addEventListener("scroll", onScroll, { passive: true });
    const ro = new ResizeObserver(onScroll);
    ro.observe(sc);
    return () => { sc.removeEventListener("scroll", onScroll); ro.disconnect(); cancelAnimationFrame(raf); };
  });

  const start = $derived(Math.max(0, Math.floor((scrollTop - offset) / rowHeight) - overscan));
  const end = $derived(Math.min(items.length, Math.ceil((scrollTop - offset + viewH) / rowHeight) + overscan));
  const visible = $derived(items.slice(start, end));
</script>

<div bind:this={el} class="vlist" style:height="{items.length * rowHeight}px">
  <div class="win" style:transform="translateY({start * rowHeight}px)">
    {#each visible as item, i (start + i)}
      {@render row(item, start + i)}
    {/each}
  </div>
</div>

<style>
  .vlist { position: relative; contain: strict; width: 100%; }
  .win { position: absolute; left: 0; right: 0; top: 0; will-change: transform; }
</style>
