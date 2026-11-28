<script lang="ts">
  // Custom slider: thin at rest, thicker on hover, drag to set.
  let { value, max = 1, onchange, oninput, label = "", thick = false }:
    { value: number; max?: number; onchange: (v: number) => void; oninput?: (v: number) => void; label?: string; thick?: boolean } = $props();

  let el: HTMLDivElement;
  let dragging = $state(false);
  let dragValue = $state(0);
  const shown = $derived(dragging ? dragValue : value);
  const pct = $derived(max > 0 ? Math.min(100, Math.max(0, (shown / max) * 100)) : 0);

  function at(e: PointerEvent) {
    const r = el.getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * max;
  }
  function down(e: PointerEvent) {
    el.setPointerCapture(e.pointerId);
    dragging = true;
    dragValue = at(e);
    oninput?.(dragValue);
  }
  function move(e: PointerEvent) {
    if (!dragging) return;
    dragValue = at(e);
    oninput?.(dragValue);
  }
  function up() {
    if (!dragging) return;
    dragging = false;
    onchange(dragValue);
  }
  function key(e: KeyboardEvent) {
    const step = max / 20;
    if (e.key === "ArrowRight") onchange(Math.min(max, value + step));
    if (e.key === "ArrowLeft") onchange(Math.max(0, value - step));
  }
</script>

<div
  bind:this={el}
  class="slider"
  class:dragging
  class:thick
  role="slider"
  tabindex="0"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={max}
  aria-valuenow={value}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onkeydown={key}
>
  <div class="track">
    <div class="fill" class:smooth={!dragging} style:width="{pct}%"></div>
  </div>
  <div class="knob" class:smooth={!dragging} style:left="{pct}%"></div>
</div>

<style>
  .slider { position: relative; height: 16px; display: flex; align-items: center; cursor: pointer; touch-action: none; outline: none; }
  .track { position: relative; width: 100%; height: 4px; border-radius: 4px; background: rgba(255,255,255,.18); overflow: hidden; transition: height .2s var(--ease); }
  .thick .track { height: 5px; }
  .slider:hover .track, .dragging .track { height: 7px; }
  .fill { height: 100%; background: rgba(255,255,255,.9); border-radius: inherit; }
  .fill.smooth { transition: width .25s linear; }
  .knob {
    position: absolute; top: 50%; width: 13px; height: 13px; border-radius: 50%;
    background: #fff; transform: translate(-50%, -50%) scale(0);
    box-shadow: 0 2px 8px rgba(0,0,0,.4);
    transition: transform .2s var(--spring);
  }
  .knob.smooth { transition: transform .2s var(--spring), left .25s linear; }
  .slider:hover .knob, .dragging .knob, .slider:focus-visible .knob { transform: translate(-50%, -50%) scale(1); }
</style>
