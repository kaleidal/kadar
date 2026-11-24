<script lang="ts">
  import { library } from "../../lib/library.svelte";
</script>

<div class="grid h-full place-items-center pb-16">
  <div class="flex flex-col items-center text-center">
    <kbd
      class="grid size-24 place-items-center rounded-[22px] bg-coal font-display text-[38px] font-semibold text-bone shadow-[inset_0_-5px_0_0_var(--color-ink),inset_0_1px_0_0_rgb(255_255_255/0.06)]"
    >
      F8
    </kbd>
    <p class="mt-6 font-display text-[22px] font-medium tracking-[-0.01em]">Saves the last minute</p>
    {#if !library.recording}
      <button
        type="button"
        class="mt-5 h-9 rounded-full bg-signal px-5 text-[14px] font-semibold text-ink transition-colors hover:bg-ember"
        onclick={() => library.start()}
      >
        Start recording
      </button>
    {/if}
  </div>
</div>
