<script lang="ts">
  import { fly } from "svelte/transition";
  import { library } from "../../lib/library.svelte";

  $effect(() => {
    if (!library.error) return;
    const timer = setTimeout(() => (library.error = null), 5000);
    return () => clearTimeout(timer);
  });
</script>

{#if library.error}
  <div
    class="pointer-events-none absolute inset-x-0 bottom-6 flex justify-center"
    transition:fly={{ y: 12, duration: 260 }}
  >
    <p class="pointer-events-auto max-w-[520px] rounded-xl bg-smoke px-4 py-2.5 text-[13.5px] shadow-2xl shadow-black/50">
      {library.error}
    </p>
  </div>
{/if}
