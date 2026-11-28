<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import Ambient from "./lib/components/Ambient.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import TopBar from "./lib/components/TopBar.svelte";
  import PlayerBar from "./lib/components/PlayerBar.svelte";
  import QueuePanel from "./lib/components/QueuePanel.svelte";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import Dialog from "./lib/components/Dialog.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import Home from "./lib/views/Home.svelte";
  import Songs from "./lib/views/Songs.svelte";
  import Albums from "./lib/views/Albums.svelte";
  import AlbumDetail from "./lib/views/AlbumDetail.svelte";
  import Artists from "./lib/views/Artists.svelte";
  import ArtistDetail from "./lib/views/ArtistDetail.svelte";
  import Favorites from "./lib/views/Favorites.svelte";
  import Recent from "./lib/views/Recent.svelte";
  import Playlist from "./lib/views/Playlist.svelte";
  import Settings from "./lib/views/Settings.svelte";
  import Search from "./lib/views/Search.svelte";
  import Stats from "./lib/views/Stats.svelte";
  import Review from "./lib/views/Review.svelte";
  import FixDialog from "./lib/components/FixDialog.svelte";
  import LyricsPanel from "./lib/components/LyricsPanel.svelte";
  import Coverflow from "./lib/components/Coverflow.svelte";
  import { boot, ui, player, lib } from "./lib/store.svelte";
  import { i18n, setLang, isLang } from "./lib/i18n/index.svelte";
  import { invoke, isTauri } from "./lib/api";
  import { initRemote } from "./lib/remote.svelte";
  import { loadAppIcon } from "./lib/appicons";
  import { initMedia } from "./lib/media.svelte";
  import Splash from "./lib/components/Splash.svelte";
  import UpdateBanner from "./lib/components/UpdateBanner.svelte";
  let splash = $state(true);
  let iconReady = $state(false);

  let scroller = $state<HTMLDivElement>();

  // A language picked in the installer wins once (on the first launch after that install);
  // after that the choice made in Settings is kept, including across automatic updates.
  async function adoptInstallerLanguage() {
    if (!isTauri) return;
    const chosen = await invoke<string | null>("installer_language").catch(() => null);
    let seen: string | null = null;
    try { seen = localStorage.getItem("ecco.installerLang"); } catch {}
    if (chosen && chosen !== seen && isLang(chosen)) {
      setLang(chosen);
      try { localStorage.setItem("ecco.installerLang", chosen); } catch {}
    }
  }

  // The backend (tray menu, taskbar buttons, errors) follows the interface language,
  // and the "unknown artist/album" placeholders are shown in it.
  let firstLang = true;
  $effect(() => {
    const lang = i18n.lang;
    if (isTauri) invoke("set_language", { lang }).catch(() => {});
    if (firstLang) { firstLang = false; return; }
    if (lib.loaded) lib.loadTracks();
  });

  onMount(() => {
    adoptInstallerLanguage().finally(() => boot().then(() => { initMedia(); initRemote(); }));
    loadAppIcon().then((i) => { ui.appIcon = i; iconReady = true; });
  });

  // Scroll back to the top whenever the view changes
  $effect(() => {
    ui.view;
    scroller?.scrollTo({ top: 0 });
  });

  function keys(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (t.tagName === "INPUT" || t.isContentEditable) return;
    if (e.code === "Space") { e.preventDefault(); player.toggle(); }
    else if (e.ctrlKey && e.key === "ArrowRight") player.next();
    else if (e.ctrlKey && e.key === "ArrowLeft") player.prev();
    else if (e.altKey && e.key === "ArrowLeft") {
      if (ui.lyricsOpen || ui.flowOpen) { ui.lyricsOpen = false; ui.flowOpen = false; }
      else ui.back();
    }
    else if (e.key === "Escape" && ui.lyricsOpen) ui.lyricsOpen = false;
  }
</script>

<svelte:window onkeydown={keys} oncontextmenu={(e) => e.preventDefault()} />

<Ambient />

<div class="app">
  <div class="shell">
    <div class="panel side glass glass-edge"><Sidebar /></div>
    <main class="panel main glass glass-edge">
      <TopBar />
      <div class="scroller" bind:this={scroller}>
        {#key JSON.stringify(ui.view)}
          <div class="view" in:fly={{ y: 14, duration: 380, opacity: 0 }}>
            {#if ui.view.name === "home"}<Home />
            {:else if ui.view.name === "songs"}<Songs />
            {:else if ui.view.name === "albums"}<Albums />
            {:else if ui.view.name === "album"}<AlbumDetail id={ui.view.id} />
            {:else if ui.view.name === "artists"}<Artists />
            {:else if ui.view.name === "artist"}<ArtistDetail id={ui.view.id} />
            {:else if ui.view.name === "favorites"}<Favorites />
            {:else if ui.view.name === "recent"}<Recent />
            {:else if ui.view.name === "playlist"}<Playlist id={ui.view.id} />
            {:else if ui.view.name === "folders"}<Settings section="library" />
            {:else if ui.view.name === "settings"}<Settings section={ui.view.section} />
            {:else if ui.view.name === "search"}<Search />
            {:else if ui.view.name === "stats"}<Stats />
            {:else if ui.view.name === "review"}<Review />
            {/if}
          </div>
        {/key}
      </div>
      <LyricsPanel />
      <Coverflow />
      <QueuePanel />
    </main>
  </div>
  <div class="player"><PlayerBar /></div>
</div>

{#if splash}<Splash ready={iconReady} ondone={() => (splash = false)} />{/if}
<UpdateBanner />
<ContextMenu />
<Dialog />
<FixDialog />
<Toasts />

<style>
  .app { position: relative; z-index: 1; height: 100%; display: flex; flex-direction: column; padding: 12px; gap: 12px; }
  .shell { flex: 1; min-height: 0; display: grid; grid-template-columns: 212px minmax(0, 1fr); gap: 12px; }
  .panel { border-radius: var(--radius-xl); min-height: 0; }
  .side { background: rgba(70, 70, 82, 0.34); }
  .main { position: relative; display: flex; flex-direction: column; overflow: hidden; background: rgba(110, 110, 124, 0.2); }
  .scroller { flex: 1; overflow-y: auto; overflow-x: hidden; padding: 8px 30px 40px; scrollbar-gutter: stable; }
  .view { min-height: 100%; }
  .player { flex-shrink: 0; }
</style>
