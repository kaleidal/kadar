<script lang="ts">
  import type { Snippet } from "svelte";

  let { label, hint, children }: { label: string; hint?: string; children?: Snippet } = $props();
</script>

<div class="flex min-h-[64px] items-center gap-8 px-5 py-3.5">
  <div class="min-w-0 flex-1">
    <p class="text-[14.5px] font-medium">{label}</p>
    {#if hint}<p class="mt-0.5 text-[13px] break-words text-muted">{hint}</p>{/if}
  </div>
  {#if children}<div class="shrink-0">{@render children()}</div>{/if}
</div>
