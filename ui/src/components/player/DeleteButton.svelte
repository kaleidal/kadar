<script lang="ts">
  import { Trash2 } from "@lucide/svelte";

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
  class="flex h-8 items-center gap-2 rounded-lg px-2 text-[13px] font-medium transition-all duration-300 ease-snap {armed
    ? 'bg-[#e5484d] pr-3 text-white'
    : 'text-dust hover:bg-ash hover:text-bone'}"
  onclick={() => (armed ? ondelete() : (armed = true))}
  onmouseleave={() => (armed = false)}
>
  <Trash2 class="size-[17px]" strokeWidth={1.8} />
  {#if armed}<span>Move to trash</span>{/if}
</button>
