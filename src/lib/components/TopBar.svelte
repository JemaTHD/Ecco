<script lang="ts">
  import { ChevronLeft, Search, X } from "@lucide/svelte";
  import { ui } from "../store.svelte";
  import WindowControls from "./WindowControls.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let input: HTMLInputElement;

  // Lyrics and coverflow are overlays on top of the view, so Back closes them first.
  const overlay = $derived(ui.lyricsOpen || ui.flowOpen);
  function goBack() {
    if (overlay) { ui.lyricsOpen = false; ui.flowOpen = false; }
    else ui.back();
  }

  function onInput() {
    if (ui.search && ui.view.name !== "search") {
      const q = ui.search;
      ui.go({ name: "search" });
      ui.search = q;
    }
  }

  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
      e.preventDefault();
      input?.focus();
      input?.select();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<header class="top" data-tauri-drag-region>
  <button class="icon-btn filled" aria-label={t("shortcut.back")} disabled={!overlay && !ui.canBack} onclick={goBack}>
    <ChevronLeft size={18} class="flip-rtl" />
  </button>

  <label class="search">
    <Search size={15} />
    <input
      bind:this={input}
      bind:value={ui.search}
      oninput={onInput}
      onkeydown={(e) => e.key === "Escape" && ((ui.search = ""), input.blur())}
      placeholder={t("search.placeholder")}
      spellcheck="false"
    />
    {#if ui.search}
      <button class="clear" aria-label={t("action.clear")} onclick={() => (ui.search = "")}><X size={13} /></button>
    {/if}
  </label>

  <div class="spacer" data-tauri-drag-region></div>

  <!-- macOS-style window buttons instead of the Windows ones (top right) -->
  <div class="win"><WindowControls /></div>

</header>

<style>
  .top {
    height: 64px;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 18px 0 26px;
    flex-shrink: 0;
    position: relative;
    z-index: 26;
  }
  .icon-btn:disabled { opacity: .35; pointer-events: none; }
  .search {
    display: flex; align-items: center; gap: 10px;
    width: min(460px, 50%);
    height: 36px;
    padding: 0 14px;
    border-radius: 999px;
    background: rgba(0,0,0,.18);
    box-shadow: inset 0 1px 2px rgba(0,0,0,.25), 0 1px 0 rgba(255,255,255,.08);
    color: var(--text-2);
    transition: background .2s, box-shadow .2s;
  }
  .search:focus-within { background: rgba(0,0,0,.28); box-shadow: inset 0 1px 2px rgba(0,0,0,.25), 0 0 0 2px rgba(255,255,255,.18); }
  input { flex: 1; border: 0; outline: 0; background: none; min-width: 0; color: var(--text); }
  input::placeholder { color: var(--text-3); }
  .clear { display: grid; place-items: center; width: 20px; height: 20px; border-radius: 50%; background: rgba(255,255,255,.18); }
  .spacer { flex: 1; align-self: stretch; }
  .win { align-self: flex-start; padding-top: 10px; }
</style>
