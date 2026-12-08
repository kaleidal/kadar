<script lang="ts">
  let { checked, label, onchange }: { checked: boolean; label: string; onchange: (checked: boolean) => void } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="flex h-[38px] w-[64px] rounded-[10px] bg-panel p-[3px]"
  onclick={() => onchange(!checked)}
>
  <span class="h-full w-[29px] rounded-[8px] transition duration-300 ease-snap {checked ? 'translate-x-[29px] bg-accent' : 'bg-edge'}"></span>
</button>
