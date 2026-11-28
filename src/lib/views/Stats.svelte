<script lang="ts">
  import { RefreshCw, Play, Flame, Disc3, MicVocal, ListMusic, Sparkles, CalendarDays, Headphones } from "@lucide/svelte";
  import Cover from "../components/Cover.svelte";
  import { invoke, type Stats, type Ranked } from "../api";
  import { lib, player, ui } from "../store.svelte";
  import { t, tn, locale, fmtNumber, shown } from "../i18n/index.svelte";
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";

  const periods = $derived([
    { id: "week", label: t("stats.week") },
    { id: "month", label: t("stats.month") },
    { id: "year", label: t("stats.year") },
    { id: "calendar", label: t("stats.calendar") },
    { id: "all", label: t("stats.all") },
  ]);
  const PKEY = "ecco.statsPeriod";
  let period = $state((() => { try { return localStorage.getItem(PKEY) ?? localStorage.getItem("sonora.statsPeriod") ?? "month"; } catch { return "month"; } })());
  let stats = $state<Stats | null>(null);
  let loading = $state(false);
  let now = $state(Date.now() / 1000);

  const minutes = new Tween(0, { duration: 1100, easing: cubicOut });

  async function load(force = false) {
    loading = true;
    try {
      stats = await invoke<Stats>("get_stats", { period, force });
      minutes.set(0, { duration: 0 });
      minutes.set(stats.minutes);
      now = Date.now() / 1000;
    } finally {
      loading = false;
    }
  }
  $effect(() => {
    try { localStorage.setItem(PKEY, period); } catch {}
    load();
  });
  // Page left open? Reload as soon as the cache expires.
  $effect(() => {
    const timer = setInterval(() => {
      now = Date.now() / 1000;
      if (stats && now >= stats.nextUpdate) load();
    }, 60_000);
    return () => clearInterval(timer);
  });

  const nf = { format: (n: number) => fmtNumber(n) };
  const fmtH = (s: number) => { const h = Math.max(0, Math.round(s / 3600)); return h < 1 ? t("stats.lessThanHour") : t("stats.hours", { h }); };
  // 2023-01-01 was a Sunday, so day index 0 = Sunday like the backend.
  const dayName = (d: number) => new Date(2023, 0, 1 + d).toLocaleDateString(locale(), { weekday: "long" });
  const delta = $derived(stats && stats.prevMinutes > 0 ? Math.round(((stats.minutes - stats.prevMinutes) / stats.prevMinutes) * 100) : null);
  const hourMax = $derived(stats ? Math.max(1, ...stats.hours) : 1);
  const trendMax = $derived(stats ? Math.max(1, ...stats.trend.map((b) => b.minutes)) : 1);
  const trendLabel = (l: string) => {
    const [y, m, d] = l.split("-");
    const date = new Date(+y, +m - 1, d ? +d : 1);
    return d
      ? date.toLocaleDateString(locale(), { day: "numeric", month: "short" })
      : date.toLocaleDateString(locale(), { month: "short", year: "2-digit" });
  };
  const empty = $derived(stats != null && stats.minutes < 0.5);

  function playTop(list: Ranked[], i: number) {
    const ids = list.map((r) => r.trackId).filter((x): x is number => x != null && lib.byId.has(x));
    if (ids.length) player.playList(ids, Math.max(0, ids.indexOf(list[i].trackId!)));
  }
  function openArtist(r: Ranked) { ui.go({ name: "artist", id: r.key }); }
  function openAlbum(r: Ranked) { ui.go({ name: "album", id: r.key }); }
</script>

<div class="head">
  <div>
    <h1 class="h1">{t("stats.title")}</h1>
    <div class="sub">
      {#if stats}
        {t("stats.updated", { ago: fmtH(now - stats.computedAt), next: fmtH(stats.nextUpdate - now) })}
      {:else}{t("stats.computing")}{/if}
    </div>
  </div>
  <button class="icon-btn filled" class:spin={loading} aria-label={t("stats.recompute")} title={t("stats.recompute")} onclick={() => load(true)}>
    <RefreshCw size={16} />
  </button>
</div>

<div class="seg" role="tablist">
  {#each periods as p}
    <button role="tab" aria-selected={period === p.id} class:on={period === p.id} onclick={() => (period = p.id)}>{p.label}</button>
  {/each}
</div>

{#if stats && empty}
  <div class="empty">
    <div class="orb"><Headphones size={34} strokeWidth={1.5} /></div>
    <h2 class="h2">{t("stats.emptyTitle")}</h2>
    <p class="sub">{t("stats.emptyText")}</p>
  </div>
{:else if stats}
  {#key stats.period + stats.computedAt}
    <div class="grid">
      <!-- Listening time -->
      <section class="tile big hero-a">
        <span class="kicker">{t("stats.listeningTime")}</span>
        <div class="num">{nf.format(Math.round(minutes.current))}<small> {t("stats.min")}</small></div>
        <div class="line">
          {tn("stats.asHours", Math.round(stats.minutes / 60))}
          {#if delta != null}
            <span class="delta" class:down={delta < 0}>{t("stats.delta", { delta: (delta >= 0 ? "+" : "") + fmtNumber(delta) })}</span>
          {/if}
        </div>
      </section>

      <section class="tile kpis">
        <div><ListMusic size={16} /><b>{nf.format(stats.plays)}</b><span>{t("stats.plays")}</span></div>
        <div><Disc3 size={16} /><b>{nf.format(stats.tracks)}</b><span>{t("stats.distinctTracks")}</span></div>
        <div><MicVocal size={16} /><b>{nf.format(stats.artists)}</b><span>{t("stats.artists")}</span></div>
        <div><Sparkles size={16} /><b>{nf.format(stats.discoveries)}</b><span>{t("stats.discoveries")}</span></div>
        <div><CalendarDays size={16} /><b>{nf.format(stats.activeDays)}</b><span>{t("stats.activeDays")}</span></div>
        <div><Flame size={16} /><b>{nf.format(stats.bestStreak)}</b><span>{t("stats.streak")}</span></div>
      </section>

      <!-- Top track -->
      {#if stats.topTracks[0]}
        {@const tt = stats.topTracks[0]}
        <section class="tile feature hero-b">
          <span class="kicker">{t("stats.topTrack")}</span>
          <div class="feat">
            <button class="feat-art" aria-label={t("menu.play")} onclick={() => playTop(stats!.topTracks, 0)}>
              <Cover cover={tt.cover} size="120px" radius="14px" />
              <span class="feat-play"><Play size={22} fill="currentColor" strokeWidth={0} /></span>
            </button>
            <div class="feat-txt">
              <div class="ft ellipsis">{tt.title}</div>
              <div class="fs ellipsis">{shown(tt.subtitle)}</div>
              <div class="fm">{tn("stats.playCount", tt.plays)} · {t("stats.minutes", { m: fmtNumber(Math.round(tt.minutes)) })}</div>
            </div>
          </div>
        </section>
      {/if}

      <!-- Top artist -->
      {#if stats.topArtists[0]}
        {@const a = stats.topArtists[0]}
        <section class="tile feature hero-c">
          <span class="kicker">{t("stats.topArtist")}</span>
          <button class="feat" onclick={() => openArtist(a)}>
            <div class="feat-art round"><Cover cover={a.cover} size="120px" round /></div>
            <div class="feat-txt">
              <div class="ft ellipsis">{shown(a.title)}</div>
              <div class="fs ellipsis">{a.subtitle}{stats.topGenre ? ` · ${stats.topGenre}` : ""}</div>
              <div class="fm">{t("stats.minutesListened", { m: fmtNumber(Math.round(a.minutes)) })}</div>
            </div>
          </button>
        </section>
      {/if}

      <!-- Hours -->
      <section class="tile wide">
        <div class="tile-h">
          <span class="kicker">{t("stats.when")}</span>
          {#if stats.topHour != null}
            <span class="hint">{#if stats.topWeekday != null}{t("stats.mostlyAtOn", { hour: stats.topHour, day: dayName(stats.topWeekday) })}{:else}{t("stats.mostlyAt", { hour: stats.topHour })}{/if}</span>
          {/if}
        </div>
        <div class="hours" role="img" aria-label={t("stats.hoursAria")} dir="ltr">
          {#each stats.hours as m, h}
            <div class="hcol" title="{h}:00 · {t('stats.minutes', { m: Math.round(m) })}">
              <div class="hbar" class:top={h === stats.topHour} style:height="{Math.max(2, (m / hourMax) * 100)}%" style:animation-delay="{h * 25}ms"></div>
              {#if h % 3 === 0}<span>{h}h</span>{/if}
            </div>
          {/each}
        </div>
      </section>

      <!-- Trend -->
      {#if stats.trend.length > 1}
        <section class="tile wide">
          <div class="tile-h"><span class="kicker">{t("stats.trend")}</span><span class="hint">{stats.period === "week" || stats.period === "month" ? t("stats.perDay") : t("stats.perMonth")}</span></div>
          <div class="trend" role="img" aria-label={t("stats.trendAria")}>
            {#each stats.trend as b, i}
              <div class="tcol" title="{trendLabel(b.label)} · {t('stats.minutes', { m: Math.round(b.minutes) })}">
                <div class="tbar" style:height="{Math.max(2, (b.minutes / trendMax) * 100)}%" style:animation-delay="{i * 18}ms"></div>
              </div>
            {/each}
          </div>
          <div class="tlabels"><span>{trendLabel(stats.trend[0].label)}</span><span>{trendLabel(stats.trend[stats.trend.length - 1].label)}</span></div>
        </section>
      {/if}
    </div>

    <!-- Rankings -->
    <div class="tops">
      {#snippet top(title: string, list: Ranked[], kind: "track" | "artist" | "album")}
        <section class="tile list">
          <h3 class="h2">{title}</h3>
          {#each list.slice(0, 5) as r, i (r.key)}
            <button
              class="rk"
              style:animation-delay="{i * 50}ms"
              onclick={() => (kind === "track" ? playTop(list, i) : kind === "artist" ? openArtist(r) : openAlbum(r))}
            >
              <span class="pos">{i + 1}</span>
              <Cover cover={r.cover} size="44px" radius="8px" round={kind === "artist"} />
              <span class="rm">
                <span class="rt ellipsis">{kind === "track" ? r.title : shown(r.title)}</span>
                <span class="rs ellipsis">{kind === "artist" ? t("stats.minutes", { m: fmtNumber(Math.round(r.minutes)) }) : shown(r.subtitle)}</span>
              </span>
              <span class="rp">{kind === "track" ? `${fmtNumber(r.plays)}×` : kind === "album" ? t("stats.minutes", { m: fmtNumber(Math.round(r.minutes)) }) : ""}</span>
            </button>
          {:else}
            <p class="sub">{t("stats.nothing")}</p>
          {/each}
        </section>
      {/snippet}
      {@render top(t("stats.topTracks"), stats.topTracks, "track")}
      {@render top(t("stats.topArtists"), stats.topArtists, "artist")}
      {@render top(t("stats.topAlbums"), stats.topAlbums, "album")}
    </div>
  {/key}
{/if}

<style>
  .head { display: flex; align-items: flex-end; justify-content: space-between; margin: 6px 0 16px; }
  .sub { margin-top: 3px; }
  .spin :global(svg) { animation: spin 1s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }

  .seg { display: inline-flex; gap: 2px; padding: 4px; border-radius: 999px; background: rgba(0,0,0,.2); box-shadow: inset 0 1px 2px rgba(0,0,0,.25); margin-bottom: 22px; }
  .seg button { height: 32px; padding: 0 16px; border-radius: 999px; font-size: 13px; font-weight: 500; color: var(--text-2); transition: background .25s var(--ease), color .2s; }
  .seg button:hover { color: var(--text); }
  .seg button.on { background: rgba(255,255,255,.2); color: var(--text); box-shadow: 0 1px 0 rgba(255,255,255,.15) inset, 0 4px 12px -4px rgba(0,0,0,.4); }

  .grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; }
  .tile { position: relative; border-radius: var(--radius-lg); padding: 20px; background: rgba(0,0,0,.16); border: 1px solid var(--stroke-soft); overflow: hidden; animation: rise .55s var(--ease) both; }
  .grid .tile:nth-child(2) { animation-delay: 60ms; }
  .grid .tile:nth-child(3) { animation-delay: 120ms; }
  .grid .tile:nth-child(4) { animation-delay: 180ms; }
  .grid .tile:nth-child(n+5) { animation-delay: 240ms; }
  .wide { grid-column: 1 / -1; }
  @keyframes rise { from { opacity: 0; transform: translateY(14px) scale(.99); } }

  .kicker { font-size: 11px; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; color: rgba(255,255,255,.75); }
  .hero-a { background: linear-gradient(135deg, rgba(255,77,109,.55), rgba(122,77,255,.45)); border-color: rgba(255,255,255,.18); }
  .hero-b { background: linear-gradient(135deg, rgba(255,160,60,.4), rgba(255,77,109,.35)); }
  .hero-c { background: linear-gradient(135deg, rgba(60,160,255,.38), rgba(122,77,255,.38)); }
  .num { font-size: 64px; font-weight: 800; letter-spacing: -0.04em; line-height: 1; margin: 14px 0 10px; font-variant-numeric: tabular-nums; }
  .num small { margin-inline-start: 6px; font-size: 22px; font-weight: 700; letter-spacing: 0; opacity: .85; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; color: rgba(255,255,255,.85); }
  .delta { padding: 3px 10px; border-radius: 999px; font-size: 12px; font-weight: 600; background: rgba(60,220,140,.25); }
  .delta.down { background: rgba(0,0,0,.25); }

  .kpis { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px 10px; align-content: center; }
  .kpis div { display: grid; grid-template-columns: auto 1fr; grid-template-rows: auto auto; column-gap: 8px; align-items: center; padding: 8px 4px; color: var(--text-2); }
  .kpis b { font-size: 22px; font-weight: 750; color: var(--text); font-variant-numeric: tabular-nums; }
  .kpis span { grid-column: 1 / -1; font-size: 12px; }

  .feat { display: flex; align-items: center; gap: 18px; margin-top: 14px; width: 100%; text-align: start; }
  .feat-art { position: relative; flex-shrink: 0; border-radius: 14px; transition: transform .3s var(--spring); }
  .feat-art.round { border-radius: 50%; }
  .feat-art:hover, button.feat:hover .feat-art { transform: scale(1.04) rotate(-1deg); }
  .feat-play { position: absolute; inset: 0; display: grid; place-items: center; border-radius: 14px; background: rgba(0,0,0,.35); opacity: 0; transition: opacity .2s; }
  .feat-art:hover .feat-play { opacity: 1; }
  .feat-txt { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .ft { font-size: 24px; font-weight: 800; letter-spacing: -0.02em; }
  .fs { color: rgba(255,255,255,.8); }
  .fm { font-size: 13px; color: rgba(255,255,255,.7); margin-top: 6px; }

  .tile-h { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 14px; gap: 12px; }
  .hint { font-size: 13px; color: var(--text-2); }
  .hours, .trend { height: 120px; display: flex; align-items: flex-end; gap: 4px; }
  .hcol, .tcol { flex: 1; height: 100%; display: flex; flex-direction: column; justify-content: flex-end; position: relative; }
  .hbar, .tbar { border-radius: 5px 5px 2px 2px; background: rgba(255,255,255,.28); transform-origin: bottom; animation: grow .7s var(--ease) both; transition: background .2s; }
  .hcol:hover .hbar, .tcol:hover .tbar { background: rgba(255,255,255,.55); }
  .hbar.top { background: linear-gradient(180deg, #ff6b8a, var(--accent)); }
  .hcol span { position: absolute; bottom: -18px; left: 0; font-size: 10px; color: var(--text-3); }
  .hours { margin-bottom: 18px; }
  .tbar { background: linear-gradient(180deg, rgba(255,255,255,.45), rgba(255,255,255,.18)); }
  .tlabels { display: flex; justify-content: space-between; font-size: 11px; color: var(--text-3); margin-top: 6px; }
  @keyframes grow { from { transform: scaleY(0); } }

  .tops { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin-top: 16px; }
  @media (max-width: 1100px) { .tops { grid-template-columns: 1fr; } .grid { grid-template-columns: 1fr; } }
  .list .h2 { margin-bottom: 10px; font-size: 17px; }
  .rk { display: grid; grid-template-columns: 22px 44px minmax(0, 1fr) auto; align-items: center; gap: 12px; width: 100%; padding: 7px 6px; border-radius: 12px; text-align: start; transition: background .15s; animation: rise .45s var(--ease) both; }
  .rk:hover { background: var(--glass-hover); }
  .pos { font-size: 20px; font-weight: 800; color: var(--text-3); text-align: center; }
  .rk:first-of-type .pos { color: var(--accent); }
  .rm { display: flex; flex-direction: column; min-width: 0; }
  .rt { font-weight: 600; font-size: 13px; }
  .rs { font-size: 12px; color: var(--text-2); }
  .rp { font-size: 12px; color: var(--text-2); font-variant-numeric: tabular-nums; }

  .empty { display: flex; flex-direction: column; align-items: center; text-align: center; gap: 10px; padding: 60px 20px; }
  .empty p { max-width: 420px; line-height: 1.5; margin: 0; }
  .orb { width: 84px; height: 84px; border-radius: 50%; display: grid; place-items: center; background: rgba(255,255,255,.1); border: 1px solid var(--stroke); margin-bottom: 8px; }
</style>
