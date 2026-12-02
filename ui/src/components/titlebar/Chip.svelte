<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    art,
    onclick,
    disabled = false,
    label,
    children,
  }: { art: boolean; onclick?: () => void; disabled?: boolean; label?: string; children: Snippet } = $props();
</script>

<button
  type="button"
  aria-label={label}
  class="no-drag relative flex h-10 shrink-0 items-center gap-2.5 rounded-[14px] px-3.5 text-[13.5px] font-semibold whitespace-nowrap transition-colors duration-150 disabled:opacity-60 {art
    ? 'bg-black/40 text-white backdrop-blur-md enabled:hover:bg-black/55'
    : 'bg-raised text-fg enabled:hover:bg-chip'} {onclick ? '' : 'pointer-events-none'}"
  {disabled}
  {onclick}
>
  {@render children()}
</button>
