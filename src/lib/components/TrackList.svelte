<script lang="ts">
  import { Heart, Ellipsis, Play, Pin } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import Equalizer from "./Equalizer.svelte";
  import VirtualList from "./VirtualList.svelte";
  import { lib, player, ui, trackMenu, fmtTime, albumKey } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let {
    ids,
    numbered = false,
    showCover = true,
    showAlbum = true,
    playlistId,
  }: { ids: number[]; numbered?: boolean; showCover?: boolean; showAlbum?: boolean; playlistId?: number } = $props();

  const ROW = 56;
  let selected = $state<number | null>(null);
  let dragFrom = $state<number | null>(null);
  let dragOver = $state<number | null>(null);

  function play(i: number) {
    player.playList(ids, i);
  }
  function menu(e: MouseEvent, id: number, i: number) {
    selected = i;
    const onRemove = playlistId != null
      ? () => lib.setPlaylistTracks(playlistId, ids.filter((_, k) => k !== i))
      : undefined;
    ui.openMenu(e, trackMenu([id], { playlistId, onRemove }));
  }
  function drop(i: number) {
    if (playlistId == null || dragFrom == null || dragFrom === i) return;
    const next = [...ids];
    const [moved] = next.splice(dragFrom, 1);
    next.splice(i, 0, moved);
    lib.setPlaylistTracks(playlistId, next);
    dragFrom = dragOver = null;
  }
</script>

<div class="list" class:no-album={!showAlbum}>
  <VirtualList items={ids} rowHeight={ROW}>
    {#snippet row(id: number, i: number)}
      {@const tr = lib.byId.get(id)}
      {#if tr}
        {@const current = player.currentId === id}
        <div
          class="row"
          class:current
          class:selected={selected === i}
          class:drop={dragOver === i}
          role="row"
          tabindex="-1"
          draggable={playlistId != null}
          ondragstart={() => (dragFrom = i)}
          ondragover={(e) => { if (dragFrom != null) { e.preventDefault(); dragOver = i; } }}
          ondragleave={() => dragOver === i && (dragOver = null)}
          ondrop={() => drop(i)}
          ondragend={() => (dragFrom = dragOver = null)}
          onclick={() => (selected = i)}
          onkeydown={(e) => e.key === "Enter" && play(i)}
          ondblclick={() => play(i)}
          oncontextmenu={(e) => menu(e, id, i)}
        >
          <div class="num">
            {#if current}
              <Equalizer playing={player.playing} />
            {:else}
              <span class="n">{numbered ? (tr.trackNo ?? i + 1) : i + 1}</span>
            {/if}
            <button class="hover-play" aria-label={t("menu.play")} onclick={(e) => { e.stopPropagation(); play(i); }}>
              <Play size={14} fill="currentColor" strokeWidth={0} />
            </button>
          </div>
          <div class="title">
            {#if showCover}<Cover cover={tr.cover} size="40px" radius="8px" />{/if}
            <div class="tt ellipsis">
              {tr.title}
              {#if lib.pinned.has(id)}<Pin size={11} class="pin" />{/if}
            </div>
          </div>
          <button class="artist ellipsis link" onclick={(e) => { e.stopPropagation(); ui.go({ name: "artist", id: tr.albumArtist.toLowerCase() }); }}>{tr.artist}</button>
          {#if showAlbum}
            <button class="album ellipsis link" onclick={(e) => { e.stopPropagation(); ui.go({ name: "album", id: albumKey(tr) }); }}>{tr.album}</button>
          {/if}
          <span class="dur">{fmtTime(tr.duration)}</span>
          <button
            class="icon-btn heart"
            class:on={lib.favorites.has(id)}
            aria-label={t("track.favorite")}
            onclick={(e) => { e.stopPropagation(); lib.toggleFavorite(id); }}
          >
            <Heart size={16} fill={lib.favorites.has(id) ? "currentColor" : "none"} />
          </button>
          <button class="icon-btn more" aria-label={t("action.more")} onclick={(e) => menu(e, id, i)}>
            <Ellipsis size={16} />
          </button>
        </div>
      {/if}
    {/snippet}
  </VirtualList>
</div>

<style>
  .row {
    height: 56px;
    display: grid;
    grid-template-columns: 36px minmax(0, 2.2fr) minmax(0, 1.2fr) minmax(0, 1.2fr) 52px 36px 36px;
    align-items: center;
    gap: 12px;
    padding: 0 10px;
    border-radius: 12px;
    transition: background .15s;
  }
  .no-album .row { grid-template-columns: 36px minmax(0, 2.4fr) minmax(0, 1.2fr) 52px 36px 36px; }
  .row:hover { background: var(--glass-hover); }
  .row.selected { background: rgba(255,255,255,.13); }
  .row.drop { box-shadow: inset 0 2px 0 var(--accent); }
  .row.current .tt { color: var(--accent); }
  .num { position: relative; display: grid; place-items: center; color: var(--text-3); font-variant-numeric: tabular-nums; font-size: 13px; }
  .hover-play { position: absolute; inset: 0; display: grid; place-items: center; opacity: 0; color: var(--text); }
  .row:hover .hover-play { opacity: 1; }
  .row:hover .num > :global(:not(.hover-play)) { opacity: 0; }
  .title { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .tt { font-weight: 500; }
  .tt :global(.pin) { color: var(--text-2); margin-inline-start: 6px; vertical-align: -1px; }
  .artist, .album { color: var(--text-2); text-align: start; font-size: 13px; }
  .link:hover { color: var(--text); text-decoration: underline; text-underline-offset: 3px; }
  .dur { color: var(--text-2); font-size: 13px; font-variant-numeric: tabular-nums; text-align: end; }
  .heart, .more { width: 32px; height: 32px; color: var(--text-2); }
  .heart:not(.on), .more { opacity: 0; }
  .row:hover .heart, .row:hover .more, .row.selected .heart, .row.selected .more { opacity: 1; }
  .heart.on { color: var(--accent); opacity: 1; }
</style>
