<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    onclick,
    label,
    active = false,
    children,
  }: { onclick: () => void; label?: string; active?: boolean; children: Snippet } = $props();
</script>

<button
  type="button"
  aria-label={label}
  class="no-drag relative flex h-9 shrink-0 items-center gap-2.5 rounded-[10px] px-3 text-[14px] font-normal whitespace-nowrap text-fg transition-colors duration-150 {active
    ? 'bg-raised'
    : 'hover:bg-raised'}"
  {onclick}
>
  {@render children()}
</button>
