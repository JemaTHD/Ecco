<script lang="ts">
  import type { Snippet } from "svelte";
  import { Play, Shuffle, ImagePlus } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import { player } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let { kind, title, meta, covers, ids, round = false, children, onart }:
    { kind: string; title: string; meta: string; covers: (string | null)[]; ids: number[]; round?: boolean; children?: Snippet; onart?: () => void } = $props();
</script>

<div class="hero">
  <div class="art" class:round class:editable={!!onart}>
    {#if onart}
      <button class="edit" aria-label={t("playlist.changePhoto")} onclick={onart}><ImagePlus size={22} /><span>{t("playlist.changePhoto")}</span></button>
    {/if}
    {#if covers.length >= 4 && !round}
      <div class="mosaic">
        {#each covers.slice(0, 4) as c}<Cover cover={c} radius="0" />{/each}
      </div>
    {:else}
      <Cover cover={covers[0]} radius={round ? "50%" : "var(--radius-lg)"} />
    {/if}
  </div>
  <div class="txt">
    <span class="kind">{kind}</span>
    <h1>{title}</h1>
    <span class="meta">{meta}</span>
    <div class="btns">
      <button class="pill-btn primary" disabled={!ids.length} onclick={() => player.playList(ids)}>
        <Play size={15} fill="currentColor" strokeWidth={0} /> {t("menu.play")}
      </button>
      <button class="pill-btn" disabled={!ids.length} onclick={() => player.shufflePlay(ids)}>
        <Shuffle size={15} /> {t("action.shuffle")}
      </button>
      {@render children?.()}
    </div>
  </div>
</div>

<style>
  .hero { display: flex; align-items: flex-end; gap: 28px; margin: 8px 0 28px; animation: rise .5s var(--ease) both; }
  .art { width: 200px; flex-shrink: 0; border-radius: var(--radius-lg); box-shadow: 0 24px 50px -18px rgba(0,0,0,.7); }
  .art.round { border-radius: 50%; }
  .art.editable { position: relative; }
  .edit { position: absolute; inset: 0; z-index: 1; border-radius: var(--radius-lg); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; color: #fff; font-size: 13px; font-weight: 600; background: rgba(0,0,0,.45); opacity: 0; transition: opacity .2s var(--ease); }
  .edit:hover, .edit:focus-visible { opacity: 1; }
  .mosaic { display: grid; grid-template-columns: 1fr 1fr; border-radius: var(--radius-lg); overflow: hidden; }
  .mosaic :global(.cover) { box-shadow: none; }
  .txt { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .kind { font-size: 11px; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; color: var(--text-2); }
  h1 { margin: 0; font-size: 38px; font-weight: 800; letter-spacing: -0.03em; line-height: 1.1; overflow: hidden; text-overflow: ellipsis; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; }
  .meta { color: var(--text-2); }
  .btns { display: flex; gap: 10px; margin-top: 16px; align-items: center; }
  button:disabled { opacity: .4; pointer-events: none; }
  @keyframes rise { from { opacity: 0; transform: translateY(10px); } }
</style>
