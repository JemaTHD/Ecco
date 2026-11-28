import type { AppIcon } from "./appicons";
import { audio } from "./audio.svelte";
import { SvelteSet } from "svelte/reactivity";
import { pickImage,
  invoke, listen, initCovers, pickFolders,
  type Track, type Playlist, type Folder, type UserState, type PlayerStatus, type ScanProgress,
} from "./api";
import { t, tn, compare, i18n, isUnknownArtist, isUnknownAlbum, shown } from "./i18n/index.svelte";

export interface Album {
  key: string;
  title: string;
  artist: string;
  year: number | null;
  cover: string | null;
  trackIds: number[];
  addedAt: number;
}

export interface Artist {
  name: string;
  cover: string | null;
  albumKeys: string[];
  trackIds: number[];
}

export type View =
  | { name: "home" | "songs" | "albums" | "artists" | "favorites" | "recent" | "folders" | "search" | "stats" | "review" }
  | { name: "album"; id: string }
  | { name: "artist"; id: string }
  | { name: "playlist"; id: number }
  | { name: "settings"; section?: string };

export const albumKey = (t: Track) => `${t.albumArtist.toLowerCase()}\u0000${t.album.toLowerCase()}`;

// ------------------------------------------------------------------ Library

class Library {
  tracks = $state.raw<Track[]>([]);
  playlists = $state<Playlist[]>([]);
  folders = $state<Folder[]>([]);
  favorites = new SvelteSet<number>();
  pinned = new SvelteSet<number>();
  recent = $state<number[]>([]);
  scan = $state<ScanProgress>({ running: false, done: 0, total: 0 });
  loaded = $state(false);

  byId = $derived(new Map(this.tracks.map((t) => [t.id, t])));

  albums = $derived.by(() => {
    const m = new Map<string, Album>();
    for (const t of this.tracks) {
      const k = albumKey(t);
      let a = m.get(k);
      if (!a) {
        a = { key: k, title: t.album, artist: t.albumArtist, year: t.year, cover: t.cover, trackIds: [], addedAt: t.addedAt };
        m.set(k, a);
      }
      a.trackIds.push(t.id);
      if (!a.cover && t.cover) a.cover = t.cover;
      if (t.addedAt > a.addedAt) a.addedAt = t.addedAt;
    }
    return [...m.values()].sort((a, b) => compare(a.title, b.title));
  });
  albumsByKey = $derived(new Map(this.albums.map((a) => [a.key, a])));

  artists = $derived.by(() => {
    const m = new Map<string, Artist>();
    for (const a of this.albums) {
      let ar = m.get(a.artist.toLowerCase());
      if (!ar) {
        ar = { name: a.artist, cover: a.cover, albumKeys: [], trackIds: [] };
        m.set(a.artist.toLowerCase(), ar);
      }
      ar.albumKeys.push(a.key);
      ar.trackIds.push(...a.trackIds);
      if (!ar.cover) ar.cover = a.cover;
    }
    return [...m.values()].sort((a, b) => compare(a.name, b.name));
  });

  doubtReasons(a: Album): string[] {
    const r: string[] = [];
    if (isUnknownArtist(a.artist) || a.trackIds.some((id) => isUnknownArtist(this.byId.get(id)?.artist))) r.push(t("doubt.artist"));
    if (isUnknownAlbum(a.title)) r.push(t("doubt.album"));
    if (!a.cover) r.push(t("doubt.cover"));
    return r;
  }
  doubtful = $derived(this.albums.filter((a) => this.doubtReasons(a).length > 0));

  recentlyAdded = $derived([...this.albums].sort((a, b) => b.addedAt - a.addedAt));

  async load() {
    await initCovers();
    await Promise.all([this.loadTracks(), this.loadUser(), this.loadPlaylists(), this.loadFolders()]);
    this.loaded = true;
    listen<ScanProgress>("library://scan", (p) => (this.scan = p));
    listen("library://changed", () => {
      this.loadTracks();
      this.loadFolders();
      this.loadPlaylists();
    });
  }
  async loadTracks() {
    // Unknown tags arrive as French placeholders: show them in the current language.
    this.tracks = (await invoke<Track[]>("get_tracks")).map((tr) => {
      tr.artist = shown(tr.artist);
      tr.albumArtist = shown(tr.albumArtist);
      tr.album = shown(tr.album);
      return tr;
    });
  }
  async loadUser() {
    const u = await invoke<UserState>("get_user_state");
    this.favorites.clear();
    u.favorites.forEach((id) => this.favorites.add(id));
    this.pinned.clear();
    u.pinnedTracks.forEach((id) => this.pinned.add(id));
    this.recent = u.recent;
  }
  async loadPlaylists() {
    this.playlists = await invoke<Playlist[]>("get_playlists");
  }
  async loadFolders() {
    this.folders = await invoke<Folder[]>("list_folders");
  }

  async addFolders() {
    const paths = await pickFolders();
    if (!paths.length) return;
    await invoke("add_folders", { paths });
    this.scan = { running: true, done: 0, total: 0 };
    await this.loadFolders();
    ui.toast(tn("toast.foldersAdded", paths.length));
  }
  async removeFolder(id: number) {
    await invoke("remove_folder", { id });
    await this.loadFolders();
  }
  rescan() {
    invoke("rescan");
  }

  async toggleFavorite(id: number) {
    const on = await invoke<boolean>("toggle_favorite", { id });
    on ? this.favorites.add(id) : this.favorites.delete(id);
  }
  async togglePin(id: number) {
    const on = await invoke<boolean>("toggle_track_pin", { id });
    on ? this.pinned.add(id) : this.pinned.delete(id);
    ui.toast(on ? t("toast.trackPinned") : t("toast.trackUnpinned"));
  }

  playlist(id: number) {
    return this.playlists.find((p) => p.id === id);
  }
  async createPlaylist(trackIds: number[] = []) {
    const name = await ui.prompt(t("playlist.new"), t("playlist.defaultName"));
    if (!name) return;
    const id = await invoke<number>("create_playlist", { name, trackIds });
    await this.loadPlaylists();
    ui.go({ name: "playlist", id });
  }
  /** Picks one or more folders and creates a playlist for each (subfolders included). */
  async importFolderPlaylists() {
    const paths = await pickFolders();
    if (!paths.length) return;
    const ids = await invoke<number[]>("import_folder_playlists", { paths });
    this.scan = { running: true, done: 0, total: 0 };
    await Promise.all([this.loadPlaylists(), this.loadFolders()]);
    ui.toast(tn("toast.playlistsCreated", ids.length));
    if (ids.length) ui.go({ name: "playlist", id: ids[0] });
  }
  async changePlaylistPhoto(id: number) {
    const path = await pickImage();
    if (!path) return;
    try {
      await invoke("set_playlist_cover", { id, path });
      await this.loadPlaylists();
      ui.toast(t("toast.playlistPhoto"));
    } catch (e) {
      ui.toast(String(e));
    }
  }
  async resetPlaylistPhoto(id: number) {
    await invoke("set_playlist_cover", { id, path: null });
    await this.loadPlaylists();
    ui.toast(t("toast.mosaicRestored"));
  }
  async renamePlaylist(id: number) {
    const p = this.playlist(id);
    const name = await ui.prompt(t("playlist.rename"), p?.name ?? "");
    if (!name) return;
    await invoke("rename_playlist", { id, name });
    await this.loadPlaylists();
  }
  async deletePlaylist(id: number) {
    const p = this.playlist(id);
    if (!(await ui.confirm(t("playlist.deleteConfirm", { name: p?.name ?? "" }), t("playlist.deleteHint")))) return;
    await invoke("delete_playlist", { id });
    if (ui.view.name === "playlist" && ui.view.id === id) ui.go({ name: "home" });
    await this.loadPlaylists();
  }
  async setPlaylistTracks(id: number, trackIds: number[]) {
    const p = this.playlist(id);
    if (p) p.trackIds = trackIds;
    await invoke("set_playlist_tracks", { id, trackIds });
  }
  async addToPlaylist(id: number, ids: number[]) {
    const p = this.playlist(id);
    if (!p) return;
    const fresh = ids.filter((t) => !p.trackIds.includes(t));
    await this.setPlaylistTracks(id, [...p.trackIds, ...fresh]);
    ui.toast(fresh.length ? t("toast.addedTo", { name: p.name }) : t("toast.alreadyIn", { name: p.name }));
  }
  async togglePlaylistPin(id: number) {
    const on = await invoke<boolean>("toggle_playlist_pin", { id });
    await this.loadPlaylists();
    ui.toast(on ? t("toast.playlistPinned") : t("toast.playlistUnpinned"));
  }
  playlistCovers(p: Playlist): (string | null)[] {
    if (p.cover) return [p.cover];
    const seen = new Set<string>();
    const out: (string | null)[] = [];
    for (const id of p.trackIds) {
      const c = this.byId.get(id)?.cover;
      if (c && !seen.has(c)) {
        seen.add(c);
        out.push(c);
        if (out.length === 4) break;
      }
    }
    return out;
  }
}

// ------------------------------------------------------------------ Playback

type Repeat = "off" | "all" | "one";
const PREFS = "ecco.player";
const OLD_PREFS = "sonora.player";

class Player {
  queue = $state<number[]>([]);
  index = $state(-1);
  playing = $state(false);
  position = $state(0);
  duration = $state(0);
  volume = $state(0.8);
  muted = $state(false);
  shuffle = $state(false);
  repeat = $state<Repeat>("off");
  private ordered: number[] = [];

  currentId = $derived(this.index >= 0 ? this.queue[this.index] ?? null : null);
  current = $derived(this.currentId != null ? lib.byId.get(this.currentId) ?? null : null);
  upNext = $derived(this.queue.slice(this.index + 1));
  /** What plays when the current track ends, handed to the engine ahead of time for gapless playback. */
  following = $derived.by(() => {
    if (this.currentId == null || !audio.gapless) return null;
    if (this.repeat === "one") return this.currentId;
    if (this.index < this.queue.length - 1) return this.queue[this.index + 1];
    return this.repeat === "all" ? this.queue[0] : null;
  });

  init() {
    try {
      const p = JSON.parse(localStorage.getItem(PREFS) ?? localStorage.getItem(OLD_PREFS) ?? "{}");
      if (typeof p.volume === "number") this.volume = p.volume;
      if (p.repeat) this.repeat = p.repeat;
      if (p.shuffle) this.shuffle = p.shuffle;
      if (Array.isArray(p.queue) && p.queue.length) {
        this.queue = p.queue.filter((id: number) => lib.byId.has(id));
        this.ordered = [...this.queue];
        this.index = Math.min(p.index ?? 0, this.queue.length - 1);
        if (this.currentId != null) {
          this.position = p.position ?? 0;
          this.duration = this.current?.duration ?? 0;
          invoke("player_load", { id: this.currentId, autoplay: false, start: this.position, next: this.following });
        }
      }
    } catch {}
    invoke("player_volume", { volume: this.volume });
    audio.init();
    let sentNext: number | null | undefined;
    $effect.root(() => {
      $effect(() => {
        const next = this.following;
        if (next !== sentNext) invoke("player_set_next", { id: (sentNext = next) });
      });
    });
    listen<PlayerStatus>("player://status", (s) => {
      listens.onStatus(s);
      this.playing = s.playing;
      this.position = s.position;
      if (s.duration > 0) this.duration = s.duration;
    });
    listen<number>("player://ended", () => this.onEnded());
    listen<number>("player://advanced", (id) => this.onAdvanced(id));
    listen<string>("player://error", (m) => ui.toast(m));
    setInterval(() => this.save(), 5000);
    window.addEventListener("beforeunload", () => { this.save(); listens.flush(); });
  }

  private save() {
    try {
      localStorage.setItem(PREFS, JSON.stringify({
        volume: this.volume, repeat: this.repeat, shuffle: this.shuffle,
        queue: this.queue.slice(0, 2000), index: this.index, position: this.position,
      }));
    } catch {}
  }

  private load(autoplay = true) {
    const id = this.currentId;
    if (id == null) return;
    this.position = 0;
    this.duration = lib.byId.get(id)?.duration ?? 0;
    this.playing = autoplay;
    listens.start(id);
    invoke("player_load", { id, autoplay, next: this.following });
    if (autoplay) this.countPlay(id);
  }
  private countPlay(id: number) {
    invoke("record_play", { id });
    lib.recent = [id, ...lib.recent.filter((r) => r !== id)].slice(0, 50);
  }
  /** The engine already started the next track on its own; catch the queue up with it. */
  private onAdvanced(id: number) {
    if (this.currentId !== id || this.repeat !== "one") {
      const after = this.index + 1;
      if (this.queue[after] === id) this.index = after;
      else if (this.queue[0] === id) this.index = 0;
      else {
        const i = this.queue.indexOf(id);
        if (i < 0) return;
        this.index = i;
      }
    }
    this.position = 0;
    this.duration = lib.byId.get(id)?.duration ?? 0;
    this.playing = true;
    listens.start(id);
    this.countPlay(id);
  }

  /** Plays a list starting at an index (honors shuffle). */
  playList(ids: number[], start = 0) {
    if (!ids.length) return;
    this.ordered = [...ids];
    if (this.shuffle) {
      const first = ids[start];
      const rest = shuffled(ids.filter((_, i) => i !== start));
      this.queue = [first, ...rest];
      this.index = 0;
    } else {
      this.queue = [...ids];
      this.index = start;
    }
    this.load();
  }
  shufflePlay(ids: number[]) {
    this.shuffle = true;
    this.playList(ids, Math.floor(Math.random() * ids.length));
  }
  toggle() {
    if (this.currentId == null) {
      if (lib.tracks.length) this.playList(lib.tracks.map((t) => t.id));
      return;
    }
    this.playing = !this.playing;
    invoke(this.playing ? "player_play" : "player_pause");
  }
  next(auto = false) {
    if (!this.queue.length) return;
    if (this.index < this.queue.length - 1) this.index++;
    else if (this.repeat === "all" || !auto) this.index = 0;
    else {
      this.playing = false;
      return;
    }
    this.load();
  }
  prev() {
    if (this.position > 3 || this.index <= 0) {
      this.seek(0);
      return;
    }
    this.index--;
    this.load();
  }
  private onEnded() {
    if (this.repeat === "one") this.load();
    else this.next(true);
  }
  seek(t: number) {
    this.position = t;
    invoke("player_seek", { position: t });
  }
  setVolume(v: number) {
    this.volume = Math.max(0, Math.min(1, v));
    this.muted = false;
    invoke("player_volume", { volume: this.volume });
  }
  toggleMute() {
    this.muted = !this.muted;
    invoke("player_volume", { volume: this.muted ? 0 : this.volume });
  }
  toggleShuffle() {
    this.shuffle = !this.shuffle;
    if (this.currentId == null) return;
    const cur = this.currentId;
    if (this.shuffle) {
      this.ordered = [...this.queue];
      this.queue = [cur, ...shuffled(this.queue.filter((_, i) => i !== this.index))];
      this.index = 0;
    } else if (this.ordered.length) {
      this.queue = [...this.ordered];
      this.index = Math.max(0, this.queue.indexOf(cur));
    }
  }
  cycleRepeat() {
    this.repeat = this.repeat === "off" ? "all" : this.repeat === "all" ? "one" : "off";
  }
  playNext(ids: number[]) {
    if (this.currentId == null) return this.playList(ids);
    this.queue.splice(this.index + 1, 0, ...ids);
    ui.toast(t("toast.playNext"));
  }
  addToQueue(ids: number[]) {
    if (this.currentId == null) return this.playList(ids);
    this.queue.push(...ids);
    ui.toast(tn("toast.queued", ids.length));
  }
  jump(i: number) {
    this.index = i;
    this.load();
  }
  removeAt(i: number) {
    if (i === this.index) return;
    this.queue.splice(i, 1);
    if (i < this.index) this.index--;
  }
}

// Tracks the time actually listened (pauses and seeks excluded) for the stats.
interface Listen { track: number; startedAt: number; seconds: number; flushed: number; lastPos: number; id: number | null }
class ListenTracker {
  private cur: Listen | null = null;
  private pending: Promise<unknown> = Promise.resolve();

  start(track: number, pos = 0) {
    this.flush();
    this.cur = { track, startedAt: Math.floor(Date.now() / 1000), seconds: 0, flushed: 0, lastPos: pos, id: null };
  }
  onStatus(s: PlayerStatus) {
    if (s.id == null) return;
    if (s.id !== this.cur?.track) return this.start(s.id, s.position);
    const l = this.cur;
    const delta = s.position - l.lastPos;
    l.lastPos = s.position;
    if (s.playing && delta > 0 && delta <= 1.5) l.seconds += delta;
    if (l.seconds - l.flushed >= 15) this.flush();
  }
  flush() {
    const l = this.cur;
    if (!l || l.seconds < 5 || l.seconds === l.flushed) return;
    l.flushed = l.seconds;
    const seconds = Math.round(l.seconds * 10) / 10;
    // Chained so updates for the same listen reuse its id.
    this.pending = this.pending.then(async () => {
      l.id = await invoke<number>("log_listen", { listenId: l.id, trackId: l.track, startedAt: l.startedAt, seconds }).catch(() => l.id);
    });
  }
}
const listens = new ListenTracker();

function shuffled<T>(a: T[]): T[] {
  const r = [...a];
  for (let i = r.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [r[i], r[j]] = [r[j], r[i]];
  }
  return r;
}

// ------------------------------------------------------------------ UI

export interface MenuItem {
  label?: string;
  icon?: string;
  action?: () => void;
  danger?: boolean;
  submenu?: MenuItem[];
  separator?: boolean;
}

interface Dialog {
  kind: "prompt" | "confirm";
  title: string;
  text?: string;
  okLabel?: string;
  value: string;
  resolve: (v: string | null) => void;
}

class UI {
  view = $state<View>({ name: "home" });
  private history: View[] = [];
  canBack = $state(false);
  search = $state("");
  queueOpen = $state(false);
  lyricsOpen = $state(false);
  flowOpen = $state(false);
  appIcon = $state<AppIcon>("ocean");
  menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  dialog = $state<Dialog | null>(null);
  toasts = $state<{ id: number; text: string }[]>([]);
  fixer = $state<{ mode: "track" | "album"; trackIds: number[] } | null>(null);

  go(v: View) {
    if (JSON.stringify(v) === JSON.stringify(this.view)) return;
    this.history.push(this.view);
    if (this.history.length > 50) this.history.shift();
    this.view = v;
    this.canBack = true;
    this.lyricsOpen = false;
    this.flowOpen = false;
    if (v.name !== "search") this.search = "";
  }
  back() {
    const v = this.history.pop();
    if (v) this.view = v;
    this.canBack = this.history.length > 0;
  }
  openMenu(e: MouseEvent, items: MenuItem[]) {
    e.preventDefault();
    e.stopPropagation();
    this.menu = { x: e.clientX, y: e.clientY, items };
  }
  toast(text: string) {
    const id = Math.random();
    this.toasts = [...this.toasts, { id, text }];
    setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== id)), 2600);
  }
  prompt(title: string, value = ""): Promise<string | null> {
    return new Promise((resolve) => (this.dialog = { kind: "prompt", title, value, resolve }));
  }
  async confirm(title: string, text = "", okLabel?: string): Promise<boolean> {
    const r = await new Promise<string | null>((resolve) => (this.dialog = { kind: "confirm", title, text, okLabel, value: "", resolve }));
    return r !== null;
  }
}

export const lib = new Library();
export const player = new Player();
export const ui = new UI();

// ------------------------------------------------------------------ Shared context menus

export function trackMenu(ids: number[], opts: { playlistId?: number; onRemove?: () => void } = {}): MenuItem[] {
  const one = ids.length === 1 ? lib.byId.get(ids[0]) : null;
  const items: MenuItem[] = [
    { label: t("menu.play"), icon: "play", action: () => player.playList(ids) },
    { label: t("menu.playNext"), icon: "next", action: () => player.playNext(ids) },
    { label: t("menu.addToQueue"), icon: "queue", action: () => player.addToQueue(ids) },
    { separator: true },
    {
      label: t("menu.addToPlaylist"),
      icon: "plus",
      submenu: [
        { label: t("menu.newPlaylist"), icon: "plus", action: () => lib.createPlaylist(ids) },
        ...(lib.playlists.length ? [{ separator: true }] : []),
        ...lib.playlists.map((p) => ({ label: p.name, icon: "list", action: () => lib.addToPlaylist(p.id, ids) })),
      ],
    },
  ];
  if (one) {
    items.push(
      { label: lib.favorites.has(one.id) ? t("menu.unfavorite") : t("menu.favorite"), icon: "heart", action: () => lib.toggleFavorite(one.id) },
      { label: lib.pinned.has(one.id) ? t("menu.unpin") : t("menu.pin"), icon: "pin", action: () => lib.togglePin(one.id) },
      { separator: true },
      { label: t("menu.fixInfo"), icon: "pencil", action: () => (ui.fixer = { mode: "track", trackIds: [one.id] }) },
      { label: t("menu.goToAlbum"), icon: "album", action: () => ui.go({ name: "album", id: albumKey(one) }) },
      { label: t("menu.goToArtist"), icon: "artist", action: () => ui.go({ name: "artist", id: one.albumArtist.toLowerCase() }) },
    );
  }
  if (opts.onRemove) items.push({ separator: true }, { label: t("menu.removeFromPlaylist"), icon: "trash", danger: true, action: opts.onRemove });
  return items;
}

export async function boot() {
  await lib.load();
  player.init();
}

export function fmtTime(s: number) {
  if (!isFinite(s) || s < 0) s = 0;
  const m = Math.floor(s / 60);
  const sec = Math.floor(s % 60);
  if (m >= 60) return `${Math.floor(m / 60)}:${String(m % 60).padStart(2, "0")}:${String(sec).padStart(2, "0")}`;
  return `${m}:${String(sec).padStart(2, "0")}`;
}

export function fmtTotal(ids: number[]) {
  const s = ids.reduce((acc, id) => acc + (lib.byId.get(id)?.duration ?? 0), 0);
  const h = Math.floor(s / 3600);
  const m = Math.round((s % 3600) / 60);
  return h ? t("time.hoursMinutes", { h, m }) : t("time.minutes", { m });
}
