<script lang="ts">
  import type { Component, Snippet } from "svelte";

  let {
    id,
    title,
    detail,
    icon: Icon,
    children,
  }: { id: string; title: string; detail?: string; icon: Component<{ class?: string }>; children: Snippet } = $props();
</script>

<section {id} data-section class="scroll-mt-6">
  <div class="mb-2.5 flex items-center gap-2.5 px-1">
    <Icon class="size-[18px] text-muted" />
    <h3 class="text-[16px] font-semibold tracking-[-0.005em]">{title}</h3>
    {#if detail}<span class="text-[13px] text-muted">· {detail}</span>{/if}
  </div>
  <div class="divide-y divide-edge/50 overflow-hidden rounded-[14px] bg-raised">
    {@render children()}
  </div>
</section>
