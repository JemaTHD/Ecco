<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { Sparkles } from "@lucide/svelte";
  import { invoke } from "../api";
  import { player } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  interface Update { version: string; path: string; attempted: boolean }

  let update = $state<Update | null>(null);
  let dismissed = $state("");
  let installing = $state(false);
  let error = $state("");

  async function install() {
    if (!update || installing) return;
    installing = true;
    error = "";
    try {
      // The app closes, the installer runs by itself and restarts Ecco.
      await invoke("install_update", { path: update.path });
    } catch (e) {
      error = String(e);
      installing = false;
    }
  }

  async function check(atLaunch: boolean) {
    const u = await invoke<Update | null>("check_update").catch(() => null);
    if (!u || u.version === dismissed) return;
    update = u;
    // At launch (nothing is playing yet), install right away.
    // A version that already failed to install is never retried automatically.
    if (atLaunch && !u.attempted && !player.playing) setTimeout(install, 1200);
  }

  onMount(() => {
    check(true);
    const timer = setInterval(() => check(false), 120_000);
    return () => clearInterval(timer);
  });
</script>

{#if update && update.version !== dismissed}
  <div class="upd glass glass-edge" transition:fly={{ y: -20, duration: 320, opacity: 0 }}>
    <Sparkles size={16} />
    <span>
      {#if installing}{t("update.installing", { version: update.version })}
      {:else if error}{t("update.failed", { error })}
      {:else}{t("update.ready", { version: update.version })}{/if}
    </span>
    {#if !installing}
      <button class="pill-btn primary" onclick={install}>{t("update.install")}</button>
      <button class="pill-btn" onclick={() => update && (dismissed = update.version)}>{t("update.later")}</button>
    {/if}
  </div>
{/if}

<style>
  .upd {
    position: fixed; top: 18px; left: 50%; translate: -50% 0; z-index: 900;
    display: flex; align-items: center; gap: 12px;
    padding-block: 8px; padding-inline: 16px 8px; border-radius: 999px;
    background: rgba(40, 40, 52, .82);
    font-size: 13px; font-weight: 600;
    box-shadow: 0 20px 40px -16px rgba(0,0,0,.6);
  }
  .upd span { max-width: 460px; }
  .upd :global(svg) { color: var(--accent); flex-shrink: 0; }
</style>
