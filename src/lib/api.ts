// Bridge to the Rust backend. Outside Tauri (browser preview) it falls back to a mock.
import { invoke as tauriInvoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen as tauriListen, type UnlistenFn } from "@tauri-apps/api/event";
import { mock } from "./mock";
import { t } from "./i18n/index.svelte";

export interface Track {
  id: number;
  title: string;
  artist: string;
  album: string;
  albumArtist: string;
  trackNo: number | null;
  discNo: number | null;
  year: number | null;
  genre: string | null;
  duration: number;
  cover: string | null;
  addedAt: number;
  fixed?: boolean;
}

export interface Playlist {
  id: number;
  name: string;
  createdAt: number;
  pinned: boolean;
  sourceDir: string | null;
  cover?: string | null;
  trackIds: number[];
}

export interface Folder {
  id: number;
  path: string;
  trackCount: number;
}

export interface UserState {
  favorites: number[];
  pinnedTracks: number[];
  recent: number[];
}

export interface PlayerStatus {
  id: number | null;
  playing: boolean;
  position: number;
  duration: number;
}

export interface ScanProgress {
  running: boolean;
  done: number;
  total: number;
}

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  return isTauri ? tauriInvoke<T>(cmd, args) : mock.invoke<T>(cmd, args);
}

export function listen<T>(event: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  return isTauri ? tauriListen<T>(event, (e) => cb(e.payload)) : mock.listen(event, cb);
}

let coversDir = "";
export async function initCovers() {
  if (isTauri) coversDir = await invoke<string>("covers_dir");
}

const sep = () => (coversDir.includes("\\") ? "\\" : "/");
export function coverUrl(key: string | null | undefined): string | null {
  if (!key) return null;
  if (!isTauri) return mock.cover(key);
  return convertFileSrc(`${coversDir}${sep()}${key}.jpg`);
}

export async function pickFolders(): Promise<string[]> {
  if (!isTauri) return ["C:\\Users\\Moi\\Music"];
  const { open } = await import("@tauri-apps/plugin-dialog");
  const res = await open({ directory: true, multiple: true, title: t("dialog.pickFolders") });
  if (!res) return [];
  return Array.isArray(res) ? res : [res];
}

export async function pickImage(): Promise<string | null> {
  if (!isTauri) return "C:\\Users\\Moi\\Pictures\\photo.jpg";
  const { open } = await import("@tauri-apps/plugin-dialog");
  const res = await open({ multiple: false, title: t("dialog.pickPhoto"), filters: [{ name: t("dialog.images"), extensions: ["jpg", "jpeg", "png", "webp", "gif", "bmp"] }] });
  return typeof res === "string" ? res : null;
}

export async function windowAction(a: "minimize" | "toggleMaximize" | "toggleFullscreen" | "close") {
  if (!isTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const w = getCurrentWindow();
  if (a === "toggleFullscreen") await w.setFullscreen(!(await w.isFullscreen()));
  else await w[a]();
}

export async function isFullscreen(): Promise<boolean> {
  if (!isTauri) return false;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  return getCurrentWindow().isFullscreen();
}

/** Called when the window is resized (fullscreen, maximize...). Returns the unsubscribe function. */
export async function onWindowResized(cb: () => void): Promise<() => void> {
  if (!isTauri) return () => {};
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  return getCurrentWindow().onResized(cb);
}

export interface Ranked {
  key: string;
  title: string;
  subtitle: string;
  cover: string | null;
  trackId: number | null;
  plays: number;
  minutes: number;
}

export interface Stats {
  period: string;
  computedAt: number;
  nextUpdate: number;
  from: number;
  to: number;
  minutes: number;
  prevMinutes: number;
  plays: number;
  tracks: number;
  artists: number;
  albums: number;
  discoveries: number;
  activeDays: number;
  bestStreak: number;
  topHour: number | null;
  topWeekday: number | null;
  topGenre: string | null;
  topTracks: Ranked[];
  topArtists: Ranked[];
  topAlbums: Ranked[];
  hours: number[];
  trend: { label: string; minutes: number }[];
}

export interface Lyrics {
  synced: string | null;
  plain: string | null;
  instrumental: boolean;
  source: string;
}

export interface Candidate {
  score: number;
  recordingId: string | null;
  title: string | null;
  artist: string | null;
  releaseId: string;
  releaseGroupId: string | null;
  album: string;
  albumArtist: string;
  year: number | null;
  kind: string | null;
  country: string | null;
  trackCount: number | null;
}

export interface ReleaseTrack {
  disc: number;
  position: number;
  title: string;
  artist: string | null;
}

export interface Fix {
  title?: string;
  artist?: string;
  album?: string;
  albumArtist?: string;
  year?: number | null;
}

export const caaThumb = (c: Candidate) => `https://coverartarchive.org/release/${c.releaseId}/front-250`;
