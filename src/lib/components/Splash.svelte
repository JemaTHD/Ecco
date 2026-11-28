<script lang="ts">
  import { onMount } from "svelte";
  import { ui } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";
  import type { AppIcon } from "../appicons";
  import disque from "../../assets/splash/disque.png";
  import oceanFond from "../../assets/splash/ocean-fond.jpg";
  import mentheFond from "../../assets/splash/menthe-fond.jpg";
  import orFond from "../../assets/splash/or-fond.jpg";
  import oceanMac from "../../assets/splash/ocean-macaron.png";
  import mentheMac from "../../assets/splash/menthe-macaron.png";
  import orMac from "../../assets/splash/or-macaron.png";

  // Splash screen (from the Figma mockup and the logo animation):
  // the 3 tiles spin in from a ring and merge into a disc, the disc draws in,
  // then it bursts into 3 logos: the chosen one in the middle, the other two on each side.
  // Layers are pre-rendered images (no SVG filters to recompute), only transform/opacity.
  let { ready, ondone }: { ready: boolean; ondone: () => void } = $props();

  const LAYERS: Record<AppIcon, { fond: string; mac: string }> = {
    ocean: { fond: oceanFond, mac: oceanMac },
    menthe: { fond: mentheFond, mac: mentheMac },
    or: { fond: orFond, mac: orMac },
  };

  const tiles = $derived.by(() => {
    const ids: AppIcon[] = ["menthe", "or", "ocean"];
    const cur = ui.appIcon;
    const [left, right] = ids.filter((i) => i !== cur);
    return [
      { id: left, ax: "-200px", ay: "120px", bx: "-210px", br: "-8deg", z: 1, light: "light-a" },
      { id: right, ax: "200px", ay: "120px", bx: "210px", br: "8deg", z: 2, light: "light-b" },
      { id: cur, ax: "0px", ay: "-230px", bx: "0px", br: "0deg", z: 3, light: "light-c" },
    ];
  });

  let leaving = $state(false);
  let timers: ReturnType<typeof setTimeout>[] = [];

  function finish() {
    if (leaving) return;
    leaving = true;
    timers.push(setTimeout(ondone, 500));
  }

  let started = false;
  $effect(() => {
    if (!ready || started) return;
    started = true;
    const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
    timers.push(setTimeout(finish, reduce ? 700 : 3400));
  });
  // Safety net: the splash never stays longer than 6 s.
  onMount(() => {
    timers.push(setTimeout(finish, 6000));
    return () => timers.forEach(clearTimeout);
  });
</script>

<div class="splash" class:leaving role="presentation" onclick={finish}>
  {#if ready}<div class="stage">
    {#each tiles as tile (tile.id)}
      <div class="tile" style:--ax={tile.ax} style:--ay={tile.ay} style:--bx={tile.bx} style:--br={tile.br} style:z-index={tile.z}>
        <img class="fond" src={LAYERS[tile.id].fond} alt="" />
        <img class="disc" src={disque} alt="" />
        <img class="mac" src={LAYERS[tile.id].mac} alt="" />
        <span class="light {tile.light}"></span>
      </div>
    {/each}
    <div class="name">Ecco<small>{t("splash.loading")}</small></div>
  </div>{/if}
</div>

<style>
  .splash {
    --T: 4.4s; --S: 168px;
    --ease: cubic-bezier(.22, 1, .36, 1); --io: cubic-bezier(.5, 0, .5, 1); --pop: cubic-bezier(.45, 1.45, .8, 1);
    position: fixed; inset: 0; z-index: 1000;
    display: grid; place-items: center;
    background: radial-gradient(120% 90% at 50% 0%, #241a33 0%, #121218 55%, #0b0b0f 100%);
    overflow: hidden;
    transition: opacity .5s ease, transform .5s ease;
  }
  .splash.leaving { opacity: 0; transform: scale(1.04); pointer-events: none; }
  .stage { position: relative; width: min(760px, 100vw); height: 420px; }

  .tile {
    position: absolute; left: 50%; top: 44%;
    width: var(--S); height: var(--S); margin: calc(var(--S) / -2);
    border-radius: 22%; overflow: hidden;
    /* force rounded clipping on the animated layers (highlight included) */
    -webkit-mask-image: linear-gradient(#000, #000); mask-image: linear-gradient(#000, #000);
    box-shadow: 0 24px 60px -18px rgba(0,0,0,.7), inset 0 0 0 1px rgba(255,255,255,.18);
    will-change: transform, opacity;
    animation: tile var(--T) both;
  }
  .tile img { position: absolute; inset: 0; width: 100%; height: 100%; display: block; }
  /* 0–22%: spin in from the ring and merge into a disc; 44–56%: burst into a row */
  @keyframes tile {
    0% { transform: translate(var(--ax), var(--ay)) rotate(90deg) scale(.92); opacity: 0; border-radius: 22%; }
    6% { opacity: 1; }
    22% { transform: translate(0, 0) rotate(0) scale(1); border-radius: 50%; animation-timing-function: var(--io); }
    44% { transform: translate(0, 0) rotate(0) scale(1); border-radius: 50%; animation-timing-function: var(--pop); }
    56% { transform: translate(var(--bx), 0) rotate(var(--br)) scale(1); border-radius: 22%; }
    60%, 100% { transform: translate(var(--bx), 0) rotate(0) scale(1); opacity: 1; border-radius: 22%; }
  }
  /* The disc, then the badge, pop in with a small bounce. */
  .disc { animation: pop var(--T) both; }
  .mac { animation: pop2 var(--T) both; }
  @keyframes pop { 0%, 18% { transform: scale(.3); opacity: 0; animation-timing-function: var(--pop); } 25%, 100% { transform: scale(1); opacity: 1; } }
  @keyframes pop2 { 0%, 22% { transform: scale(.2) rotate(-120deg); opacity: 0; animation-timing-function: var(--pop); } 30%, 100% { transform: scale(1) rotate(0); opacity: 1; } }

  /* Glass highlight: first on the merged disc, then on the split tiles. */
  .light {
    position: absolute; inset: -20%;
    background: linear-gradient(105deg, transparent 35%, rgba(255,255,255,.5) 50%, transparent 65%);
    mix-blend-mode: overlay;
    transform: translateX(-120%);
    animation: var(--T) both;
  }
  .light-c { animation-name: light-c; }
  .light-a { animation-name: light-a; }
  .light-b { animation-name: light-b; }
  @keyframes light-c { 0%, 30% { transform: translateX(-120%); } 42%, 100% { transform: translateX(120%); } }
  @keyframes light-a { 0%, 58% { transform: translateX(-120%); } 70%, 100% { transform: translateX(120%); } }
  @keyframes light-b { 0%, 63% { transform: translateX(-120%); } 75%, 100% { transform: translateX(120%); } }

  .name {
    position: absolute; left: 0; right: 0; top: calc(44% + var(--S) / 2 + 34px);
    text-align: center; font-size: 30px; font-weight: 600; letter-spacing: .02em;
    animation: name var(--T) both;
  }
  .name small { display: block; font-size: 13px; font-weight: 400; letter-spacing: .04em; color: rgba(255,255,255,.55); margin-top: 6px; }
  @keyframes name { 0%, 20% { opacity: 0; transform: translateY(10px); } 30%, 100% { opacity: 1; transform: none; } }

  @media (prefers-reduced-motion: reduce) {
    .tile, .disc, .mac, .light, .name { animation-play-state: paused; animation-delay: calc(var(--T) * -.7); }
  }
</style>
