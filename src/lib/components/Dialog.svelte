<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { ui } from "../store.svelte";
  import { t, tn } from "../i18n/index.svelte";

  let value = $state("");
  let input = $state<HTMLInputElement>();
  $effect(() => {
    if (ui.dialog) {
      value = ui.dialog.value;
      queueMicrotask(() => input?.select());
    }
  });
  function close(ok: boolean) {
    const d = ui.dialog;
    if (!d) return;
    ui.dialog = null;
    if (!ok) return d.resolve(null);
    d.resolve(d.kind === "prompt" ? value.trim() || null : "ok");
  }
</script>

{#if ui.dialog}
  <div class="veil" transition:fade={{ duration: 150 }} onpointerdown={(e) => e.target === e.currentTarget && close(false)} role="presentation">
    <form
      class="dlg glass glass-edge"
      transition:scale={{ start: 0.92, duration: 220 }}
      onsubmit={(e) => { e.preventDefault(); close(true); }}
    >
      <h3>{ui.dialog.title}</h3>
      {#if ui.dialog.text}<p>{ui.dialog.text}</p>{/if}
      {#if ui.dialog.kind === "prompt"}
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:this={input} bind:value autofocus onkeydown={(e) => e.key === "Escape" && close(false)} />
      {/if}
      <div class="btns">
        <button type="button" class="pill-btn" onclick={() => close(false)}>{t("action.cancel")}</button>
        <button type="submit" class="pill-btn primary">{ui.dialog.okLabel ?? (ui.dialog.kind === "prompt" ? t("action.ok") : t("action.delete"))}</button>
      </div>
    </form>
  </div>
{/if}

<style>
  .veil { position: fixed; inset: 0; z-index: 90; background: rgba(0,0,0,.35); display: grid; place-items: center; }
  .dlg { width: 380px; padding: 24px; border-radius: 26px; background: rgba(60,60,72,.6); }
  h3 { margin: 0 0 6px; font-size: 18px; }
  p { margin: 0 0 4px; color: var(--text-2); font-size: 13px; white-space: pre-line; word-break: break-all; }
  input {
    width: 100%; height: 42px; margin-top: 12px; padding: 0 14px;
    border-radius: 12px; border: 0; outline: 0;
    background: rgba(0,0,0,.25); box-shadow: inset 0 1px 2px rgba(0,0,0,.3);
  }
  input:focus { box-shadow: inset 0 1px 2px rgba(0,0,0,.3), 0 0 0 2px rgba(255,255,255,.25); }
  .btns { display: flex; justify-content: flex-end; gap: 8px; margin-top: 20px; }
</style>
