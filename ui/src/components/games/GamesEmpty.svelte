<script lang="ts">
  import Gamepad from "~icons/solar/gamepad-bold";
  import EmptyState from "../chrome/EmptyState.svelte";

</script>

<EmptyState
  title="No games yet"
  detail="Games you clip show up here"
>
  {#snippet art()}
    <svg viewBox="0 0 320 200" class="absolute inset-0 size-full" fill="none" aria-hidden="true">
      <defs>
        <radialGradient id="games-glow" cx="50%" cy="50%" r="55%">
          <stop offset="0%" stop-color="var(--color-fg)" stop-opacity="0.07" />
          <stop offset="100%" stop-color="var(--color-fg)" stop-opacity="0" />
        </radialGradient>
        <linearGradient id="games-cover" x1="0" y1="0" x2="0.4" y2="1">
          <stop offset="0%" stop-color="var(--color-edge)" />
          <stop offset="100%" stop-color="var(--color-raised)" />
        </linearGradient>
      </defs>
      <ellipse cx="160" cy="100" rx="160" ry="100" fill="url(#games-glow)" />

      <g transform="rotate(-13 104 110)">
        <rect x="62" y="44" width="86" height="118" rx="13" class="fill-raised stroke-edge" stroke-width="1.5" />
        <circle cx="105" cy="88" r="18" class="fill-chip" />
        <rect x="76" y="132" width="44" height="6" rx="3" class="fill-chip" />
      </g>
      <g transform="rotate(13 216 110)">
        <rect x="172" y="44" width="86" height="118" rx="13" class="fill-raised stroke-edge" stroke-width="1.5" />
        <path d="M186 118 L210 90 L226 106 L244 84 L244 118 Z" class="fill-chip" />
        <rect x="186" y="132" width="36" height="6" rx="3" class="fill-chip" />
      </g>
      <g class="motion-safe:animate-[float_5s_ease-in-out_infinite]">
        <rect x="112" y="30" width="96" height="132" rx="14" fill="url(#games-cover)" class="stroke-edge" stroke-width="1.5" />
        <rect x="126" y="140" width="52" height="7" rx="3.5" class="fill-fg" opacity="0.85" />
        <rect x="126" y="151" width="32" height="5" rx="2.5" class="fill-fg" opacity="0.3" />
      </g>
    </svg>
    <div class="absolute top-[30px] left-1/2 grid h-[100px] w-24 -translate-x-1/2 place-items-center motion-safe:animate-[float_5s_ease-in-out_infinite]">
      <Gamepad class="size-11 text-fg opacity-90" />
    </div>
  {/snippet}
</EmptyState>
