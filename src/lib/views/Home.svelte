<script lang="ts">
  import { Play, Heart, Shuffle, Ellipsis, ChevronRight, Pin } from "@lucide/svelte";
  import Cover from "../components/Cover.svelte";
  import AlbumCard from "../components/AlbumCard.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import Equalizer from "../components/Equalizer.svelte";
  import { coverUrl } from "../api";
  import { lib, player, ui, trackMenu, fmtTime, albumKey } from "../store.svelte";
  import { t } from "../i18n/index.svelte";

  // Featured album: the one from the last played track, otherwise the latest added.
  const featured = $derived.by(() => {
    const last = lib.recent.map((id) => lib.byId.get(id)).find(Boolean);
    return (last && lib.albumsByKey.get(albumKey(last))) ?? lib.recentlyAdded[0];
  });
  const recentTracks = $derived(lib.recent.filter((id) => lib.byId.has(id)).slice(0, 6));
  const pinnedTracks = $derived([...lib.pinned].filter((id) => lib.byId.has(id)));
  const pinnedLists = $derived(lib.playlists.filter((p) => p.pinned));
  const greeting = $derived.by(() => {
    const h = new Date().getHours();
    return h < 6 ? t("home.night") : h < 18 ? t("home.day") : t("home.evening");
  });
</script>

{#if lib.loaded && !lib.tracks.length}
  <EmptyState />
{:else}
  <div class="home">
    <!-- Right column, like "Top Streams" and "Categories" in the mockup -->
    <aside class="right">
      <section class="card glass-edge">
        <div class="sec-h"><h3 class="h2">{t("home.pinned")}</h3><Pin size={15} class="dim" /></div>
        {#each pinnedTracks.slice(0, 8) as id, i (id)}
          {@const tr = lib.byId.get(id)!}
          <div class="pin-row" role="row" tabindex="-1" ondblclick={() => player.playList(pinnedTracks, i)} oncontextmenu={(e) => ui.openMenu(e, trackMenu([id]))}>
            <span class="n">{i + 1}</span>
            <button class="pin-art" aria-label={t("menu.play")} onclick={() => player.playList(pinnedTracks, i)}>
              <Cover cover={tr.cover} size="44px" radius="8px" />
              <span class="pin-play"><Play size={14} fill="currentColor" strokeWidth={0} /></span>
            </button>
            <div class="pm">
              <div class="tt ellipsis" class:cur={player.currentId === id}>{tr.title}</div>
              <div class="ar ellipsis">{tr.artist}</div>
            </div>
            <span class="d">{fmtTime(tr.duration)}</span>
            <button class="icon-btn sm" class:on={lib.favorites.has(id)} aria-label={t("track.favorite")} onclick={() => lib.toggleFavorite(id)}>
              <Heart size={14} fill={lib.favorites.has(id) ? "currentColor" : "none"} />
            </button>
          </div>
        {:else}
          <p class="hint">{t("home.pinnedHint")}</p>
        {/each}
      </section>

      <section>
        <div class="sec-h">
          <h3 class="h2">{t("home.pinnedPlaylists")}</h3>
          <button class="more" onclick={(e) => ui.openMenu(e, [
            { label: t("playlist.new"), icon: "plus", action: () => lib.createPlaylist() },
            { label: t("menu.playlistFromFolder"), icon: "folder", action: () => lib.importFolderPlaylists() },
          ])}>{t("home.newPlaylist")}</button>
        </div>
        <div class="tiles">
          {#each pinnedLists as p (p.id)}
            {@const covers = lib.playlistCovers(p)}
            <button class="tile" onclick={() => ui.go({ name: "playlist", id: p.id })}>
              {#if covers[0]}<img src={coverUrl(covers[0])} alt="" />{/if}
              <span class="tile-name">{p.name}</span>
            </button>
          {:else}
            <p class="hint">{t("home.pinnedPlaylistsHint")}</p>
          {/each}
        </div>
      </section>
    </aside>
    {#if featured}
        <section class="hero glass-edge">
          {#if coverUrl(featured.cover)}
            <img class="bg" src={coverUrl(featured.cover)} alt="" />
          {/if}
          <div class="shade"></div>
          <div class="hero-in">
            <Cover cover={featured.cover} size="150px" radius="16px" />
            <div class="hero-txt">
              <span class="kicker">{greeting} · {t("home.listenAgain")}</span>
              <h2>{featured.title}</h2>
              <span class="by">{featured.artist}{featured.year ? ` · ${featured.year}` : ""}</span>
              <div class="hero-btns">
                <button class="pill-btn primary" onclick={() => player.playList(featured.trackIds)}>
                  <Play size={15} fill="currentColor" strokeWidth={0} /> {t("menu.play")}
                </button>
                <button class="pill-btn" onclick={() => player.shufflePlay(featured.trackIds)}>
                  <Shuffle size={15} /> {t("action.shuffle")}
                </button>
                <button class="icon-btn filled" aria-label={t("action.more")} onclick={(e) => ui.openMenu(e, trackMenu(featured.trackIds))}>
                  <Ellipsis size={16} />
                </button>
              </div>
            </div>
          </div>
        </section>
      {/if}

      <section>
        <div class="sec-h">
          <h3 class="h2">{t("recent.title")}</h3>
          <button class="more" onclick={() => ui.go({ name: "recent" })}>{t("home.seeAll")} <ChevronRight size={14} class="flip-rtl" /></button>
        </div>
        <div class="row-scroll">
          {#each lib.recentlyAdded.slice(0, 12) as a (a.key)}
            <div class="cell"><AlbumCard album={a} /></div>
          {/each}
        </div>
      </section>

      {#if recentTracks.length}
        <section>
          <div class="sec-h"><h3 class="h2">{t("home.recentlyPlayed")}</h3></div>
          <div class="tracks">
            {#each recentTracks as id, i (id)}
              {@const tr = lib.byId.get(id)!}
              <div class="tr" role="row" tabindex="-1" ondblclick={() => player.playList(recentTracks, i)} oncontextmenu={(e) => ui.openMenu(e, trackMenu([id]))}>
                <span class="n">{#if player.currentId === id}<Equalizer playing={player.playing} />{:else}{i + 1}{/if}</span>
                <Cover cover={tr.cover} size="40px" radius="8px" />
                <span class="tt ellipsis" class:cur={player.currentId === id}>{tr.title}</span>
                <span class="ar ellipsis">{tr.artist}</span>
                <span class="al ellipsis">{tr.album}</span>
                <span class="d">{fmtTime(tr.duration)}</span>
                <button class="icon-btn" class:on={lib.favorites.has(id)} aria-label={t("track.favorite")} onclick={() => lib.toggleFavorite(id)}>
                  <Heart size={15} fill={lib.favorites.has(id) ? "currentColor" : "none"} />
                </button>
              </div>
            {/each}
          </div>
        </section>
      {/if}

  </div>
{/if}

<style>
  /* The right column stays next to the hero; Recently added and Recently played
     go underneath at full width so there's no empty space bottom right.
     The column has a max height (scrolls inside) and the hero stretches to match it. */
  .home { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 30px 28px; }
  .home > section { grid-column: 1 / -1; min-width: 0; }
  .home > .hero { grid-column: 1; grid-row: 1; }
  .right { grid-column: 2; grid-row: 1; display: flex; flex-direction: column; gap: 24px; min-width: 0;
    max-height: 340px; overflow-y: auto; padding-bottom: 28px;
    /* No visible scrollbar: a fade at the bottom hints there's more. */
    scrollbar-width: none;
    -webkit-mask-image: linear-gradient(#000 calc(100% - 32px), transparent); mask-image: linear-gradient(#000 calc(100% - 32px), transparent); }
  .right::-webkit-scrollbar { display: none; }
  @media (max-width: 1180px) {
    .home { grid-template-columns: minmax(0, 1fr); }
    .home > .hero, .right { grid-column: 1; grid-row: auto; max-height: none; overflow: visible; padding-bottom: 0; -webkit-mask-image: none; mask-image: none; }
  }

  .hero { position: relative; min-height: 240px; border-radius: var(--radius-lg); overflow: hidden; display: flex; align-items: flex-end; }
  .hero .bg { position: absolute; inset: -20%; width: 140%; height: 140%; object-fit: cover; filter: blur(36px) saturate(1.5) brightness(.8); }
  .shade { position: absolute; inset: 0; background: linear-gradient(90deg, rgba(0,0,0,.5), rgba(0,0,0,.05) 70%), linear-gradient(0deg, rgba(0,0,0,.35), transparent 60%); }
  .hero-in { position: relative; display: flex; align-items: flex-end; gap: 24px; padding: 26px; width: 100%; animation: rise .6s var(--ease) both; }
  .hero-txt { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .kicker { font-size: 11px; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; color: rgba(255,255,255,.75); }
  .hero h2 { margin: 0; font-size: 34px; font-weight: 800; letter-spacing: -0.03em; line-height: 1.1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .by { color: rgba(255,255,255,.8); font-size: 15px; }
  .hero-btns { display: flex; gap: 10px; margin-top: 14px; align-items: center; }
  @keyframes rise { from { opacity: 0; transform: translateY(12px); } }

  .sec-h { display: flex; align-items: center; justify-content: space-between; margin-bottom: 14px; }
  .sec-h :global(.dim) { color: var(--text-3); }
  .more { display: inline-flex; align-items: center; gap: 2px; color: var(--accent); font-size: 13px; font-weight: 500; }
  .more:hover { text-decoration: underline; }

  .row-scroll { display: grid; grid-auto-flow: column; grid-auto-columns: 158px; gap: 20px; overflow-x: auto; padding: 6px 2px 10px; margin: -6px -2px 0; scroll-snap-type: x proximity; }
  .cell { scroll-snap-align: start; }

  .tracks { display: flex; flex-direction: column; }
  .tr { display: grid; grid-template-columns: 28px 40px minmax(0, 2fr) minmax(0, 1.2fr) minmax(0, 1.2fr) 44px 34px; align-items: center; gap: 14px; height: 56px; padding: 0 10px; border-radius: 12px; transition: background .15s; }
  .tr:hover { background: var(--glass-hover); }
  .n { color: var(--text-3); text-align: center; font-size: 13px; font-variant-numeric: tabular-nums; display: grid; place-items: center; }
  .tt { font-weight: 500; }
  .tt.cur { color: var(--accent); }
  .ar, .al { color: var(--text-2); font-size: 13px; }
  .d { color: var(--text-2); font-size: 12px; font-variant-numeric: tabular-nums; text-align: end; }
  .icon-btn { width: 32px; height: 32px; color: var(--text-2); }
  .icon-btn.on { color: var(--accent); }
  .icon-btn.sm { width: 28px; height: 28px; }

  .card { padding: 18px 14px 10px; border-radius: var(--radius-lg); background: rgba(0,0,0,.14); }
  .card .sec-h { padding: 0 6px; }
  .pin-row { display: grid; grid-template-columns: 16px 44px minmax(0, 1fr) auto 28px; align-items: center; gap: 12px; padding: 8px 6px; border-radius: 12px; border-bottom: 1px solid var(--stroke-soft); transition: background .15s; }
  .pin-row:last-of-type { border-bottom: 0; }
  .pin-row:hover { background: var(--glass-hover); }
  .pin-art { position: relative; border-radius: 8px; }
  .pin-play { position: absolute; inset: 0; display: grid; place-items: center; background: rgba(0,0,0,.4); border-radius: 8px; opacity: 0; transition: opacity .2s; }
  .pin-row:hover .pin-play { opacity: 1; }
  .pm { min-width: 0; }
  .pm .tt { font-size: 13px; }
  .pm .ar { font-size: 12px; }
  .hint { color: var(--text-3); font-size: 12px; line-height: 1.5; margin: 0 6px 10px; }

  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .tiles .hint { grid-column: 1 / -1; }
  .tile { position: relative; height: 78px; border-radius: 14px; overflow: hidden; background: linear-gradient(135deg, #6a4dff, #ff4d8d); display: grid; place-items: center; transition: transform .3s var(--spring); }
  .tile:hover { transform: scale(1.04); }
  .tile:active { transform: scale(.97); }
  .tile img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; filter: brightness(.6) saturate(1.3); }
  .tile-name { position: relative; font-weight: 700; font-size: 16px; padding: 0 10px; text-shadow: 0 2px 12px rgba(0,0,0,.5); }
</style>
