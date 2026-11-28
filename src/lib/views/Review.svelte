<script lang="ts">
  import { Wand2, Check, Pencil, Search } from "@lucide/svelte";
  import Header from "../components/Header.svelte";
  import Cover from "../components/Cover.svelte";
  import { invoke, caaThumb, type Candidate, type ReleaseTrack, type Fix } from "../api";
  import { lib, ui, type Album } from "../store.svelte";
  import { t, tn, isUnknownArtist } from "../i18n/index.svelte";

  // Suspicious albums: unknown artist, unknown album or no cover.
  const SAFE = 95;
  let sugg = $state<Record<string, Candidate | null | "loading" | "error">>({});
  let running = $state(false);
  let stop = false;
  $effect(() => () => (stop = true));

  const reasons = (a: Album) => lib.doubtReasons(a);

  async function suggest(a: Album) {
    sugg[a.key] = "loading";
    try {
      const unknownArtist = isUnknownArtist(a.artist);
      const res = await invoke<Candidate[]>("mb_search", { kind: "release", title: "", artist: unknownArtist ? "" : a.artist, album: a.title, free: "" });
      sugg[a.key] = res[0] ?? null;
    } catch {
      sugg[a.key] = "error";
    }
  }
  async function analyseAll() {
    running = true;
    stop = false;
    for (const a of lib.doubtful) {
      if (stop) break;
      if (!(a.key in sugg) || sugg[a.key] === "error") await suggest(a);
    }
    running = false;
  }
  async function apply(a: Album, c: Candidate) {
    const rel = await invoke<ReleaseTrack[]>("mb_release_tracks", { releaseId: c.releaseId }).catch(() => [] as ReleaseTrack[]);
    const items = a.trackIds.map((id) => {
      const tr = lib.byId.get(id)!;
      const fix: Fix = { album: c.album, albumArtist: c.albumArtist, year: c.year };
      const r = tr.trackNo ? rel.find((x) => x.position === tr.trackNo && x.disc === (tr.discNo ?? 1)) : undefined;
      if (r) { fix.title = r.title; if (r.artist) fix.artist = r.artist; }
      else if (isUnknownArtist(tr.artist) || tr.artist === tr.albumArtist) fix.artist = c.albumArtist;
      return { trackId: id, fix };
    });
    const warn = await invoke<string | null>("apply_fix", { items, releaseId: c.releaseId, releaseGroupId: c.releaseGroupId, withCover: true });
    delete sugg[a.key];
    return warn;
  }
  async function applySafe() {
    let n = 0;
    for (const a of [...lib.doubtful]) {
      const c = sugg[a.key];
      if (c && typeof c === "object" && c.score >= SAFE) { await apply(a, c); n++; }
    }
    ui.toast(n ? tn("review.fixedCount", n) : t("review.noneSafe"));
  }
  const safeCount = $derived(lib.doubtful.filter((a) => { const c = sugg[a.key]; return c && typeof c === "object" && c.score >= SAFE; }).length);
</script>

<Header title={t("nav.review")} sub={tn("review.sub", lib.doubtful.length)}>
  {#if safeCount}
    <button class="pill-btn" onclick={applySafe}><Check size={15} /> {tn("review.applySafe", safeCount)}</button>
  {/if}
  <button class="pill-btn primary" disabled={running || !lib.doubtful.length} onclick={analyseAll}>
    <Wand2 size={15} /> {running ? t("review.searching") : t("review.auto")}
  </button>
</Header>

<p class="intro sub">{t("review.intro", { safe: SAFE })}</p>

{#each lib.doubtful as a (a.key)}
  {@const c = sugg[a.key]}
  <div class="row">
    <Cover cover={a.cover} size="54px" radius="10px" />
    <div class="m">
      <div class="t ellipsis">{a.title}</div>
      <div class="s ellipsis">{a.artist} · {tn("count.tracks", a.trackIds.length)}</div>
      <div class="chips">{#each reasons(a) as r}<span>{r}</span>{/each}</div>
    </div>
    <div class="sg">
      {#if c === "loading"}
        <span class="dim">{t("update.checking")}</span>
      {:else if c === "error"}
        <span class="dim">{t("review.mbDown")}</span>
      {:else if c === null}
        <span class="dim">{t("review.noMatch")}</span>
      {:else if c}
        <img src={caaThumb(c)} alt="" onerror={(e) => ((e.currentTarget as HTMLElement).style.visibility = "hidden")} />
        <div class="m">
          <div class="t ellipsis">{c.album}</div>
          <div class="s ellipsis">{c.albumArtist}{c.year ? ` · ${c.year}` : ""}</div>
        </div>
        <span class="score" class:good={c.score >= SAFE} dir="ltr">{c.score}%</span>
        <button class="icon-btn filled" title={t("action.apply")} aria-label={t("action.apply")} onclick={async () => { const w = await apply(a, c); ui.toast(w ? `${t("review.fixed")} ${w}` : t("review.fixed")); }}><Check size={15} /></button>
      {:else}
        <button class="pill-btn sm" onclick={() => suggest(a)}><Search size={14} /> {t("review.search")}</button>
      {/if}
    </div>
    <button class="icon-btn" title={t("review.fixByHand")} aria-label={t("review.fixByHand")} onclick={() => (ui.fixer = { mode: "album", trackIds: a.trackIds })}><Pencil size={15} /></button>
  </div>
{:else}
  <p class="sub">{t("review.allGood")}</p>
{/each}

<style>
  .intro { max-width: 760px; line-height: 1.5; margin: -8px 0 20px; }
  .row { display: grid; grid-template-columns: 54px minmax(0, 1fr) minmax(0, 1.2fr) 36px; gap: 14px; align-items: center; padding: 10px; border-radius: 16px; transition: background .15s; }
  .row:hover { background: var(--glass-hover); }
  .m { min-width: 0; }
  .t { font-weight: 600; font-size: 13px; }
  .s { font-size: 12px; color: var(--text-2); }
  .chips { display: flex; gap: 6px; margin-top: 4px; flex-wrap: wrap; }
  .chips span { font-size: 11px; padding: 2px 8px; border-radius: 999px; background: rgba(255,170,60,.18); color: #ffd7a3; }
  .sg { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto auto; gap: 10px; align-items: center; min-width: 0; }
  .sg > .dim, .sg > .pill-btn { grid-column: 1 / -1; justify-self: start; }
  .sg img { width: 44px; height: 44px; border-radius: 8px; object-fit: cover; background: rgba(255,255,255,.08); }
  .dim { color: var(--text-3); font-size: 12px; }
  .score { font-size: 12px; font-weight: 700; padding: 3px 8px; border-radius: 999px; background: rgba(255,255,255,.1); color: var(--text-2); }
  .score.good { background: rgba(60,220,140,.22); color: #b9f5d4; }
  .pill-btn.sm { height: 32px; padding: 0 14px; font-size: 13px; }
  button:disabled { opacity: .5; pointer-events: none; }
</style>
