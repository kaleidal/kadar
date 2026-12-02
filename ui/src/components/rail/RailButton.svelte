<script lang="ts">
  import type { Snippet } from "svelte";

  let { label, active, onclick, children }: { label: string; active: boolean; onclick: () => void; children: Snippet } = $props();
</script>

<button
  type="button"
  aria-label={label}
  aria-current={active ? "page" : undefined}
  class="group relative grid size-[50px] place-items-center rounded-2xl transition-colors duration-200 {active
    ? 'bg-chip text-fg'
    : 'text-muted hover:bg-raised hover:text-fg'}"
  {onclick}
>
  {@render children()}
  <span
    class="pointer-events-none absolute left-[calc(100%+12px)] z-20 -translate-x-1 rounded-[10px] bg-edge px-2.5 py-1.5 text-[12.5px] font-semibold whitespace-nowrap text-fg opacity-0 shadow-xl shadow-black/40 transition-all duration-200 ease-snap group-hover:translate-x-0 group-hover:opacity-100"
  >
    {label}
  </span>
</button>
