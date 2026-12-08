<script lang="ts">
  import { appWindow, type ControlsOverlay } from "@lantharos/sabine";
  import { onMount } from "svelte";

  let system = $state(false);

  function place({ left, right }: ControlsOverlay) {
    system = left > 0 || right > 0;
  }

  onMount(() => {
    appWindow.controlsOverlay().then(place);
    return appWindow.onControlsOverlayChanged(place);
  });
</script>

{#snippet control(kind: "minimize" | "maximize" | "close")}
  <span
    class="grid w-[46px] place-items-center text-fg transition-colors duration-100 {kind === 'close'
      ? 'hover:bg-danger hover:text-on-danger'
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
