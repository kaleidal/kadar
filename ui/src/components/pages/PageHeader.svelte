<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, detail, children }: { title: string; detail?: string; children?: Snippet } = $props();
</script>

<div class="flex items-baseline gap-3">
  <h2 class="text-[21px] leading-none font-bold tracking-[-0.01em]">{title}</h2>
  {#if detail}<span class="text-[13px] font-medium text-muted tabular-nums">{detail}</span>{/if}
  {#if children}<div class="ml-auto">{@render children()}</div>{/if}
</div>
