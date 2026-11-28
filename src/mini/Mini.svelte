<script lang="ts">
  import { onMount } from "svelte";
  import { Heart, Music, Pause, Play, SkipBack, SkipForward, SquareArrowOutUpRight } from "@lucide/svelte";
  import { invoke, listen, isTauri } from "../lib/api";
  import type { MiniState, RemoteCmd } from "../lib/remote.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let s = $state<MiniState>({ title: null, artist: null, cover: null, playing: false, favorite: false, duration: 0 });
  let position = $state(0);
  let duration = $state(0);
  const progress = $derived(duration > 0 ? Math.min(1, position / duration) : 0);

  async function send(cmd: RemoteCmd) {
    if (cmd === "toggle") s.playing = !s.playing; // instant feedback, corrected by the next status
    if (!isTauri) return;
    const { emitTo } = await import("@tauri-apps/api/event");
    emitTo("main", "remote://cmd", cmd);
  }

  onMount(() => {
    listen<MiniState>("mini://state", (n) => {
      s = n;
      if (n.duration > 0) duration = n.duration;
    });
    listen<{ playing: boolean; position: number; duration: number }>("player://status", (st) => {
      s.playing = st.playing;
      position = st.position;
      if (st.duration > 0) duration = st.duration;
    });
    if (isTauri) import("@tauri-apps/api/event").then(({ emitTo }) => emitTo("main", "mini://ready"));
  });
</script>

<div class="card" class:empty={!s.title}>
  {#if s.cover}<div class="bg" style:background-image={`url("${s.cover}")`}></div>{/if}
  <div class="tint"></div>

  <div class="art">
    {#if s.cover}<img src={s.cover} alt="" />{:else}<Music size={30} strokeWidth={1.6} />{/if}
  </div>

  <div class="side">
    <div class="head">
      <div class="text">
        <div class="title">{s.title ?? t("mini.nothing")}</div>
        <div class="artist">{s.artist ?? "Ecco"}</div>
      </div>
      <button class="icon small" title={t("mini.open")} aria-label={t("mini.open")} onclick={() => invoke("show_main_window")}>
        <SquareArrowOutUpRight size={15} />
      </button>
    </div>

    <div class="bar"><div class="fill" style:width="{progress * 100}%"></div></div>

    <div class="controls" dir="ltr">
      <button class="icon small" class:on={s.favorite} title={t("track.favorite")} aria-label={t("track.favorite")} disabled={!s.title}
        onclick={() => { s.favorite = !s.favorite; send("favorite"); }}>
        <Heart size={16} fill={s.favorite ? "currentColor" : "none"} />
      </button>
      <button class="icon" title={t("player.previous")} aria-label={t("player.previous")} onclick={() => send("prev")}>
        <SkipBack size={20} fill="currentColor" />
      </button>
      <button class="icon play" title={s.playing ? t("player.pause") : t("player.play")} aria-label={s.playing ? t("player.pause") : t("player.play")} onclick={() => send("toggle")}>
        {#if s.playing}<Pause size={20} fill="currentColor" />{:else}<Play size={20} fill="currentColor" />{/if}
      </button>
      <button class="icon" title={t("player.next")} aria-label={t("player.next")} onclick={() => send("next")}>
        <SkipForward size={20} fill="currentColor" />
      </button>
      <span class="spacer"></span>
    </div>
  </div>
</div>

<style>
  :global(html), :global(body), :global(#app) { background: transparent; }

  .card {
    position: relative;
    display: flex;
    gap: 14px;
    height: 100vh;
    padding: 12px;
    overflow: hidden;
    border-radius: var(--radius-lg);
    background: #1b1b22;
    border: 1px solid var(--stroke);
    animation: rise 0.28s var(--ease);
  }
  .bg {
    position: absolute;
    inset: -40px;
    background-size: cover;
    background-position: center;
    filter: blur(36px) saturate(160%);
    opacity: 0.75;
  }
  .tint { position: absolute; inset: 0; background: linear-gradient(120deg, rgba(14, 14, 20, 0.55), rgba(14, 14, 20, 0.78)); }
  .art, .side { position: relative; }

  .art {
    flex: none;
    width: 106px;
    height: 106px;
    display: grid;
    place-items: center;
    overflow: hidden;
    border-radius: var(--radius-md);
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.04));
    color: var(--text-3);
    box-shadow: 0 10px 26px -10px rgba(0, 0, 0, 0.7);
  }
  .art img { width: 100%; height: 100%; object-fit: cover; }

  .side { flex: 1; min-width: 0; display: flex; flex-direction: column; justify-content: space-between; }
  .head { display: flex; align-items: flex-start; gap: 6px; }
  .text { flex: 1; min-width: 0; padding-top: 2px; }
  .title, .artist { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .title { font-size: 14px; font-weight: 600; }
  .artist { margin-top: 2px; font-size: 12.5px; color: var(--text-2); }

  .bar { height: 4px; border-radius: 2px; background: rgba(255, 255, 255, 0.16); overflow: hidden; }
  .fill { height: 100%; background: var(--text); border-radius: 2px; transition: width 0.25s linear; }

  .controls { display: flex; align-items: center; justify-content: space-between; }
  .spacer { width: 28px; }
  .icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    color: var(--text);
    transition: background 0.15s, transform 0.15s var(--spring);
  }
  .icon:hover { background: var(--glass-hover); }
  .icon:active { transform: scale(0.9); }
  .icon:disabled { opacity: 0.35; pointer-events: none; }
  .icon.small { width: 28px; height: 28px; color: var(--text-2); }
  .icon.small:hover { color: var(--text); }
  .icon.on { color: var(--accent); }
  .play { width: 40px; height: 40px; background: rgba(255, 255, 255, 0.16); }
  .play:hover { background: rgba(255, 255, 255, 0.26); }
  .empty .bar { opacity: 0.4; }

  @keyframes rise { from { opacity: 0; transform: translateY(8px); } to { opacity: 1; transform: none; } }
</style>
