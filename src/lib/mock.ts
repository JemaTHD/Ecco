// Fake data to preview the UI in a browser, without Tauri.
type Cb = (p: any) => void;
const listeners = new Map<string, Set<Cb>>();
const emit = (e: string, p: unknown) => listeners.get(e)?.forEach((cb) => cb(p));

const artists = ["Nova Lane", "The Paper Kites", "Lumen", "Aurora Fields", "Kaito", "Mira Sol", "Dusk Theory", "Glass Harbor", "Velvet Coast", "Orion & the Tide"];
const words = ["Midnight", "Golden", "Neon", "Echoes", "Silver", "Ocean", "Paper", "Velvet", "Summer", "Static", "Northern", "Bloom", "Drift", "Satellite", "Afterglow", "Horizon"];
const nouns = ["Dreams", "Lights", "Hearts", "Avenue", "Skies", "Waves", "Rooms", "Gardens", "City", "Signals", "Season", "Machines"];

let seed = 7;
const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
const pick = <T,>(a: T[]) => a[Math.floor(rnd() * a.length)];

const tracks: any[] = [];
let id = 1;
for (let a = 0; a < 28; a++) {
  const artist = a === 27 ? "Artiste inconnu" : artists[a % artists.length];
  const album = a === 27 ? "Rip CD 2009" : `${pick(words)} ${pick(nouns)}`;
  const n = 6 + Math.floor(rnd() * 8);
  for (let t = 1; t <= n; t++) {
    tracks.push({
      id: id++, title: `${pick(words)} ${pick(nouns)}`, artist, album, albumArtist: artist,
      trackNo: t, discNo: 1, year: 2014 + (a % 11), genre: "Pop", duration: 150 + Math.floor(rnd() * 140),
      cover: a >= 26 ? null : `c${a}`, addedAt: 1_700_000_000 + a * 86400,
    });
  }
}
const playlists = [
  { id: 1, name: "Focus profond", createdAt: 0, pinned: true, sourceDir: null as string | null, trackIds: tracks.slice(3, 40).map((t) => t.id) },
  { id: 2, name: "Lo-fi du soir", createdAt: 0, pinned: true, sourceDir: null as string | null, trackIds: tracks.slice(60, 90).map((t) => t.id) },
  { id: 3, name: "Road trip", createdAt: 0, pinned: false, sourceDir: null as string | null, trackIds: tracks.slice(120, 150).map((t) => t.id) },
  { id: 4, name: "Noël", createdAt: 0, pinned: false, sourceDir: null as string | null, trackIds: tracks.slice(200, 215).map((t) => t.id) },
];
const state = { favorites: [2, 5, 9, 33, 70, 101], pinnedTracks: [4, 12, 44, 80, 130, 160, 190], recent: [10, 20, 30, 40, 50, 60, 70, 80] };

let cur: number | null = null, playing = false, pos = 0, dur = 0;
setInterval(() => {
  if (!playing) return;
  pos += 0.25;
  if (pos >= dur) { playing = false; emit("player://ended", cur); }
  emit("player://status", { id: cur, playing, position: pos, duration: dur });
}, 250);
const push = () => emit("player://status", { id: cur, playing, position: pos, duration: dur });

const hues = [12, 340, 280, 200, 160, 30, 50, 220, 300, 260];
let appIcon = "ocean";
export const mock = {
  cover(key: string) {
    const n = parseInt(key.slice(1)) || 0;
    const h1 = hues[n % hues.length], h2 = (h1 + 40 + n * 13) % 360;
    const svg = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='hsl(${h1},80%,62%)'/><stop offset='1' stop-color='hsl(${h2},70%,35%)'/></linearGradient></defs><rect width='100' height='100' fill='url(#g)'/><circle cx='${30 + (n * 17) % 50}' cy='${25 + (n * 29) % 50}' r='${18 + (n % 5) * 5}' fill='white' fill-opacity='.22'/></svg>`;
    return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
  },
  listen(e: string, cb: Cb) {
    if (!listeners.has(e)) listeners.set(e, new Set());
    listeners.get(e)!.add(cb);
    return Promise.resolve(() => listeners.get(e)!.delete(cb));
  },
  async invoke<T>(cmd: string, a: any = {}): Promise<T> {
    const r = (v: unknown) => v as T;
    switch (cmd) {
      case "get_tracks": return r([...tracks]);
      case "get_app_icon": return r(appIcon);
      case "check_update": return r((globalThis as any).__mockUpdate ?? null);
      case "install_update": return r(null);
      case "set_app_icon": appIcon = a.choice; return r(null);
      case "get_user_state": return r(structuredClone(state));
      case "get_playlists": return r(structuredClone(playlists));
      case "list_folders": return r([{ id: 1, path: "C:\\Users\\Moi\\Music", trackCount: tracks.length }]);
      case "toggle_favorite": { const i = state.favorites.indexOf(a.id); i >= 0 ? state.favorites.splice(i, 1) : state.favorites.unshift(a.id); return r(i < 0); }
      case "toggle_track_pin": { const i = state.pinnedTracks.indexOf(a.id); i >= 0 ? state.pinnedTracks.splice(i, 1) : state.pinnedTracks.push(a.id); return r(i < 0); }
      case "create_playlist": { const p = { id: Date.now(), name: a.name, createdAt: 0, pinned: false, sourceDir: null as string | null, trackIds: a.trackIds ?? [] }; playlists.push(p); return r(p.id); }
      case "import_folder_playlists": { const p = { id: Date.now(), name: "Music", createdAt: 0, pinned: false, sourceDir: a.paths[0], trackIds: tracks.slice(0, 25).map((t) => t.id) }; playlists.push(p); return r([p.id]); }
      case "log_listen": return r(a.listenId ?? Math.floor(Math.random() * 1e6));
      case "get_stats": {
        const now = Math.floor(Date.now() / 1000);
        const k = { week: 1, month: 4, year: 40, calendar: 36, all: 60 }[a.period as string] ?? 1;
        const rank = (arr: any[], f: (t: any, i: number) => any) => arr.slice(0, 10).map(f);
        const byArtist = [...new Set(tracks.map((t) => t.artist))];
        return r({
          period: a.period, computedAt: now - 3 * 3600, nextUpdate: now + 21 * 3600, from: now - k * 7 * 86400, to: now,
          minutes: 412 * k, prevMinutes: 360 * k, plays: 131 * k, tracks: Math.min(300, 64 * k), artists: 10, albums: Math.min(28, 9 * k),
          discoveries: 17 * k, activeDays: Math.min(6 * k, 300), bestStreak: Math.min(5 * k, 40), topHour: 22, topWeekday: 6, topGenre: "Pop",
          topTracks: rank(tracks.slice(5), (t, i) => ({ key: String(t.id), title: t.title, subtitle: t.artist, cover: t.cover, trackId: t.id, plays: (30 - i * 2) * k, minutes: (90 - i * 6) * k })),
          topArtists: rank(byArtist, (n, i) => ({ key: n, title: n, subtitle: `${20 - i} morceaux`, cover: tracks.find((t) => t.artist === n)!.cover, trackId: null, plays: (60 - i * 5) * k, minutes: (200 - i * 15) * k })),
          topAlbums: rank(tracks.filter((t) => t.trackNo === 1), (t, i) => ({ key: t.album, title: t.album, subtitle: t.artist, cover: t.cover, trackId: null, plays: (40 - i * 3) * k, minutes: (120 - i * 9) * k })),
          hours: Array.from({ length: 24 }, (_, h) => Math.max(0, Math.round((Math.sin((h - 15) / 3.5) + 1) * 30 * k + (h > 20 ? 40 * k : 0)))),
          trend: Array.from({ length: a.period === "week" ? 7 : a.period === "month" ? 30 : 12 }, (_, i) => ({ label: a.period === "week" || a.period === "month" ? `2026-11-${String(i + 1).padStart(2, "0")}` : `2026-${String(i + 1).padStart(2, "0")}`, minutes: Math.round(20 + 50 * Math.abs(Math.sin(i * 1.7)) * k) })),
        });
      }
      case "mb_search": {
        await new Promise((res) => setTimeout(res, 700));
        const base = a.kind === "release" ? a.album || a.free : a.title || a.free;
        return r([100, 92, 81, 64].map((score, i) => ({
          score, recordingId: a.kind === "release" ? null : `rec${i}`, title: a.kind === "release" ? null : base,
          artist: a.kind === "release" ? null : ["Nova Lane", "Nova Lane", "Various Artists", "Nova Lane & Kaito"][i],
          releaseId: `rel${i}`, releaseGroupId: `rg${i}`, album: i === 2 ? "Best of 2019" : `${a.album || base}${i === 1 ? " (Deluxe)" : ""}`,
          albumArtist: ["Nova Lane", "Nova Lane", "Various Artists", "Nova Lane"][i], year: 2017 + i, kind: i === 2 ? "Compilation" : "Album",
          country: ["FR", "XW", "US", "GB"][i], trackCount: 10 + i,
        })));
      }
      case "mb_release_tracks": return r(Array.from({ length: 12 }, (_, i) => ({ disc: 1, position: i + 1, title: `Vrai titre ${i + 1}`, artist: "Nova Lane" })));
      case "apply_fix": {
        for (const it of a.items) { const t = tracks.find((x) => x.id === it.trackId); if (t) { for (const [k, v] of Object.entries(it.fix)) if (v) (t as any)[k] = v; t.fixed = true; if (a.withCover) t.cover = "c5"; } }
        tracks.splice(0, tracks.length, ...tracks.map((t) => ({ ...t })));
        emit("library://changed", null); return r(null);
      }
      case "get_lyrics": {
        await new Promise((res) => setTimeout(res, 400));
        if (a.trackId % 5 === 0) return r({ synced: null, plain: null, instrumental: false, source: "LRCLIB" });
        const lines = ["Sous les néons la ville respire", "On roule sans savoir où aller", "Les phares dessinent nos souvenirs", "", "Et la nuit nous laisse oublier", "Oh oh, encore une fois", "Le monde tourne autour de toi", "Oh oh, encore une fois", "Je reste là, je reste là", "", "Les vitres ouvertes sur l'été", "Ta voix couvre le bruit des moteurs", "On a promis de tout garder", "Même les silences et les erreurs"];
        return r({ synced: lines.map((l, i) => `[${String(Math.floor((4 + i * 5) / 60)).padStart(2, "0")}:${String((4 + i * 5) % 60).padStart(2, "0")}.00]${l}`).join("\n"), plain: lines.join("\n"), instrumental: false, source: "LRCLIB" });
      }
      case "set_playlist_cover": { (playlists.find((p) => p.id === a.id) as any).cover = a.path ? "p" + (Date.now() % 97) : null; return r(null); }
      case "rename_playlist": { playlists.find((p) => p.id === a.id)!.name = a.name; return r(null); }
      case "delete_playlist": { playlists.splice(playlists.findIndex((p) => p.id === a.id), 1); return r(null); }
      case "set_playlist_tracks": { playlists.find((p) => p.id === a.id)!.trackIds = a.trackIds; return r(null); }
      case "toggle_playlist_pin": { const p = playlists.find((p) => p.id === a.id)!; p.pinned = !p.pinned; return r(p.pinned); }
      case "player_load": { cur = a.id; pos = a.start ?? 0; dur = tracks.find((t) => t.id === a.id)?.duration ?? 200; playing = a.autoplay; push(); return r(null); }
      case "player_play": playing = true; push(); return r(null);
      case "player_pause": playing = false; push(); return r(null);
      case "player_toggle": playing = !playing; push(); return r(null);
      case "player_seek": pos = a.position; push(); return r(null);
      default: return r(null);
    }
  },
};
