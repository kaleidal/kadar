<script lang="ts">
  import { appWindow, type ControlsOverlay } from "@lantharos/sabine";

  let { art }: { art: boolean } = $props();

  let system = $state(false);

  function place({ left, right }: ControlsOverlay) {
    system = left > 0 || right > 0;
  }

  appWindow.controlsOverlay().then(place);
  appWindow.onControlsOverlayChanged(place);
</script>

{#snippet control(kind: "minimize" | "maximize" | "close")}
  <span
    class="grid w-[46px] place-items-center transition-colors duration-100 {art ? 'text-white' : 'text-fg'} {kind === 'close'
      ? 'hover:bg-[#c42b1c] hover:text-white'
      : art
        ? 'hover:bg-white/10'
        : 'hover:bg-fg/8'}"
  >
    <svg viewBox="0 0 10 10" class="size-2.5" fill="none" stroke="currentColor" stroke-width="1" shape-rendering="crispEdges">
      {#if kind === "minimize"}
        <path d="M0 5.5h10" />
      {:else if kind === "maximize"}
        <rect x="0.5" y="0.5" width="9" height="9" rx="1" shape-rendering="geometricPrecision" />
      {:else}
        <path d="M0.5 0.5l9 9m0-9l-9 9" shape-rendering="geometricPrecision" />
      {/if}
    </svg>
  </span>
{/snippet}

{#if !system}
  <div class="relative flex self-stretch" aria-hidden="true">
    {@render control("minimize")}
    {@render control("maximize")}
    {@render control("close")}
  </div>
{/if}
