<script lang="ts">
  import { fly, fade } from "svelte/transition";
  import { X, Play } from "@lucide/svelte";
  import Cover from "./Cover.svelte";
  import { coverUrl } from "../api";
  import { lib, player, ui } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  // Only 7 cards exist in the DOM (3 on each side, the outermost ones hidden).
  // When the track changes, the same elements slide to their new spot (transform only, on the GPU).
  const RANGE = 3;
  const cur = $derived(player.current);
  const cards = $derived.by(() => {
    const out: { i: number; id: number; key: string }[] = [];
    for (let i = player.index - RANGE; i <= player.index + RANGE; i++) {
      const id = player.queue[i];
      if (id != null) out.push({ i, id, key: `${i}:${id}` });
    }
    return out;
  });

  function place(d: number) {
    const a = Math.abs(d), s = Math.sign(d);
    const x = [0, 64, 112, 150][Math.min(a, 3)] * s;
    const rot = [0, 30, 38, 42][Math.min(a, 3)] * -s;
    const z = [0, -90, -170, -230][Math.min(a, 3)];
    const sc = [1, 0.86, 0.74, 0.66][Math.min(a, 3)];
    return `translate3d(${x}%, 0, ${z}px) rotateY(${rot}deg) scale(${sc})`;
  }

  // Slight motion blur while sliding, like in the mockup.
  let moving = $state(false);
  let timer: ReturnType<typeof setTimeout>;
  let last = player.index;
  $effect(() => {
    const i = player.index;
    if (i === last) return;
    last = i;
    moving = true;
    clearTimeout(timer);
    timer = setTimeout(() => (moving = false), 420);
  });

  function go(step: number) {
    const i = player.index + step;
    if (i >= 0 && i < player.queue.length) player.jump(i);
  }

  let wheelAt = 0;
  function wheel(e: WheelEvent) {
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(d) < 8 || Date.now() - wheelAt < 380) return;
    wheelAt = Date.now();
    go(d > 0 ? 1 : -1);
  }

  function keys(e: KeyboardEvent) {
    if (!ui.flowOpen || e.ctrlKey || e.altKey || e.metaKey) return;
    if ((e.target as HTMLElement)?.closest?.("input, textarea")) return;
    if (e.key === "ArrowRight") { e.preventDefault(); go(1); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); go(-1); }
    else if (e.key === "Escape") ui.flowOpen = false;
  }
</script>

<svelte:window onkeydown={keys} />

{#if ui.flowOpen}
  <section class="flow" transition:fly={{ y: 30, duration: 380, opacity: 0 }} onwheel={wheel}>
    {#if cur && coverUrl(cur.cover)}
      {#key cur.cover}<img class="bg" src={coverUrl(cur.cover)} alt="" transition:fade={{ duration: 1400 }} />{/key}
    {/if}
    <div class="tint"></div>

    {#if cards.length}
      <div class="stage" class:moving>
        {#each cards as c (c.key)}
          {@const tr = lib.byId.get(c.id)}
          {@const d = c.i - player.index}
          {#if tr}
            <button
              class="card"
              class:cur={d === 0}
              class:far={Math.abs(d) >= RANGE}
              style:transform={place(d)}
              style:z-index={10 - Math.abs(d)}
              tabindex={Math.abs(d) >= RANGE ? -1 : 0}
              aria-label={d === 0 ? (player.playing ? t("player.pause") : t("player.play")) : t("flow.playTitle", { title: tr.title })}
              onclick={() => (d === 0 ? player.toggle() : player.jump(c.i))}
            >
              <div class="art">
                <Cover cover={tr.cover} size="100%" radius="18px" />
                {#if d === 0 && !player.playing}<span class="paused"><Play size={34} fill="currentColor" strokeWidth={0} /></span>{/if}
              </div>
              <div class="tt ellipsis">{tr.title}</div>
              <div class="ta ellipsis">{tr.artist}</div>
              <span class="shade"></span>
            </button>
          {/if}
        {/each}
      </div>
      <div class="foot">
        <span dir="ltr">{player.index + 1} / {player.queue.length}</span>
        <button class="icon-btn filled" aria-label={t("flow.close")} onclick={() => (ui.flowOpen = false)}><X size={16} /></button>
      </div>
    {:else}
      <p class="msg">{t("flow.empty")}</p>
    {/if}
  </section>
{/if}

<style>
  .flow {
    position: absolute; inset: 0; z-index: 25;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 64px 24px 24px;
    background: #18181f;
    overflow: hidden;
    border-radius: inherit;
  }
  .bg { position: absolute; inset: -35%; width: 170%; height: 170%; object-fit: cover; filter: blur(120px) saturate(1.5) brightness(.7); transform: scale(1.2); pointer-events: none; }
  .tint { position: absolute; inset: 0; background: radial-gradient(90% 80% at 50% 45%, rgba(10,10,16,.05), rgba(10,10,16,.5)); pointer-events: none; }

  .stage {
    --w: clamp(170px, 24vw, 290px);
    position: relative;
    width: var(--w);
    aspect-ratio: 300 / 377;
    perspective: 1300px;
    transform-style: preserve-3d;
  }
  .card {
    position: absolute; inset: 0;
    display: flex; flex-direction: column; align-items: center;
    padding: 9px 9px 12px;
    border-radius: 26px;
    background: linear-gradient(180deg, rgba(255,255,255,.2), rgba(255,255,255,.09));
    border: 1px solid rgba(255,255,255,.22);
    box-shadow: 0 30px 60px -24px rgba(0,0,0,.65), inset 0 1px 0 rgba(255,255,255,.25);
    color: var(--text);
    text-align: center;
    will-change: transform, opacity;
    transition: transform .62s cubic-bezier(.22, 1, .36, 1), opacity .5s ease;
    backface-visibility: hidden;
  }
  .card.far { opacity: 0; pointer-events: none; }
  .art { position: relative; width: 100%; }
  .paused { position: absolute; inset: 0; display: grid; place-items: center; color: #fff; background: rgba(0,0,0,.28); border-radius: 18px; animation: pin .25s ease; }
  @keyframes pin { from { opacity: 0; } }
  .tt { width: 100%; margin-top: 10px; font-size: 17px; font-weight: 600; }
  .ta { width: 100%; font-size: 14px; color: var(--text-2); }
  /* Dims the side cards without a filter (plain opacity, cheap). */
  .shade { position: absolute; inset: 0; border-radius: inherit; background: rgba(12,12,18,.38); opacity: 1; transition: opacity .5s ease; pointer-events: none; }
  .card.cur .shade { opacity: 0; }
  .card:not(.cur):hover .shade { opacity: .5; }
  .moving .card :global(img) { animation: mblur .42s ease-out; }
  @keyframes mblur { 30% { filter: blur(5px); } 100% { filter: none; } }

  .foot { position: relative; display: flex; align-items: center; gap: 14px; margin-top: 34px; color: var(--text-3); font-size: 12px; font-variant-numeric: tabular-nums; }
  .msg { position: relative; color: var(--text-2); }

  @media (prefers-reduced-motion: reduce) {
    .card { transition: opacity .2s; }
    .moving .card :global(img) { animation: none; }
  }
</style>
