<script lang="ts">
  import { fly, fade } from "svelte/transition";
  import { X, RefreshCw } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import { invoke, coverUrl, type Lyrics } from "../api";
  import { player, ui } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  interface Line { t: number; text: string }

  let lyrics = $state<Lyrics | null>(null);
  let loading = $state(false);
  let error = $state("");
  let box = $state<HTMLDivElement>();
  let userScrolledAt = 0;

  const cur = $derived(player.current);

  // LRC: [mm:ss.xx] text (a line can have several timestamps, offset via [offset:±ms]).
  function parseLrc(src: string): Line[] {
    const out: Line[] = [];
    let offset = 0;
    for (const raw of src.split("\n")) {
      const off = raw.match(/^\[offset:\s*([+-]?\d+)\]/i);
      if (off) { offset = parseInt(off[1]) / 1000; continue; }
      const stamps = [...raw.matchAll(/\[(\d{1,3}):(\d{1,2}(?:[.:]\d{1,3})?)\]/g)];
      if (!stamps.length) continue;
      const text = raw.replace(/\[[^\]]*\]/g, "").trim();
      for (const s of stamps) out.push({ t: parseInt(s[1]) * 60 + parseFloat(s[2].replace(":", ".")) - offset, text });
    }
    return out.sort((a, b) => a.t - b.t);
  }

  const lines = $derived(lyrics?.synced ? parseLrc(lyrics.synced) : []);
  const plain = $derived(!lines.length && lyrics?.plain ? lyrics.plain.split("\n") : []);
  // Small lead to make up for the position update interval.
  const active = $derived.by(() => {
    const pos = player.position + 0.25;
    let i = -1;
    for (let k = 0; k < lines.length; k++) { if (lines[k].t <= pos) i = k; else break; }
    return i;
  });

  async function load(id: number, force = false) {
    loading = true;
    error = "";
    lyrics = null;
    try {
      const l = await invoke<Lyrics | null>("get_lyrics", { trackId: id, force });
      if (player.currentId === id) lyrics = l;
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    const id = player.currentId;
    if (ui.lyricsOpen && id != null) load(id);
  });

  // Keep the current line centered, unless the user is scrolling.
  $effect(() => {
    const i = active;
    if (!box || i < 0 || Date.now() - userScrolledAt < 3500) return;
    const el = box.querySelector<HTMLElement>(`[data-i="${i}"]`);
    if (el) box.scrollTo({ top: el.offsetTop - box.clientHeight / 2 + el.clientHeight / 2, behavior: "smooth" });
  });
</script>

{#if ui.lyricsOpen}
  <section class="lyrics" transition:fly={{ y: 30, duration: 380, opacity: 0 }}>
    {#if cur && coverUrl(cur.cover)}
      {#key cur.cover}<img class="bg" src={coverUrl(cur.cover)} alt="" transition:fade={{ duration: 1400 }} />{/key}
    {/if}
    <div class="tint"></div>
    <aside class="side">
      {#if cur}
        <Cover cover={cur.cover} size="min(260px, 100%)" radius="20px" />
        <div class="tt ellipsis">{cur.title}</div>
        <div class="ta ellipsis">{cur.artist}</div>
        {#if lyrics?.source && (lines.length || plain.length)}<div class="src">{t("lyrics.source", { source: lyrics.source })}</div>{/if}
      {/if}
      <div class="btns">
        {#if cur}
          <button class="icon-btn filled" title={t("lyrics.retry")} aria-label={t("lyrics.retry")} onclick={() => load(cur.id, true)}><RefreshCw size={15} /></button>
        {/if}
        <button class="icon-btn filled" aria-label={t("shortcut.closeLyrics")} onclick={() => (ui.lyricsOpen = false)}><X size={16} /></button>
      </div>
    </aside>

    <div class="scroll" bind:this={box} onwheel={() => (userScrolledAt = Date.now())}>
      {#if !cur}
        <p class="msg">{t("lyrics.noTrack")}</p>
      {:else if loading}
        <p class="msg pulse">{t("lyrics.loading")}</p>
      {:else if error}
        <p class="msg">{error}</p>
      {:else if lyrics?.instrumental}
        <p class="msg big">♪ {t("lyrics.instrumental")}</p>
      {:else if lines.length}
        <div class="pad"></div>
        {#each lines as l, i}
          <button
            class="line"
            class:on={i === active}
            class:past={i < active}
            class:gap={!l.text}
            data-i={i}
            onclick={() => { userScrolledAt = 0; player.seek(Math.max(0, l.t)); }}
          >{l.text || "♪"}</button>
        {/each}
        <div class="pad"></div>
      {:else if plain.length}
        <div class="plain">
          {#each plain as l}<p class:gap={!l.trim()}>{l || " "}</p>{/each}
        </div>
      {:else}
        <p class="msg">{t("lyrics.notFound")}<br /><span>{t("lyrics.tip")}</span></p>
      {/if}
    </div>
  </section>
{/if}

<style>
  .lyrics {
    position: absolute; inset: 0; z-index: 25;
    display: grid; grid-template-columns: minmax(200px, 300px) minmax(0, 1fr); gap: 40px;
    padding-block: 74px 24px; padding-inline: 44px 40px;
    background: #18181f;
    overflow: hidden;
    border-radius: inherit;
  }
  /* Background: heavily blurred, scaled-up cover, for soft gradients with no sharp areas. */
  .bg { position: absolute; inset: -35%; width: 170%; height: 170%; object-fit: cover; filter: blur(120px) saturate(1.5) brightness(.75); transform: scale(1.2); pointer-events: none; }
  .tint { position: absolute; inset: 0; background:
      radial-gradient(120% 90% at 30% 40%, rgba(10,10,16,.05), rgba(10,10,16,.45)),
      linear-gradient(180deg, rgba(10,10,16,.1), rgba(10,10,16,.35));
    pointer-events: none; }
  .side, .scroll { position: relative; }
  .side { display: flex; flex-direction: column; gap: 6px; align-self: center; min-width: 0; }
  .tt { font-size: 22px; font-weight: 800; margin-top: 16px; letter-spacing: -0.02em; }
  .ta { color: var(--text-2); font-size: 15px; }
  .src { color: var(--text-3); font-size: 11px; margin-top: 8px; }
  .btns { display: flex; gap: 8px; margin-top: 16px; }
  .scroll { overflow-y: auto; min-height: 0; scrollbar-width: none; mask-image: linear-gradient(transparent, #000 14%, #000 86%, transparent); padding-inline-end: 12px; }
  .scroll::-webkit-scrollbar { display: none; }
  .pad { height: 40%; }
  .line {
    display: block; width: 100%; text-align: start;
    font-size: 30px; font-weight: 800; letter-spacing: -0.02em; line-height: 1.25;
    padding: 10px 12px; margin: 2px 0; border-radius: 16px;
    color: rgba(255,255,255,.32);
    transform-origin: left center;
    transition: color .45s var(--ease), transform .45s var(--ease), filter .45s var(--ease);
    filter: blur(.6px);
  }
  .line:hover { background: rgba(255,255,255,.06); filter: none; }
  .line.past { color: rgba(255,255,255,.45); }
  .line.on { color: #fff; transform: scale(1.03); filter: none; text-shadow: 0 0 30px rgba(255,255,255,.25); }
  .line.gap { font-size: 22px; }
  .plain { padding: 30px 12px 60px; }
  .plain p { margin: 0; font-size: 22px; font-weight: 700; line-height: 1.5; color: rgba(255,255,255,.85); }
  .plain p.gap { height: 18px; }
  .msg { color: var(--text-2); font-size: 15px; line-height: 1.6; margin-top: 30%; }
  .msg span { color: var(--text-3); font-size: 13px; }
  .msg.big { font-size: 26px; font-weight: 700; color: var(--text); }
  .pulse { animation: pulse 1s ease-in-out infinite alternate; }
  @keyframes pulse { to { opacity: .4; } }
</style>
