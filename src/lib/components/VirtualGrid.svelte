<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  // Virtualized grid: column count from the width, only visible rows are rendered.
  let { items, minWidth = 150, gap = 22, extra = 44, cell }:
    { items: T[]; minWidth?: number; gap?: number; extra?: number; cell: Snippet<[T, number]> } = $props();

  let el: HTMLDivElement;
  let width = $state(800);
  let scrollTop = $state(0);
  let viewH = $state(900);
  let offset = $state(0);

  $effect(() => {
    const sc = el.closest(".scroller") as HTMLElement | null;
    if (!sc) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      width = el.clientWidth;
      offset = el.getBoundingClientRect().top - sc.getBoundingClientRect().top + sc.scrollTop;
      scrollTop = sc.scrollTop;
      viewH = sc.clientHeight;
    };
    const onScroll = () => { if (!raf) raf = requestAnimationFrame(update); };
    update();
    sc.addEventListener("scroll", onScroll, { passive: true });
    const ro = new ResizeObserver(onScroll);
    ro.observe(sc);
    ro.observe(el);
    return () => { sc.removeEventListener("scroll", onScroll); ro.disconnect(); cancelAnimationFrame(raf); };
  });

  const cols = $derived(Math.max(1, Math.floor((width + gap) / (minWidth + gap))));
  const cellW = $derived((width - gap * (cols - 1)) / cols);
  const rowH = $derived(cellW + extra + gap);
  const rows = $derived(Math.ceil(items.length / cols));
  const r0 = $derived(Math.max(0, Math.floor((scrollTop - offset) / rowH) - 2));
  const r1 = $derived(Math.min(rows, Math.ceil((scrollTop - offset + viewH) / rowH) + 2));
  const visible = $derived(items.slice(r0 * cols, r1 * cols));
</script>

<div bind:this={el} class="vgrid" style:height="{Math.max(0, rows * rowH - gap)}px">
  <div
    class="win"
    style:transform="translateY({r0 * rowH}px)"
    style:grid-template-columns="repeat({cols}, 1fr)"
    style:gap="{gap}px"
  >
    {#each visible as item, i (r0 * cols + i)}
      {@render cell(item, r0 * cols + i)}
    {/each}
  </div>
</div>

<style>
  .vgrid { position: relative; width: 100%; }
  .win { position: absolute; left: 0; right: 0; top: 0; display: grid; will-change: transform; }
</style>
