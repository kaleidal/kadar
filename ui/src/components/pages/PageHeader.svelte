<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, detail, children }: { title: string; detail?: string; children?: Snippet } = $props();
</script>

<div class="flex items-end gap-4 pt-3 pb-1">
  <h1 class="font-display text-[34px] leading-none font-semibold tracking-[-0.02em]">{title}</h1>
  {#if detail}<span class="pb-[3px] text-[13.5px] text-dust tabular-nums">{detail}</span>{/if}
  {#if children}<div class="ml-auto">{@render children()}</div>{/if}
</div>
