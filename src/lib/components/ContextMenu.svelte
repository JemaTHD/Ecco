<script lang="ts">
  import {
    Play, Folder, ListEnd, ListPlus, Plus, List, Heart, Pin, Disc3, MicVocal, Trash2, Pencil, ChevronRight, SkipForward, ImagePlus, LayoutGrid,
  } from "@lucide/svelte";
  import { ui, type MenuItem } from "../store.svelte";
  import { scale } from "svelte/transition";
  import { isRtl } from "../i18n/index.svelte";

  const icons: Record<string, any> = {
    play: Play, next: SkipForward, queue: ListEnd, plus: ListPlus, list: List, heart: Heart, pin: Pin,
    album: Disc3, folder: Folder, artist: MicVocal, trash: Trash2, pencil: Pencil, new: Plus, image: ImagePlus, grid: LayoutGrid,
  };

  let el = $state<HTMLDivElement>();
  let sub = $state<{ items: MenuItem[]; x: number; y: number } | null>(null);
  let pos = $state({ x: 0, y: 0 });

  // Keep the menu inside the window
  $effect(() => {
    if (!ui.menu || !el) return;
    const r = el.getBoundingClientRect();
    // Right-to-left: the menu opens to the left of the pointer.
    const x = isRtl() ? ui.menu.x - r.width : ui.menu.x;
    pos = {
      x: Math.max(8, Math.min(x, window.innerWidth - r.width - 8)),
      y: Math.min(ui.menu.y, window.innerHeight - r.height - 8),
    };
  });
  $effect(() => { ui.menu; sub = null; });

  function run(it: MenuItem) {
    it.action?.();
    ui.menu = null;
  }
  function openSub(e: MouseEvent, it: MenuItem) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const w = 230;
    const toLeft = isRtl() ? r.left - w >= 0 : r.right + w > window.innerWidth;
    const x = toLeft ? r.left - w + 4 : r.right - 4;
    const h = Math.min(360, (it.submenu?.length ?? 0) * 36 + 12);
    sub = { items: it.submenu ?? [], x, y: Math.min(r.top - 6, window.innerHeight - h - 8) };
  }
</script>

<svelte:window
  onpointerdown={(e) => { if (ui.menu && !(e.target as HTMLElement).closest(".menu")) ui.menu = null; }}
  onkeydown={(e) => e.key === "Escape" && (ui.menu = null)}
  onblur={() => (ui.menu = null)}
/>

{#snippet list(items: MenuItem[], isSub: boolean)}
  {#each items as it}
    {#if it.separator}
      <div class="sep"></div>
    {:else}
      {@const Icon = icons[it.icon ?? ""]}
      <button
        class="it"
        class:danger={it.danger}
        onmouseenter={(e) => { if (!isSub) it.submenu ? openSub(e, it) : (sub = null); }}
        onclick={(e) => (it.submenu ? openSub(e, it) : run(it))}
      >
        <span class="ic">{#if Icon}<Icon size={15} />{/if}</span>
        <span class="ellipsis">{it.label}</span>
        {#if it.submenu}<ChevronRight size={14} class="chev flip-rtl" />{/if}
      </button>
    {/if}
  {/each}
{/snippet}

{#if ui.menu}
  <div bind:this={el} class="menu glass" style:left="{pos.x}px" style:top="{pos.y}px" transition:scale={{ start: 0.94, duration: 140 }}>
    {@render list(ui.menu.items, false)}
  </div>
  {#if sub}
    <div class="menu glass submenu" style:left="{sub.x}px" style:top="{sub.y}px" transition:scale={{ start: 0.94, duration: 120 }}>
      {@render list(sub.items, true)}
    </div>
  {/if}
{/if}

<style>
  .menu {
    position: fixed;
    z-index: 100;
    min-width: 220px;
    max-width: 280px;
    padding: 6px;
    border-radius: 16px;
    background: rgba(48, 48, 58, .72);
    transform-origin: top left;
  }
  .submenu { max-height: 360px; overflow-y: auto; width: 230px; }
  .it {
    display: flex; align-items: center; gap: 10px;
    width: 100%; height: 34px; padding: 0 10px;
    border-radius: 9px; text-align: start; font-size: 13px;
  }
  .it:hover { background: rgba(255,255,255,.14); }
  .it.danger { color: #ff6b7f; }
  .ic { width: 16px; display: grid; place-items: center; color: var(--text-2); flex-shrink: 0; }
  .danger .ic { color: inherit; }
  .it :global(.chev) { margin-inline-start: auto; color: var(--text-3); flex-shrink: 0; }
  .sep { height: 1px; background: var(--stroke-soft); margin: 5px 8px; }
</style>
