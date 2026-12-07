<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    detail,
    art,
    children,
  }: { title: string; detail: string; art: Snippet; children?: Snippet } = $props();
</script>

<div class="grid h-full place-items-center px-8 pb-12">
  <div class="flex max-w-[440px] flex-col items-center text-center">
    <div class="relative h-[200px] w-[320px]">
      {@render art()}
    </div>
    <h2 class="mt-7 text-[22px] font-semibold tracking-[-0.015em]">{title}</h2>
    <p class="mt-2 text-[14.5px] leading-relaxed text-muted">{detail}</p>
    {#if children}
      <div class="mt-6 flex flex-wrap items-center justify-center gap-2">{@render children()}</div>
    {/if}
  </div>
</div>
