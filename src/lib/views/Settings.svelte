<script lang="ts">
  import { fade } from "svelte/transition";
  import Header from "../components/Header.svelte";
  import { sections } from "../settings/sections";
  import { t } from "../i18n/index.svelte";

  let { section }: { section?: string } = $props();

  const tabs = sections.filter((s) => s.panels.length);
  // svelte-ignore state_referenced_locally
  let current = $state(tabs.some((t) => t.id === section) ? section! : tabs[0].id);
  const active = $derived(tabs.find((t) => t.id === current) ?? tabs[0]);
</script>

<Header title={t("settings.title")} />

<div class="tabs" role="tablist" aria-label={t("settings.title")}>
  {#each tabs as tab (tab.id)}
    <button class="tab" class:on={tab.id === current} role="tab" aria-selected={tab.id === current} onclick={() => (current = tab.id)}>
      <tab.icon size={15} strokeWidth={1.9} />
      <span>{t(tab.label)}</span>
    </button>
  {/each}
</div>

{#key current}
  <div class="panels" in:fade={{ duration: 180 }}>
    {#each active.panels as p}
      <section class="card">
        <h3 class="h2">{t(p.title)}</h3>
        <p.component />
      </section>
    {/each}
  </div>
{/key}

<style>
  .tabs {
    display: inline-flex; flex-wrap: wrap; gap: 4px;
    padding: 4px; margin-bottom: 18px;
    border-radius: 999px;
    background: rgba(0, 0, 0, .16);
    border: 1px solid var(--stroke-soft);
  }
  .tab {
    display: flex; align-items: center; gap: 7px;
    height: 34px; padding: 0 14px;
    border-radius: 999px;
    color: var(--text-2); font-size: 13px; font-weight: 600;
    transition: background .2s var(--ease), color .2s;
  }
  .tab:hover { color: var(--text); }
  .tab.on { background: rgba(255, 255, 255, .18); color: var(--text); box-shadow: 0 1px 0 rgba(255,255,255,.12) inset; }
  .panels { display: flex; flex-direction: column; gap: 14px; max-width: 780px; }
  .card {
    padding: 18px 20px 20px;
    border-radius: var(--radius-lg);
    background: rgba(0, 0, 0, .12);
    border: 1px solid var(--stroke-soft);
  }
  .card .h2 { margin-bottom: 6px; }
</style>
