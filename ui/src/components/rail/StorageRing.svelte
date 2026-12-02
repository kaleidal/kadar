<script lang="ts">
  import Cloud from "~icons/solar/cloud-bold";
  import { size } from "../../lib/format";

  const RADIUS = 21;
  const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

  let { used, limit, onclick }: { used: number; limit: number; onclick: () => void } = $props();

  const share = $derived(Math.min(1, used / limit));
</script>

<button
  type="button"
  aria-label="{size(used)} of {size(limit)} in the cloud"
  class="group relative grid size-[50px] place-items-center text-fg"
  {onclick}
>
  <svg viewBox="0 0 50 50" class="absolute inset-0 -rotate-90" aria-hidden="true">
    <circle cx="25" cy="25" r={RADIUS} fill="none" class="stroke-chip" stroke-width="4" />
    <circle
      cx="25"
      cy="25"
      r={RADIUS}
      fill="none"
      class="transition-[stroke-dasharray] duration-500 ease-snap {share > 0.9 ? 'stroke-live' : 'stroke-accent'}"
      stroke-width="4"
      stroke-linecap="round"
      stroke-dasharray="{share * CIRCUMFERENCE} {CIRCUMFERENCE}"
    />
  </svg>
  <Cloud class="size-5" />
  <span
    class="pointer-events-none absolute left-[calc(100%+12px)] z-20 -translate-x-1 rounded-[10px] bg-edge px-2.5 py-1.5 text-[12.5px] font-semibold whitespace-nowrap text-fg opacity-0 shadow-xl shadow-black/40 transition-all duration-200 ease-snap group-hover:translate-x-0 group-hover:opacity-100"
  >
    {size(used)} of {size(limit)}
  </span>
</button>
