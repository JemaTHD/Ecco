<script lang="ts">
  import { ArrowDownUp, Play, Shuffle } from "@lucide/svelte";
  import Header from "../components/Header.svelte";
  import TrackList from "../components/TrackList.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import { lib, player, ui } from "../store.svelte";
  import { t, tn, compare } from "../i18n/index.svelte";

  type Sort = "title" | "artist" | "album" | "added";
  const labels: Record<Sort, string> = $derived({ title: t("sort.title"), artist: t("sort.artist"), album: t("sort.album"), added: t("sort.added") });
  let sort = $state<Sort>("title");

  const cmp = compare;
  const ids = $derived.by(() => {
    const t = [...lib.tracks];
    if (sort === "title") t.sort((a, b) => cmp(a.title, b.title));
    else if (sort === "artist") t.sort((a, b) => cmp(a.artist, b.artist) || cmp(a.album, b.album) || (a.trackNo ?? 0) - (b.trackNo ?? 0));
    else if (sort === "album") t.sort((a, b) => cmp(a.album, b.album) || (a.discNo ?? 0) - (b.discNo ?? 0) || (a.trackNo ?? 0) - (b.trackNo ?? 0));
    else t.sort((a, b) => b.addedAt - a.addedAt);
    return t.map((x) => x.id);
  });
</script>

{#if lib.loaded && !lib.tracks.length}
  <EmptyState />
{:else}
  <Header title={t("nav.songs")} sub={tn("count.tracks", lib.tracks.length)}>
    <button class="pill-btn" onclick={(e) => ui.openMenu(e, (Object.keys(labels) as Sort[]).map((k) => ({ label: (k === sort ? "✓ " : "") + labels[k], action: () => (sort = k) })))}>
      <ArrowDownUp size={15} /> {labels[sort]}
    </button>
    <button class="pill-btn" onclick={() => player.shufflePlay(ids)}><Shuffle size={15} /> {t("action.shuffle")}</button>
    <button class="pill-btn primary" onclick={() => player.playList(ids)}><Play size={15} fill="currentColor" strokeWidth={0} /> {t("menu.play")}</button>
  </Header>
  <TrackList {ids} />
{/if}
