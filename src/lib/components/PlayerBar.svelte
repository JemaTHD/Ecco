<script lang="ts">
  import {
    Play, Pause, SkipBack, SkipForward, Shuffle, Repeat, Repeat1,
    Heart, ListMusic, GalleryHorizontal, MessageSquareQuote, Volume2, Volume1, VolumeX, Ellipsis, SlidersVertical,
  } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import Slider from "./Slider.svelte";
  import { lib, player, ui, trackMenu, fmtTime, albumKey } from "../store.svelte";
  import { audio } from "../audio.svelte";
  import { t } from "../i18n/index.svelte";

  const cur = $derived(player.current);
  const vol = $derived(player.muted ? 0 : player.volume);
</script>

<div class="bar glass glass-edge">
  <!-- Transport controls (on the left, like the mockups) -->
  <!-- Media transport keeps its usual left-to-right order, also in Arabic and Urdu. -->
  <div class="transport" dir="ltr">
    <button class="icon-btn small" class:on={player.shuffle} aria-label={t("action.shuffle")} onclick={() => player.toggleShuffle()}>
      <Shuffle size={16} />
    </button>
    <button class="icon-btn" aria-label={t("player.previous")} onclick={() => player.prev()}>
      <SkipBack size={20} fill="currentColor" />
    </button>
    <button class="play" aria-label={player.playing ? t("player.pause") : t("player.play")} onclick={() => player.toggle()}>
      {#key player.playing}
        <span class="pi">
          {#if player.playing}
            <Pause size={20} fill="currentColor" strokeWidth={0} />
          {:else}
            <Play size={20} fill="currentColor" strokeWidth={0} />
          {/if}
        </span>
      {/key}
    </button>
    <button class="icon-btn" aria-label={t("player.next")} onclick={() => player.next()}>
      <SkipForward size={20} fill="currentColor" />
    </button>
    <button class="icon-btn small" class:on={player.repeat !== "off"} aria-label={t("player.repeat")} onclick={() => player.cycleRepeat()}>
      {#if player.repeat === "one"}<Repeat1 size={16} />{:else}<Repeat size={16} />{/if}
    </button>
  </div>

  <!-- Now playing, center widget -->
  <div class="now">
    {#if cur}
      <button class="art" onclick={() => ui.go({ name: "album", id: albumKey(cur) })} aria-label={t("player.viewAlbum")}>
        <Cover cover={cur.cover} size="46px" radius="9px" />
      </button>
      <div class="info">
        <div class="line">
          <div class="txt">
            <div class="title ellipsis">{cur.title}</div>
            <div class="artist ellipsis">{cur.artist} — {cur.album}</div>
          </div>
          <button class="icon-btn small" class:on={lib.favorites.has(cur.id)} aria-label={t("track.favorite")} onclick={() => lib.toggleFavorite(cur.id)}>
            <Heart size={16} fill={lib.favorites.has(cur.id) ? "currentColor" : "none"} />
          </button>
          <button class="icon-btn small" aria-label={t("action.more")} onclick={(e) => ui.openMenu(e, trackMenu([cur.id]))}>
            <Ellipsis size={16} />
          </button>
        </div>
        <div class="seek" dir="ltr">
          <span>{fmtTime(player.position)}</span>
          <Slider value={player.position} max={player.duration || cur.duration} label={t("player.position")} onchange={(v) => player.seek(v)} />
          <span>{fmtTime(player.duration || cur.duration)}</span>
        </div>
      </div>
    {:else}
      <div class="idle">{t("player.idle")}</div>
    {/if}
  </div>

  <!-- Actions -->
  <div class="actions">
    <button class="icon-btn" class:filled={ui.lyricsOpen} aria-label={t("player.lyrics")} title={t("player.lyrics")} onclick={() => { ui.lyricsOpen = !ui.lyricsOpen; ui.flowOpen = false; }}>
      <MessageSquareQuote size={18} />
    </button>
    <button class="icon-btn" class:filled={ui.flowOpen} aria-label={t("player.coverflow")} title={t("player.coverflow")} onclick={() => { ui.flowOpen = !ui.flowOpen; ui.lyricsOpen = false; }}>
      <GalleryHorizontal size={18} />
    </button>
    <button class="icon-btn" class:on={audio.eqEnabled} aria-label={t("settings.equalizer")} title={t("settings.equalizer")} onclick={() => ui.go({ name: "settings", section: "playback" })}>
      <SlidersVertical size={18} />
    </button>
    <button class="icon-btn" class:filled={ui.queueOpen} aria-label={t("player.queue")} onclick={() => (ui.queueOpen = !ui.queueOpen)}>
      <ListMusic size={18} />
    </button>
    <button class="icon-btn" aria-label={t("player.mute")} onclick={() => player.toggleMute()}>
      {#if vol === 0}<VolumeX size={18} />{:else if vol < 0.5}<Volume1 size={18} />{:else}<Volume2 size={18} />{/if}
    </button>
    <div class="vol" dir="ltr">
      <Slider value={vol} max={1} label={t("player.volume")} thick oninput={(v) => player.setVolume(v)} onchange={(v) => player.setVolume(v)} />
    </div>
  </div>
</div>

<style>
  .bar {
    height: 78px;
    border-radius: 999px;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 18px;
    padding: 0 22px 0 14px;
    background: rgba(70, 70, 82, 0.38);
  }
  .transport { display: flex; align-items: center; gap: 4px; }
  .transport .icon-btn { width: 40px; height: 40px; }
  .icon-btn.small { width: 32px; height: 32px; color: var(--text-2); }
  .icon-btn.small.on { color: var(--accent); }
  .play {
    width: 50px; height: 50px; border-radius: 50%;
    display: grid; place-items: center;
    background: #fff; color: #111;
    margin: 0 4px;
    box-shadow: 0 8px 24px -8px rgba(255,255,255,.45);
    transition: transform .25s var(--spring), box-shadow .2s;
  }
  .play:hover { transform: scale(1.06); }
  .play:active { transform: scale(.92); }
  .pi { display: grid; animation: pop .3s var(--spring); }
  @keyframes pop { from { transform: scale(.4) rotate(-30deg); opacity: 0; } }

  .now {
    display: flex; align-items: center; gap: 12px;
    height: 60px;
    padding: 0 10px 0 7px;
    border-radius: 18px;
    background: rgba(0,0,0,.2);
    box-shadow: inset 0 1px 1px rgba(0,0,0,.25), 0 1px 0 rgba(255,255,255,.06);
    min-width: 0;
    max-width: 640px;
    width: 100%;
    justify-self: center;
  }
  .art { display: block; border-radius: 9px; transition: transform .25s var(--spring); }
  .art:hover { transform: scale(1.05); }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .line { display: flex; align-items: center; gap: 2px; }
  .txt { flex: 1; min-width: 0; }
  .title { font-weight: 600; font-size: 13px; }
  .artist { font-size: 12px; color: var(--text-2); }
  .seek { display: flex; align-items: center; gap: 10px; font-size: 11px; color: var(--text-3); font-variant-numeric: tabular-nums; }
  .seek :global(.slider) { flex: 1; }
  .idle { flex: 1; text-align: center; color: var(--text-3); font-size: 13px; }

  .actions { display: flex; align-items: center; gap: 4px; }
  .vol { width: 110px; margin-inline-start: 4px; }
</style>
