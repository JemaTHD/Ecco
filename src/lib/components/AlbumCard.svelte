<script lang="ts">
  import { Play } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import { player, ui, trackMenu, type Album } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let { album }: { album: Album } = $props();
</script>

<div
  class="card"
  role="button"
  tabindex="0"
  onclick={() => ui.go({ name: "album", id: album.key })}
  onkeydown={(e) => e.key === "Enter" && ui.go({ name: "album", id: album.key })}
  oncontextmenu={(e) => ui.openMenu(e, [
    ...trackMenu(album.trackIds),
    { separator: true },
    { label: t("menu.fixAlbum"), icon: "pencil", action: () => (ui.fixer = { mode: "album", trackIds: album.trackIds }) },
  ])}
>
  <div class="art">
    <Cover cover={album.cover} alt={album.title} />
    <button
      class="play"
      aria-label={t("album.play")}
      onclick={(e) => { e.stopPropagation(); player.playList(album.trackIds); }}
    >
      <Play size={18} fill="currentColor" strokeWidth={0} />
    </button>
  </div>
  <div class="meta">
    <div class="t ellipsis">{album.title}</div>
    <div class="a ellipsis">{album.artist}</div>
  </div>
</div>

<style>
  .card { min-width: 0; cursor: pointer; outline: none; }
  .art { position: relative; transition: transform .35s var(--spring), filter .3s; }
  .card:hover .art { transform: translateY(-4px) scale(1.02); filter: brightness(1.05); }
  .card:active .art { transform: scale(.97); }
  .card:focus-visible .art { outline: 2px solid var(--accent); outline-offset: 3px; border-radius: var(--radius-md); }
  .play {
    position: absolute; inset-inline-end: 10px; bottom: 10px;
    width: 40px; height: 40px; border-radius: 50%;
    display: grid; place-items: center; padding-left: 2px;
    background: rgba(30,30,36,.45);
    backdrop-filter: blur(18px) saturate(160%);
    border: 1px solid var(--stroke);
    opacity: 0; transform: translateY(6px) scale(.85);
    transition: opacity .25s var(--ease), transform .3s var(--spring), background .2s;
  }
  .card:hover .play { opacity: 1; transform: none; }
  .play:hover { background: var(--accent); }
  .meta { height: 44px; padding-top: 7px; }
  .t { font-size: 13px; font-weight: 600; }
  .a { font-size: 12px; color: var(--text-2); margin-top: 2px; }
</style>
