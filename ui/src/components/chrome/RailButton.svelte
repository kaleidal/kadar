<script lang="ts">
  import type { Snippet } from "svelte";

  let { label, active, onclick, children }: { label: string; active: boolean; onclick: () => void; children: Snippet } = $props();
</script>

<button
  type="button"
  aria-label={label}
  aria-current={active ? "page" : undefined}
  class="group relative grid size-11 place-items-center rounded-xl transition-colors duration-200 {active
    ? 'bg-ash text-bone'
    : 'text-dust hover:bg-coal hover:text-bone'}"
  {onclick}
>
  <span
    class="absolute top-1/2 -left-3 h-5 w-[3px] -translate-y-1/2 rounded-full bg-signal transition-all duration-300 ease-snap {active
      ? 'opacity-100'
      : 'scale-y-0 opacity-0'}"
  ></span>
  {@render children()}
  <span
    class="pointer-events-none absolute left-[calc(100%+10px)] z-20 rounded-lg bg-smoke px-2.5 py-1 text-[12.5px] font-medium whitespace-nowrap text-bone opacity-0 shadow-xl shadow-black/40 transition-all duration-200 ease-snap group-hover:translate-x-0 group-hover:opacity-100 -translate-x-1"
  >
    {label}
  </span>
</button>
