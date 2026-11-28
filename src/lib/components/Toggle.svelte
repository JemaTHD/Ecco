<script lang="ts">
  let { checked, label, onchange }: { checked: boolean; label: string; onchange: (v: boolean) => void } = $props();
</script>

<button class="toggle" class:on={checked} role="switch" aria-checked={checked} aria-label={label} onclick={() => onchange(!checked)}>
  <span class="knob"></span>
</button>

<style>
  .toggle {
    position: relative; flex-shrink: 0;
    width: 46px; height: 28px; border-radius: 999px;
    background: rgba(255, 255, 255, .16);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, .3);
    transition: background .25s var(--ease);
  }
  .toggle.on { background: var(--accent); }
  .knob {
    position: absolute; top: 3px; left: 3px;
    width: 22px; height: 22px; border-radius: 50%;
    background: #fff;
    box-shadow: 0 2px 6px rgba(0, 0, 0, .35);
    transition: transform .3s var(--spring);
  }
  .on .knob { transform: translateX(18px); }
  .toggle:active .knob { width: 26px; }
  .on:active .knob { transform: translateX(14px); }
</style>
