<script lang="ts">
  import Toggle from "../components/Toggle.svelte";
  import { audio, EQ_BANDS, EQ_MAX_DB, EQ_PRESETS } from "../audio.svelte";
  import { t } from "../i18n/index.svelte";

  const RAIL = 156;
  const fmtHz = (f: number) => (f >= 1000 ? `${f / 1000}k` : `${f}`);
  const fmtDb = (v: number) => (v > 0 ? `+${v}` : `${v}`);
  const top = (db: number) => ((EQ_MAX_DB - db) / (2 * EQ_MAX_DB)) * 100;

  // Same filters as the Rust engine (src-tauri/src/eq.rs), evaluated for the curve.
  const RATE = 48000;
  function response(f: number, gains: number[], preamp: number) {
    let db = preamp;
    const w = (2 * Math.PI * f) / RATE;
    const [c1, s1, c2, s2] = [Math.cos(w), -Math.sin(w), Math.cos(2 * w), -Math.sin(2 * w)];
    gains.forEach((g, i) => {
      if (Math.abs(g) < 0.05) return;
      const kind = i === 0 ? "low" : i === gains.length - 1 ? "high" : "peak";
      const A = Math.pow(10, g / 40);
      const w0 = (2 * Math.PI * EQ_BANDS[i]) / RATE;
      const alpha = Math.sin(w0) / (2 * (kind === "peak" ? 1.41 : 0.71));
      const cos = Math.cos(w0);
      const k = 2 * Math.sqrt(A) * alpha;
      const [b0, b1, b2, a0, a1, a2] =
        kind === "peak"
          ? [1 + alpha * A, -2 * cos, 1 - alpha * A, 1 + alpha / A, -2 * cos, 1 - alpha / A]
          : kind === "low"
            ? [A * (A + 1 - (A - 1) * cos + k), 2 * A * (A - 1 - (A + 1) * cos), A * (A + 1 - (A - 1) * cos - k),
               A + 1 + (A - 1) * cos + k, -2 * (A - 1 + (A + 1) * cos), A + 1 + (A - 1) * cos - k]
            : [A * (A + 1 + (A - 1) * cos + k), -2 * A * (A - 1 + (A + 1) * cos), A * (A + 1 + (A - 1) * cos - k),
               A + 1 - (A - 1) * cos + k, 2 * (A - 1 - (A + 1) * cos), A + 1 - (A - 1) * cos - k];
      const nr = b0 + b1 * c1 + b2 * c2, ni = b1 * s1 + b2 * s2;
      const dr = a0 + a1 * c1 + a2 * c2, di = a1 * s1 + a2 * s2;
      db += 10 * Math.log10((nr * nr + ni * ni) / (dr * dr + di * di));
    });
    return db;
  }

  // Columns are evenly spaced and the bands are an octave apart, so x maps to log frequency.
  const curve = $derived.by(() => {
    const pts: string[] = [];
    for (let i = 0; i <= 100; i++) {
      const x = i / 100;
      const f = 32 * Math.pow(2, x * EQ_BANDS.length - 0.5);
      const db = Math.max(-EQ_MAX_DB, Math.min(EQ_MAX_DB, response(f, audio.gains, 0)));
      pts.push(`${(x * 1000).toFixed(1)},${((top(db) / 100) * RAIL).toFixed(1)}`);
    }
    return pts.join(" ");
  });

  // Vertical slider: drag anywhere on the rail, double-click resets to 0 dB.
  let dragging = $state<number | null>(null);
  function valueAt(e: PointerEvent, el: HTMLElement) {
    const r = el.getBoundingClientRect();
    const y = Math.min(1, Math.max(0, (e.clientY - r.top) / r.height));
    return EQ_MAX_DB - y * 2 * EQ_MAX_DB;
  }
  function set(band: number, db: number) {
    if (band < 0) audio.setPreamp(db);
    else audio.setGain(band, db);
  }
  function down(e: PointerEvent, band: number) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    dragging = band;
    set(band, valueAt(e, el));
  }
  function move(e: PointerEvent, band: number) {
    if (dragging === band) set(band, valueAt(e, e.currentTarget as HTMLElement));
  }
  function key(e: KeyboardEvent, band: number, value: number) {
    const step = e.shiftKey ? 3 : 0.5;
    if (e.key === "ArrowUp" || e.key === "ArrowRight") set(band, value + step);
    else if (e.key === "ArrowDown" || e.key === "ArrowLeft") set(band, value - step);
    else if (e.key === "0" || e.key === "Home") set(band, 0);
    else return;
    e.preventDefault();
  }
</script>

{#snippet rail(band: number, value: number, label: string)}
  <div class="col" class:active={dragging === band}>
    <span class="val">{fmtDb(value)}</span>
    <div
      class="rail"
      style:height="{RAIL}px"
      role="slider"
      tabindex="0"
      aria-label={label}
      aria-orientation="vertical"
      aria-valuemin={-EQ_MAX_DB}
      aria-valuemax={EQ_MAX_DB}
      aria-valuenow={value}
      aria-valuetext="{fmtDb(value)} dB"
      onpointerdown={(e) => down(e, band)}
      onpointermove={(e) => move(e, band)}
      onpointerup={() => (dragging = null)}
      onpointercancel={() => (dragging = null)}
      ondblclick={() => set(band, 0)}
      onkeydown={(e) => key(e, band, value)}
    >
      <div class="groove"></div>
      <div
        class="fill"
        class:smooth={dragging !== band}
        style:top="{Math.min(50, top(value))}%"
        style:bottom="{100 - Math.max(50, top(value))}%"
      ></div>
      <div class="knob" class:smooth={dragging !== band} style:top="{top(value)}%"></div>
    </div>
    <span class="hz">{label}</span>
  </div>
{/snippet}

<div class="head">
  <p class="sub">{t("eq.text")}</p>
  <Toggle checked={audio.eqEnabled} label={t("eq.enable")} onchange={(v) => audio.setEnabled(v)} />
</div>

<div class="presets" role="radiogroup" aria-label={t("eq.presets")}>
  {#each EQ_PRESETS as p (p.id)}
    <button class="chip" class:on={audio.preset === p.id} role="radio" aria-checked={audio.preset === p.id} onclick={() => audio.usePreset(p)}>
      {t(`eq.preset.${p.id}`)}
    </button>
  {/each}
  {#if audio.preset === "custom"}
    <span class="chip on custom">{t("eq.custom")}</span>
  {/if}
</div>

<div class="board" class:off={!audio.eqEnabled} dir="ltr">
  <div class="pre">
    {@render rail(-1, audio.preamp, t("eq.gain"))}
  </div>
  <div class="bands">
    <svg class="curve" viewBox="0 0 1000 {RAIL}" preserveAspectRatio="none" style:height="{RAIL}px" aria-hidden="true">
      <line x1="0" x2="1000" y1={RAIL / 2} y2={RAIL / 2} class="zero" />
      <polyline points="0,{RAIL} {curve} 1000,{RAIL}" class="area" />
      <polyline points={curve} class="line" />
    </svg>
    {#each EQ_BANDS as f, i}
      {@render rail(i, audio.gains[i], fmtHz(f))}
    {/each}
  </div>
</div>

<style>
  .head { display: flex; align-items: center; justify-content: space-between; gap: 24px; }
  .head .sub { margin: 0; max-width: 560px; line-height: 1.5; }

  .presets { display: flex; flex-wrap: wrap; gap: 6px; margin: 16px 0 14px; }
  .chip {
    height: 30px; padding: 0 13px; border-radius: 999px;
    font-size: 12.5px; font-weight: 600; color: var(--text-2);
    background: rgba(255, 255, 255, .07);
    border: 1px solid var(--stroke-soft);
    transition: background .2s, color .2s, transform .2s var(--spring);
  }
  .chip:hover { background: rgba(255, 255, 255, .13); color: var(--text); }
  .chip:active { transform: scale(.94); }
  .chip.on { background: rgba(255, 255, 255, .2); color: var(--text); border-color: rgba(255, 255, 255, .3); }
  .chip.custom { display: inline-flex; align-items: center; font-style: italic; }

  .board {
    display: flex; gap: 14px;
    padding: 14px 14px 10px;
    border-radius: var(--radius-md);
    background: rgba(0, 0, 0, .16);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, .25), 0 1px 0 rgba(255, 255, 255, .05);
    transition: opacity .3s var(--ease), filter .3s var(--ease);
  }
  .board.off { opacity: .45; filter: saturate(.3); }
  .pre { padding-right: 14px; border-right: 1px solid var(--stroke-soft); }
  .bands { position: relative; flex: 1; display: grid; grid-template-columns: repeat(10, 1fr); }

  /* The curve sits behind the rails, aligned with them (value label is 22px tall). */
  .curve { position: absolute; left: 0; right: 0; top: 22px; width: 100%; pointer-events: none; overflow: visible; }
  .zero { stroke: rgba(255, 255, 255, .12); stroke-dasharray: 4 6; vector-effect: non-scaling-stroke; }
  .area { fill: var(--accent-soft); stroke: none; }
  .line { fill: none; stroke: var(--accent); stroke-width: 2; vector-effect: non-scaling-stroke; stroke-linejoin: round; }

  .col { position: relative; display: flex; flex-direction: column; align-items: center; }
  .val, .hz { height: 22px; display: grid; place-items: center; font-size: 11px; font-variant-numeric: tabular-nums; }
  .val { color: var(--text-3); transition: color .2s; }
  .col.active .val, .col:hover .val { color: var(--text); }
  .hz { color: var(--text-2); font-weight: 600; }

  .rail { position: relative; width: 34px; cursor: pointer; touch-action: none; outline: none; }
  .groove {
    position: absolute; left: 50%; top: 0; bottom: 0; width: 4px; transform: translateX(-50%);
    border-radius: 4px; background: rgba(255, 255, 255, .14);
    transition: width .2s var(--ease);
  }
  .rail:hover .groove, .col.active .groove { width: 6px; }
  .fill {
    position: absolute; left: 50%; width: 4px; transform: translateX(-50%);
    border-radius: 4px; background: rgba(255, 255, 255, .85);
  }
  .rail:hover .fill, .col.active .fill { width: 6px; }
  .knob {
    position: absolute; left: 50%; width: 18px; height: 18px; border-radius: 50%;
    transform: translate(-50%, -50%);
    background: #fff;
    box-shadow: 0 2px 8px rgba(0, 0, 0, .4), 0 0 0 4px rgba(255, 255, 255, .08);
    transition: transform .2s var(--spring);
  }
  .fill.smooth { transition: top .2s var(--ease), bottom .2s var(--ease), width .2s var(--ease); }
  .knob.smooth { transition: top .2s var(--ease), transform .2s var(--spring); }
  .col.active .knob { transform: translate(-50%, -50%) scale(1.15); }
  .rail:focus-visible .knob { box-shadow: 0 0 0 3px var(--accent); }
</style>
