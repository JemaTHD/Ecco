<script lang="ts">
  import Toggle from "../components/Toggle.svelte";
  import { audio } from "../audio.svelte";
  import { t, tn } from "../i18n/index.svelte";
</script>

<div class="row">
  <p class="sub">{t("gapless.text")}</p>
  <Toggle checked={audio.gapless} label={t("settings.gapless")} onchange={(v) => audio.setGapless(v)} />
</div>

<style>
  .row { display: flex; align-items: center; gap: 24px; justify-content: space-between; }
  .row .sub { margin: 0; max-width: 560px; line-height: 1.5; }
</style>
