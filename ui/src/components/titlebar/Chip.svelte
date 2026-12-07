<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    art,
    onclick,
    disabled = false,
    label,
    active = false,
    children,
  }: { art: boolean; onclick?: () => void; disabled?: boolean; label?: string; active?: boolean; children: Snippet } = $props();
</script>

<button
  type="button"
  aria-label={label}
  class="no-drag relative flex h-9 shrink-0 items-center gap-2.5 rounded-[10px] px-3 text-[14px] font-normal whitespace-nowrap transition-colors duration-150 disabled:opacity-60 {art
    ? `text-white [text-shadow:0_1px_3px_rgb(0_0_0/0.6)] ${active ? 'bg-black/45 backdrop-blur-md' : 'enabled:hover:bg-black/35 enabled:hover:backdrop-blur-md'}`
    : `text-fg ${active ? 'bg-raised' : 'enabled:hover:bg-raised'}`} {onclick ? '' : 'pointer-events-none'}"
  {disabled}
  {onclick}
>
  {@render children()}
</button>
