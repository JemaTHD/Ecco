// Windows media overlay (SMTC) and media keys.
// Rust forwards the buttons through `media://control`; we send back what's playing.

import { invoke, listen } from "./api";
import { player } from "./store.svelte";

interface Control {
  action: "play" | "pause" | "toggle" | "next" | "previous" | "stop" | "seek" | "seekBy";
  value: number;
}

export function initMedia() {
  listen<Control>("media://control", ({ action, value }) => {
    switch (action) {
      case "play":
        if (!player.playing) player.toggle();
        break;
      case "pause":
      case "stop":
        if (player.playing) player.toggle();
        break;
      case "toggle":
        player.toggle();
        break;
      case "next":
        player.next();
        break;
      case "previous":
        player.prev();
        break;
      case "seek":
        player.seek(value);
        break;
      case "seekBy":
        player.seek(Math.max(0, Math.min(player.duration, player.position + value)));
        break;
    }
  });

  $effect.root(() => {
    $effect(() => {
      const t = player.current;
      invoke("media_track", {
        track: t && {
          title: t.title,
          artist: t.artist,
          album: t.album,
          cover: t.cover,
          duration: t.duration,
        },
      });
    });

    // Windows moves the progress bar by itself while playing, so the position is
    // only sent on track change, play/pause, or after a seek.
    let lastId: number | null = null;
    let lastPlaying: boolean | null = null;
    let lastPos = 0;
    let lastAt = 0;
    $effect(() => {
      const id = player.currentId;
      const playing = player.playing;
      const pos = player.position;
      const now = performance.now();
      const expected = lastPos + (lastPlaying ? (now - lastAt) / 1000 : 0);
      if (id !== lastId || playing !== lastPlaying || Math.abs(pos - expected) > 2) {
        invoke("media_state", { playing, position: pos });
      }
      lastId = id;
      lastPlaying = playing;
      lastPos = pos;
      lastAt = now;
    });
  });
}
