<script lang="ts">
  import { Check } from "@lucide/svelte";
  import { i18n, LANGUAGES, setLang, t, type Lang } from "../i18n/index.svelte";
  import { ui } from "../store.svelte";

  const current = $derived(LANGUAGES.find((l) => l.code === i18n.lang)!);

  function pick(code: Lang) {
    if (code === i18n.lang) return;
    setLang(code);
    ui.toast(t("language.changed"));
  }
</script>

<p class="sub">{t("language.text")}</p>
<p class="now">{t("language.current")} <b>{current.name}</b></p>

<div class="langs" role="radiogroup" aria-label={t("settings.language")}>
  {#each LANGUAGES as l (l.code)}
    <button class="lang" class:on={l.code === i18n.lang} role="radio" aria-checked={l.code === i18n.lang} lang={l.code} dir={l.rtl ? "rtl" : "ltr"} onclick={() => pick(l.code)}>
      <span class="native">{l.name}</span>
      <span class="en" dir="auto">{t(`language.name.${l.code}`)}</span>
      {#if l.code === i18n.lang}<span class="tick"><Check size={14} strokeWidth={2.4} /></span>{/if}
    </button>
  {/each}
</div>

<style>
  .sub { margin: 0; max-width: 560px; line-height: 1.5; }
  .now { margin: 10px 0 0; font-size: 13px; color: var(--text-2); }
  .now b { color: var(--text); font-weight: 650; }
  .langs { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 10px; margin-top: 14px; }
  .lang {
    position: relative; display: flex; flex-direction: column; align-items: flex-start; gap: 3px;
    padding: 12px 14px; border-radius: 16px; text-align: start;
    background: rgba(0,0,0,.14); border: 1px solid var(--stroke-soft);
    transition: background .2s, border-color .2s, transform .25s var(--spring);
  }
  .lang:hover { background: rgba(255,255,255,.08); transform: translateY(-1px); }
  .lang.on { border-color: rgba(255,255,255,.55); background: rgba(255,255,255,.12); }
  .native { font-size: 15px; font-weight: 650; }
  .en { font-size: 12px; color: var(--text-2); }
  .tick { position: absolute; top: 10px; inset-inline-end: 10px; width: 22px; height: 22px; border-radius: 50%; display: grid; place-items: center; background: var(--accent); }
</style>
