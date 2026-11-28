<script lang="ts">
  import { iconSrc } from "../appicons";
  import { House, ListMusic, Disc3, MicVocal, Heart, Clock, Plus, Pin, FolderPlus, RefreshCw, ChartColumn, Wand2, Settings } from "@lucide/svelte";
  import { lib, ui, player, type View } from "../store.svelte";
  import Cover from "./Cover.svelte";
  import { t, tn } from "../i18n/index.svelte";

  const nav = [
    { v: { name: "home" }, label: "nav.home", icon: House },
    { v: { name: "songs" }, label: "nav.songs", icon: ListMusic },
    { v: { name: "albums" }, label: "nav.albums", icon: Disc3 },
    { v: { name: "artists" }, label: "nav.artists", icon: MicVocal },
    { v: { name: "favorites" }, label: "nav.favorites", icon: Heart },
    { v: { name: "recent" }, label: "recent.title", icon: Clock },
    { v: { name: "stats" }, label: "nav.stats", icon: ChartColumn },
  ] as const;

  const isActive = (v: View) =>
    ui.view.name === v.name ||
    (v.name === "albums" && ui.view.name === "album") ||
    (v.name === "artists" && ui.view.name === "artist");

  function playlistMenu(e: MouseEvent, id: number, pinned: boolean) {
    ui.openMenu(e, [
      { label: t("menu.play"), icon: "play", action: () => player.playList(lib.playlist(id)?.trackIds ?? []) },
      { label: pinned ? t("menu.unpin") : t("menu.pin"), icon: "pin", action: () => lib.togglePlaylistPin(id) },
      { label: t("action.rename"), icon: "pencil", action: () => lib.renamePlaylist(id) },
      { label: t("menu.changePhoto"), icon: "image", action: () => lib.changePlaylistPhoto(id) },
      ...(lib.playlist(id)?.cover ? [{ label: t("playlist.backToMosaic"), icon: "grid", action: () => lib.resetPlaylistPhoto(id) }] : []),
      { separator: true },
      { label: t("action.delete"), icon: "trash", danger: true, action: () => lib.deletePlaylist(id) },
    ]);
  }
</script>

<aside class="side">
  <div class="brand" data-tauri-drag-region>
    <img class="logo" src={iconSrc(ui.appIcon)} alt="" />
    <span class="name">Ecco</span>
    <button
      class="icon-btn gear"
      class:on={ui.view.name === "settings" || ui.view.name === "folders"}
      aria-label={t("settings.title")}
      title={t("settings.title")}
      onclick={() => ui.go({ name: "settings" })}
    >
      <Settings size={17} strokeWidth={1.9} />
    </button>
  </div>

  <div class="label">{t("settings.library")}</div>
  <nav>
    {#each nav as n}
      <button class="item" class:active={isActive(n.v)} onclick={() => ui.go(n.v as View)}>
        <n.icon size={18} strokeWidth={1.8} />
        <span>{t(n.label)}</span>
        {#if n.v.name === "favorites" && lib.favorites.size}<em>{lib.favorites.size}</em>{/if}
      </button>
    {/each}
  </nav>

  <div class="label row">
    <span>{t("nav.playlists")}</span>
    <button class="icon-btn add" aria-label={t("playlist.new")} onclick={(e) => ui.openMenu(e, [
      { label: t("playlist.new"), icon: "plus", action: () => lib.createPlaylist() },
      { label: t("menu.playlistFromFolder"), icon: "folder", action: () => lib.importFolderPlaylists() },
    ])}>
      <Plus size={16} />
    </button>
  </div>
  <div class="playlists">
    {#each lib.playlists as p (p.id)}
      <button
        class="item pl"
        class:active={ui.view.name === "playlist" && ui.view.id === p.id}
        onclick={() => ui.go({ name: "playlist", id: p.id })}
        oncontextmenu={(e) => playlistMenu(e, p.id, p.pinned)}
      >
        <Cover cover={lib.playlistCovers(p)[0]} size="28px" radius="7px" />
        <span class="ellipsis">{p.name}</span>
        {#if p.pinned}<Pin size={12} class="pinned" />{/if}
      </button>
    {:else}
      <p class="empty">{t("sidebar.noPlaylist")}</p>
    {/each}
    <button class="item pl ghost" onclick={() => lib.importFolderPlaylists()}>
      <span class="ghost-ic"><FolderPlus size={15} /></span>
      <span class="ellipsis">{t("folders.asPlaylist")}</span>
    </button>
  </div>

  {#if lib.scan.running || lib.doubtful.length}
  <div class="foot">
    {#if lib.scan.running}
      <div class="scan">
        <RefreshCw size={14} class="spin" />
        <span>{t("sidebar.scanning")} {#if lib.scan.total}<bdi dir="ltr">{lib.scan.done}/{lib.scan.total}</bdi>{/if}</span>
      </div>
    {/if}
    {#if lib.doubtful.length}
      <button class="item" class:active={ui.view.name === "review"} onclick={() => ui.go({ name: "review" })}>
        <Wand2 size={18} strokeWidth={1.8} />
        <span>{t("nav.review")}</span>
        <em class="warn">{lib.doubtful.length}</em>
      </button>
    {/if}
  </div>
  {/if}
</aside>

<style>
  .side {
    display: flex;
    flex-direction: column;
    padding: 18px 10px 12px;
    min-height: 0;
    height: 100%;
  }
  .brand { display: flex; align-items: center; gap: 10px; padding: 4px 10px 18px; }
  .logo { width: 32px; height: 32px; display: block; filter: drop-shadow(0 6px 12px rgba(0,0,0,.35)); }
  .name { font-size: 20px; font-weight: 700; letter-spacing: -0.02em; }
  .gear { margin-inline-start: auto; width: 30px; height: 30px; color: var(--text-2); transition: background .2s, color .2s, transform .4s var(--spring); }
  .gear:hover { color: var(--text); transform: rotate(45deg); }
  .gear.on { color: var(--text); background: rgba(255,255,255,.16); }
  .label { font-size: 12px; font-weight: 600; color: var(--text-3); text-transform: uppercase; letter-spacing: .06em; padding: 14px 12px 6px; }
  .label.row { display: flex; align-items: center; justify-content: space-between; padding-inline-end: 2px; }
  .add { width: 28px; height: 28px; color: var(--text-2); }
  nav { display: flex; flex-direction: column; gap: 2px; }
  .item {
    display: flex; align-items: center; gap: 10px;
    height: 38px; padding: 0 10px;
    border-radius: 12px;
    color: var(--text-2);
    font-weight: 500;
    text-align: start;
    transition: background .2s var(--ease), color .2s, transform .2s var(--spring);
    width: 100%;
    min-width: 0;
  }
  /* Narrower sidebar: labels stay on one line. */
  .item > span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .item:hover { background: var(--glass-hover); color: var(--text); }
  .item:active { transform: scale(.98); }
  .item.active { background: rgba(255,255,255,.18); color: var(--text); box-shadow: 0 1px 0 rgba(255,255,255,.12) inset; }
  .item em.warn { color: #ffd7a3; background: rgba(255,170,60,.18); padding: 1px 8px; border-radius: 999px; }
  .item em { margin-inline-start: auto; font-style: normal; font-size: 12px; color: var(--text-3); }
  .playlists { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; min-height: 0; margin-inline-end: -6px; padding-inline-end: 6px; }
  .pl { height: 42px; padding: 0 8px; }
  .pl :global(.pinned) { margin-inline-start: auto; color: var(--text-3); flex-shrink: 0; }
  .ghost { color: var(--text-3); }
  .ghost-ic { width: 28px; height: 28px; border-radius: 7px; display: grid; place-items: center; border: 1px dashed rgba(255,255,255,.25); flex-shrink: 0; }
  .ghost:hover .ghost-ic { border-color: rgba(255,255,255,.5); }
  .empty { color: var(--text-3); font-size: 12px; padding: 4px 12px; margin: 0; }
  .foot { border-top: 1px solid var(--stroke-soft); padding-top: 8px; margin-top: 8px; }
  .scan { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--text-2); padding: 4px 12px 8px; }
  .scan :global(.spin) { animation: spin 1s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
