<script lang="ts">
  import Trash2 from "~icons/solar/trash-bin-minimalistic-bold";

  let { ondelete }: { ondelete: () => void } = $props();

  let armed = $state(false);

  $effect(() => {
    if (!armed) return;
    const timer = setTimeout(() => (armed = false), 3000);
    return () => clearTimeout(timer);
  });
</script>

<button
  type="button"
  aria-label="Move to trash"
  class="flex h-10 items-center gap-2 rounded-[14px] px-2 text-[13.5px] font-semibold transition-all duration-300 ease-snap {armed
    ? 'bg-danger pr-3 text-on-danger'
    : 'text-muted hover:bg-chip hover:text-fg'}"
  onclick={() => (armed ? ondelete() : (armed = true))}
  onmouseleave={() => (armed = false)}
>
  <Trash2 class="size-[17px]" />
  {#if armed}<span>Move to trash</span>{/if}
</button>
