<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { Search, X, Check, ArrowRight, RotateCcw, Image, Disc3, Music } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import { invoke, caaThumb, type Candidate, type ReleaseTrack, type Fix, type Track } from "../api";
  import { lib, ui } from "../store.svelte";
  import { t, tn, isUnknownArtist, isUnknownAlbum } from "../i18n/index.svelte";

  // Fix dialog: MusicBrainz search (like Lidarr) or manual entry.
  const f = $derived(ui.fixer);
  const tracks = $derived((f?.trackIds ?? []).map((id) => lib.byId.get(id)).filter(Boolean) as Track[]);
  const first = $derived(tracks[0]);
  const album = $derived(f?.mode === "album");
  const unknown = (s: string) => isUnknownArtist(s) || isUnknownAlbum(s);

  let tab = $state<"search" | "manual">("search");
  let qTitle = $state("");
  let qArtist = $state("");
  let qAlbum = $state("");
  let results = $state<Candidate[]>([]);
  let searching = $state(false);
  let error = $state("");
  let picked = $state<Candidate | null>(null);
  let useCover = $state(true);
  let retitle = $state(true);
  let applying = $state(false);
  let m = $state({ title: "", artist: "", album: "", albumArtist: "", year: "" });
  let broken = $state(new Set<string>());

  // Reset on every open and run a first search.
  let openedFor = "";
  $effect(() => {
    if (!f || !first) return;
    const key = f.mode + f.trackIds.join(",");
    if (key === openedFor) return;
    openedFor = key;
    tab = "search";
    qTitle = first.title;
    qArtist = unknown(first.albumArtist) ? "" : album ? first.albumArtist : first.artist;
    qAlbum = unknown(first.album) ? "" : first.album;
    m = { title: first.title, artist: first.artist, album: first.album, albumArtist: first.albumArtist, year: first.year ? String(first.year) : "" };
    results = [];
    picked = null;
    error = "";
    search();
  });

  async function search() {
    searching = true;
    error = "";
    picked = null;
    try {
      results = await invoke<Candidate[]>("mb_search", {
        kind: album ? "release" : "recording",
        title: qTitle, artist: qArtist, album: qAlbum, free: "",
      });
      if (results[0] && results[0].score >= 90) picked = results[0];
    } catch (e) {
      error = String(e);
      results = [];
    } finally {
      searching = false;
    }
  }

  function close() {
    ui.fixer = null;
    openedFor = "";
  }

  async function apply(items: { trackId: number; fix: Fix }[], c: Candidate | null) {
    applying = true;
    try {
      const warn = await invoke<string | null>("apply_fix", {
        items,
        releaseId: c?.releaseId ?? null,
        releaseGroupId: c?.releaseGroupId ?? null,
        withCover: !!c && useCover,
      });
      ui.toast(warn ? `${t("fix.doneWarn")} ${warn}` : tn("fix.done", items.length));
      close();
    } catch (e) {
      ui.toast(t("fix.failed", { error: String(e) }));
    } finally {
      applying = false;
    }
  }

  async function applyPicked() {
    const c = picked;
    if (!c) return;
    if (!album) {
      return apply([{ trackId: first.id, fix: { title: c.title ?? undefined, artist: c.artist ?? undefined, album: c.album, albumArtist: c.albumArtist, year: c.year } }], c);
    }
    let rel: ReleaseTrack[] = [];
    if (retitle) {
      applying = true;
      rel = await invoke<ReleaseTrack[]>("mb_release_tracks", { releaseId: c.releaseId }).catch(() => []);
    }
    const items = tracks.map((tr) => {
      const fix: Fix = { album: c.album, albumArtist: c.albumArtist, year: c.year };
      const r = tr.trackNo ? rel.find((x) => x.position === tr.trackNo && x.disc === (tr.discNo ?? 1)) ?? rel.find((x) => x.position === tr.trackNo) : undefined;
      if (r) {
        fix.title = r.title;
        if (r.artist) fix.artist = r.artist;
      } else if (unknown(tr.artist) || tr.artist === tr.albumArtist) {
        fix.artist = c.albumArtist;
      }
      return { trackId: tr.id, fix };
    });
    await apply(items, c);
  }

  function applyManual() {
    const year = parseInt(m.year) || null;
    const items = tracks.map((tr) => ({
      trackId: tr.id,
      fix: album
        ? { album: m.album, albumArtist: m.albumArtist, year, artist: unknown(tr.artist) || tr.artist === tr.albumArtist ? m.albumArtist : undefined }
        : { title: m.title, artist: m.artist, album: m.album, albumArtist: m.albumArtist, year },
    }));
    apply(items, null);
  }

  async function reset() {
    await invoke("reset_fix", { trackIds: tracks.map((tr) => tr.id) });
    ui.toast(t("fix.resetDone"));
    close();
  }

  const preview = $derived.by(() => {
    if (!picked || !first) return [];
    const rows: [string, string, string][] = [];
    if (!album && picked.title) rows.push([t("sort.title"), first.title, picked.title]);
    if (!album && picked.artist) rows.push([t("sort.artist"), first.artist, picked.artist]);
    rows.push([t("sort.album"), first.album, picked.album]);
    rows.push([t("fix.albumArtist"), first.albumArtist, picked.albumArtist]);
    rows.push([t("sort.year"), first.year ? String(first.year) : "—", picked.year ? String(picked.year) : "—"]);
    return rows;
  });
</script>

{#if f && first}
  <div class="veil" transition:fade={{ duration: 150 }} onpointerdown={(e) => e.target === e.currentTarget && close()} role="presentation">
    <div class="dlg glass glass-edge" transition:scale={{ start: 0.95, duration: 240 }} role="dialog" aria-label={t("fix.title")}>
      <header>
        <Cover cover={first.cover} size="56px" radius="10px" />
        <div class="cur">
          <span class="kicker">{album ? `${t("album.fix")} · ${tn("count.tracks", tracks.length)}` : t("fix.track")}</span>
          <div class="ct ellipsis">{album ? first.album : first.title}</div>
          <div class="cs ellipsis">{album ? first.albumArtist : `${first.artist} · ${first.album}`}</div>
        </div>
        <button class="icon-btn" aria-label={t("action.close")} onclick={close}><X size={17} /></button>
      </header>

      <div class="seg">
        <button class:on={tab === "search"} onclick={() => (tab = "search")}><Search size={14} /> {t("fix.searchMb")}</button>
        <button class:on={tab === "manual"} onclick={() => (tab = "manual")}>{t("fix.manual")}</button>
      </div>

      {#if tab === "search"}
        <form class="q" onsubmit={(e) => { e.preventDefault(); search(); }}>
          {#if album}
            <input bind:value={qAlbum} placeholder={t("sort.album")} />
          {:else}
            <input bind:value={qTitle} placeholder={t("sort.title")} />
          {/if}
          <input bind:value={qArtist} placeholder={t("fix.artistOptional")} />
          <button class="pill-btn primary" type="submit" disabled={searching}><Search size={15} /> {t("shortcut.search")}</button>
        </form>

        <div class="body">
          <div class="results">
            {#if searching}
              {#each Array(4) as _}<div class="res skel"></div>{/each}
            {:else if error}
              <p class="msg">{error}</p>
            {:else if !results.length}
              <p class="msg">{t("fix.noResults")}</p>
            {:else}
              {#each results as c (c.releaseId + (c.recordingId ?? ""))}
                <button class="res" class:on={picked === c} onclick={() => (picked = c)}>
                  <span class="thumb">
                    {#if !broken.has(c.releaseId)}
                      <img src={caaThumb(c)} alt="" loading="lazy" onerror={() => (broken = new Set(broken).add(c.releaseId))} />
                    {/if}
                    <Disc3 size={18} />
                  </span>
                  <span class="rm">
                    <span class="rt ellipsis">{album ? c.album : c.title}</span>
                    <span class="rs ellipsis">{album ? c.albumArtist : `${c.artist} · ${c.album}`}</span>
                    <span class="rx">{[c.year, c.kind, c.country, c.trackCount ? tn("fix.trackCount", c.trackCount) : null].filter(Boolean).join(" · ")}</span>
                  </span>
                  <span class="score" class:good={c.score >= 90} dir="ltr">{c.score}%</span>
                </button>
              {/each}
            {/if}
          </div>

          <div class="preview">
            {#if picked}
              <span class="kicker">{t("fix.preview")}</span>
              <div class="pv-art">
                <Cover cover={first.cover} size="64px" radius="10px" />
                <ArrowRight size={18} class="flip-rtl" />
                <span class="thumb big">
                  {#if useCover && !broken.has(picked.releaseId)}<img src={caaThumb(picked)} alt="" />{:else}<Cover cover={first.cover} size="64px" radius="10px" />{/if}
                </span>
              </div>
              <table>
                <tbody>
                  {#each preview as [label, before, after]}
                    <tr class:same={before === after}>
                      <th>{label}</th>
                      <td class="b ellipsis">{before}</td>
                      <td class="a ellipsis">{after}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
              <label class="opt"><input type="checkbox" bind:checked={useCover} /><Image size={14} /> {t("fix.useCover")}</label>
              {#if album}
                <label class="opt"><input type="checkbox" bind:checked={retitle} /><Music size={14} /> {t("fix.retitle")}</label>
              {/if}
              <button class="pill-btn primary apply" disabled={applying} onclick={applyPicked}>
                <Check size={15} /> {applying ? t("fix.applying") : album ? tn("fix.applyTo", tracks.length) : t("action.apply")}
              </button>
            {:else}
              <p class="msg">{t("fix.pickHint")}</p>
            {/if}
          </div>
        </div>
      {:else}
        <form class="manual" onsubmit={(e) => { e.preventDefault(); applyManual(); }}>
          {#if !album}
            <label>{t("sort.title")}<input bind:value={m.title} /></label>
            <label>{t("sort.artist")}<input bind:value={m.artist} /></label>
          {/if}
          <label>{t("sort.album")}<input bind:value={m.album} /></label>
          <label>{t("fix.albumArtist")}<input bind:value={m.albumArtist} /></label>
          <label class="short">{t("sort.year")}<input bind:value={m.year} inputmode="numeric" /></label>
          <div class="mf"><button class="pill-btn primary" type="submit" disabled={applying}><Check size={15} /> {t("action.save")}</button></div>
        </form>
      {/if}

      <footer>
        <span class="note">{t("fix.note")}</span>
        {#if tracks.some((tr) => tr.fixed)}
          <button class="link" onclick={reset}><RotateCcw size={13} /> {t("fix.reset")}</button>
        {/if}
      </footer>
    </div>
  </div>
{/if}

<style>
  .veil { position: fixed; inset: 0; z-index: 90; background: rgba(0,0,0,.4); display: grid; place-items: center; padding: 24px; }
  .dlg { width: min(860px, 100%); max-height: 100%; display: flex; flex-direction: column; border-radius: 28px; background: rgba(48,48,60,.82); padding: 20px 22px 14px; }
  header { display: flex; align-items: center; gap: 14px; }
  .cur { flex: 1; min-width: 0; }
  .kicker { font-size: 11px; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; color: var(--text-2); }
  .ct { font-size: 19px; font-weight: 700; margin-top: 2px; }
  .cs { color: var(--text-2); font-size: 13px; }

  .seg { display: inline-flex; align-self: flex-start; gap: 2px; padding: 4px; border-radius: 999px; background: rgba(0,0,0,.22); margin: 16px 0 12px; }
  .seg button { display: inline-flex; align-items: center; gap: 6px; height: 30px; padding: 0 14px; border-radius: 999px; font-size: 13px; color: var(--text-2); transition: background .2s; }
  .seg button.on { background: rgba(255,255,255,.2); color: var(--text); }

  input:not([type]), .q input, .manual input { height: 38px; padding: 0 14px; border-radius: 12px; border: 0; outline: 0; background: rgba(0,0,0,.25); box-shadow: inset 0 1px 2px rgba(0,0,0,.3); min-width: 0; }
  input:focus { box-shadow: inset 0 1px 2px rgba(0,0,0,.3), 0 0 0 2px rgba(255,255,255,.22); }
  .q { display: flex; gap: 8px; }
  .q input { flex: 1; }
  .body { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); gap: 16px; margin-top: 12px; min-height: 0; flex: 1; }
  .results { overflow-y: auto; max-height: 380px; display: flex; flex-direction: column; gap: 4px; padding-inline-end: 4px; }
  .res { display: grid; grid-template-columns: 48px minmax(0, 1fr) auto; gap: 12px; align-items: center; padding: 7px; border-radius: 14px; text-align: start; transition: background .15s; border: 1px solid transparent; min-height: 62px; }
  .res:hover { background: var(--glass-hover); }
  .res.on { background: rgba(255,255,255,.14); border-color: rgba(255,255,255,.2); }
  .res.skel { background: rgba(255,255,255,.06); animation: pulse 1.2s ease-in-out infinite alternate; }
  @keyframes pulse { to { opacity: .4; } }
  .thumb { position: relative; width: 48px; height: 48px; border-radius: 9px; overflow: hidden; display: grid; place-items: center; background: rgba(255,255,255,.08); color: var(--text-3); }
  .thumb img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; z-index: 1; }
  .thumb.big { width: 64px; height: 64px; border-radius: 10px; }
  .rm { display: flex; flex-direction: column; min-width: 0; }
  .rt { font-weight: 600; font-size: 13px; }
  .rs { font-size: 12px; color: var(--text-2); }
  .rx { font-size: 11px; color: var(--text-3); margin-top: 2px; }
  .score { font-size: 12px; font-weight: 700; padding: 3px 8px; border-radius: 999px; background: rgba(255,255,255,.1); color: var(--text-2); }
  .score.good { background: rgba(60,220,140,.22); color: #b9f5d4; }

  .preview { padding: 16px; border-radius: 18px; background: rgba(0,0,0,.18); display: flex; flex-direction: column; gap: 12px; align-self: start; }
  .pv-art { display: flex; align-items: center; gap: 14px; color: var(--text-2); }
  table { width: 100%; border-collapse: collapse; table-layout: fixed; font-size: 12px; }
  th { text-align: start; color: var(--text-3); font-weight: 500; width: 34%; padding: 4px 0; }
  td { padding: 4px 6px; }
  td.b { color: var(--text-3); text-decoration: line-through; }
  td.a { color: #b9f5d4; font-weight: 600; }
  tr.same td.b { text-decoration: none; }
  tr.same td.a { color: var(--text-2); font-weight: 400; }
  .opt { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--text-2); cursor: pointer; }
  .opt input { accent-color: var(--accent); }
  .apply { align-self: flex-start; }
  .msg { color: var(--text-3); font-size: 13px; margin: 8px 4px; line-height: 1.5; }

  .manual { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .manual label { display: flex; flex-direction: column; gap: 6px; font-size: 12px; color: var(--text-2); }
  .manual .short { max-width: 160px; }
  .mf { grid-column: 1 / -1; }
  footer { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-top: 14px; padding-top: 12px; border-top: 1px solid var(--stroke-soft); }
  .note { font-size: 12px; color: var(--text-3); }
  .link { display: inline-flex; align-items: center; gap: 6px; font-size: 12px; color: var(--text-2); }
  .link:hover { color: var(--text); text-decoration: underline; }
  button:disabled { opacity: .5; pointer-events: none; }
</style>
