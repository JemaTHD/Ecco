<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { ui } from "../store.svelte";
  import { iconSrc } from "../appicons";
  import { invoke } from "../api";
  import { t, tn } from "../i18n/index.svelte";

  let version = $state("");
  import("@tauri-apps/api/app").then((m) => m.getVersion()).then((v) => (version = v)).catch(() => {});

  let checking = $state(false);
  async function checkUpdate() {
    checking = true;
    try {
      const u = await invoke<{ version: string; path: string } | null>("check_update");
      if (!u) { ui.toast(t("update.upToDate")); return; }
      if (await ui.confirm(t("update.confirm", { version: u.version }), t("update.confirmText"), t("update.install"))) {
        await invoke("install_update", { path: u.path });
      }
    } catch (e) {
      ui.toast(String(e));
    } finally {
      checking = false;
    }
  }
</script>

<div class="about">
  <img src={iconSrc(ui.appIcon)} alt="" />
  <div class="m">
    <div class="n">Ecco</div>
    <div class="sub">{version ? t("about.version", { version }) : t("about.versionUnknown")}</div>
  </div>
  <button class="pill-btn" onclick={checkUpdate} disabled={checking}>
    <RefreshCw size={14} class={checking ? "spin" : ""} /> {checking ? t("update.checking") : t("update.check")}
  </button>
</div>
<p class="sub note">{t("update.note")}</p>

<style>
  .about { display: flex; align-items: center; gap: 14px; }
  .about img { width: 52px; height: 52px; filter: drop-shadow(0 6px 12px rgba(0,0,0,.35)); }
  .m { flex: 1; min-width: 0; }
  .n { font-size: 17px; font-weight: 700; }
  .note { margin: 14px 0 0; }
  .about :global(.spin) { animation: spin 1s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  button:disabled { opacity: .5; pointer-events: none; }
</style>
