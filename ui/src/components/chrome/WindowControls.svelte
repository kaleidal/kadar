<script lang="ts">
  import { appWindow, type ControlsOverlay } from "@lantharos/sabine";

  let system = $state(false);

  function place({ left, right }: ControlsOverlay) {
    system = left > 0 || right > 0;
  }

  appWindow.controlsOverlay().then(place);
  appWindow.onControlsOverlayChanged(place);
</script>

{#snippet control(kind: "minimize" | "maximize" | "close")}
  <span class="group grid w-[34px] place-items-center">
    <span
      class="grid size-[28px] place-items-center rounded-full text-dust transition-colors duration-150 group-hover:text-bone {kind === 'close'
        ? 'group-hover:bg-[#e5484d] group-hover:text-white'
        : 'group-hover:bg-ash'}"
    >
      <svg viewBox="0 0 12 12" class="size-[13px]" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
        {#if kind === "minimize"}
          <path d="M2.5 6h7" />
        {:else if kind === "maximize"}
          <rect x="2.5" y="2.5" width="7" height="7" rx="2" />
        {:else}
          <path d="M3 3l6 6m0-6L3 9" />
        {/if}
      </svg>
    </span>
  </span>
{/snippet}

{#if !system}
  <div class="flex self-stretch" aria-hidden="true">
    {@render control("minimize")}
    {@render control("maximize")}
    {@render control("close")}
  </div>
{/if}
