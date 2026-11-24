<script lang="ts">
  let { checked, label, onchange }: { checked: boolean; label: string; onchange: (checked: boolean) => void } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="relative h-[26px] w-[46px] rounded-full transition-colors duration-300 ease-snap {checked ? 'bg-signal' : 'bg-smoke'}"
  onclick={() => onchange(!checked)}
>
  <span
    class="absolute top-[3px] left-[3px] size-5 rounded-full bg-bone shadow-md shadow-black/30 transition-transform duration-300 ease-snap {checked
      ? 'translate-x-5'
      : ''}"
  ></span>
</button>
