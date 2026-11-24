<script lang="ts">
  import { appWindow, type ControlsOverlay } from "@lantharos/sabine";

  let system = $state(false);

  function place({ left, right }: ControlsOverlay) {
    system = left > 0 || right > 0;
  }

  appWindow.controlsOverlay().then(place);
  appWindow.onControlsOverlayChanged(place);
</script>

{#if !system}
  <div class="flex self-stretch" aria-hidden="true">
    <span class="grid w-[46px] place-items-center text-dust transition-colors hover:bg-white/[0.06] hover:text-bone">
      <svg viewBox="0 0 12 12" class="size-3"><path d="M2 6h8" stroke="currentColor" stroke-width="1.2" /></svg>
    </span>
    <span class="grid w-[46px] place-items-center text-dust transition-colors hover:bg-white/[0.06] hover:text-bone">
      <svg viewBox="0 0 12 12" class="size-3">
        <rect x="2.1" y="2.1" width="7.8" height="7.8" rx="1.6" fill="none" stroke="currentColor" stroke-width="1.2" />
      </svg>
    </span>
    <span class="grid w-[46px] place-items-center text-dust transition-colors hover:bg-[#c42b1c] hover:text-white">
      <svg viewBox="0 0 12 12" class="size-3"><path d="M2.5 2.5l7 7m0-7l-7 7" stroke="currentColor" stroke-width="1.2" /></svg>
    </span>
  </div>
{/if}
