<script lang="ts">
  import { X } from "@lucide/svelte";
  import { fly } from "svelte/transition";
  import Cover from "./Cover.svelte";
  import Equalizer from "./Equalizer.svelte";
  import VirtualList from "./VirtualList.svelte";
  import { lib, player, ui, trackMenu } from "../store.svelte";
  import { t, isRtl } from "../i18n/index.svelte";

  // Only show the current track and what comes next.
  const items = $derived(player.queue.slice(Math.max(0, player.index)).map((id, k) => ({ id, i: k + Math.max(0, player.index) })));
</script>

{#if ui.queueOpen}
  <aside class="queue glass glass-edge" transition:fly={{ x: isRtl() ? -40 : 40, duration: 320, opacity: 0 }}>
    <header>
      <h3 class="h2">{t("queue.title")}</h3>
      <button class="icon-btn" aria-label={t("action.close")} onclick={() => (ui.queueOpen = false)}><X size={16} /></button>
    </header>
    <div class="scroller">
      {#if items.length}
        <VirtualList items={items} rowHeight={58}>
          {#snippet row(q: { id: number; i: number })}
            {@const tr = lib.byId.get(q.id)}
            {#if tr}
              <div
                class="q"
                class:cur={q.i === player.index}
                role="button"
                tabindex="-1"
                ondblclick={() => player.jump(q.i)}
                oncontextmenu={(e) => ui.openMenu(e, [
                  ...trackMenu([q.id]),
                  { separator: true },
                  { label: t("queue.remove"), icon: "trash", danger: true, action: () => player.removeAt(q.i) },
                ])}
              >
                <Cover cover={tr.cover} size="42px" radius="8px" />
                <div class="m">
                  <div class="t ellipsis">{tr.title}</div>
                  <div class="a ellipsis">{tr.artist}</div>
                </div>
                {#if q.i === player.index}<Equalizer playing={player.playing} />{/if}
              </div>
            {/if}
          {/snippet}
        </VirtualList>
      {:else}
        <p class="empty">{t("queue.empty")}</p>
      {/if}
    </div>
  </aside>
{/if}

<style>
  .queue {
    position: absolute; top: 56px; inset-inline-end: 12px; bottom: 12px; z-index: 30;
    width: 340px; border-radius: var(--radius-xl);
    background: rgba(44, 44, 54, .9);
    display: flex; flex-direction: column;
  }
  header { display: flex; align-items: center; justify-content: space-between; padding-block: 20px 10px; padding-inline: 22px 16px; }
  .scroller { flex: 1; overflow-y: auto; padding: 0 10px 12px; }
  .q { height: 52px; margin-bottom: 6px; display: flex; align-items: center; gap: 12px; padding: 0 8px; border-radius: 12px; transition: background .15s; }
  .q:hover { background: var(--glass-hover); }
  .q.cur { background: rgba(255,255,255,.12); }
  .m { flex: 1; min-width: 0; }
  .t { font-size: 13px; font-weight: 600; }
  .a { font-size: 12px; color: var(--text-2); }
  .empty { color: var(--text-3); padding: 0 12px; }
</style>
