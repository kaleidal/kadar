<script lang="ts">
  import { fly } from "svelte/transition";
  import { problem } from "../../lib/report.svelte";

  $effect(() => {
    if (!problem.message) return;
    const timer = setTimeout(() => (problem.message = null), 5000);
    return () => clearTimeout(timer);
  });
</script>

{#if problem.message}
  <div
    class="pointer-events-none absolute inset-x-0 bottom-6 z-[60] flex justify-center"
    transition:fly={{ y: 12, duration: 260 }}
  >
    <p class="pointer-events-auto max-w-[520px] rounded-xl bg-edge px-4 py-2.5 text-[13.5px] shadow-2xl shadow-black/50">
      {problem.message}
    </p>
  </div>
{/if}
