<script lang="ts">
  import { FolderPlus } from "@lucide/svelte";
  import { lib } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";
  let { title, text }: { title?: string; text?: string } = $props();
</script>

<div class="empty">
  <div class="orb"><FolderPlus size={34} strokeWidth={1.5} /></div>
  <h2 class="h2">{title ?? t("empty.title")}</h2>
  <p class="sub">{text ?? t("empty.text")}</p>
  <button class="pill-btn primary" onclick={() => lib.addFolders()}><FolderPlus size={16} /> {t("empty.addFolder")}</button>
</div>

<style>
  .empty { display: flex; flex-direction: column; align-items: center; text-align: center; gap: 10px; padding: 80px 20px; }
  .orb { width: 84px; height: 84px; border-radius: 50%; display: grid; place-items: center; background: rgba(255,255,255,.1); border: 1px solid var(--stroke); margin-bottom: 8px; animation: float 4s ease-in-out infinite alternate; }
  p { max-width: 380px; margin: 0 0 10px; line-height: 1.5; }
  @keyframes float { to { transform: translateY(-6px); } }
</style>
