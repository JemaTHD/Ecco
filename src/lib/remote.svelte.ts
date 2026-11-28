// Bridge between the main window and the taskbar controls (tray icon, mini player,
// thumbnail buttons). Rust and the mini player send commands; we answer with the
// current track so they can show it.
import { coverUrl, invoke, isTauri, listen } from "./api";
import { lib, player } from "./store.svelte";

export type RemoteCmd = "toggle" | "next" | "prev" | "favorite";

export interface MiniState {
  title: string | null;
  artist: string | null;
  cover: string | null;
  playing: boolean;
  favorite: boolean;
  duration: number;
}

function snapshot(): MiniState {
  const t = player.current;
  return {
    title: t?.title ?? null,
    artist: t?.artist ?? null,
    cover: coverUrl(t?.cover),
    playing: player.playing,
    favorite: t ? lib.favorites.has(t.id) : false,
    duration: player.duration,
  };
}

async function broadcast(s: MiniState) {
  if (!isTauri) return;
  const { emitTo } = await import("@tauri-apps/api/event");
  emitTo("mini", "mini://state", s).catch(() => {});
}

export function initRemote() {
  listen<RemoteCmd>("remote://cmd", (cmd) => {
    if (cmd === "toggle") player.toggle();
    else if (cmd === "next") player.next();
    else if (cmd === "prev") player.prev();
    else if (cmd === "favorite" && player.currentId != null) lib.toggleFavorite(player.currentId);
  });
  listen("mini://ready", () => broadcast(snapshot()));

  $effect.root(() => {
    $effect(() => {
      const s = snapshot();
      invoke("remote_state", { title: s.title, artist: s.artist, playing: s.playing }).catch(() => {});
      broadcast(s);
    });
  });
}
