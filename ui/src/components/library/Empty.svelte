<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";

  const line = $derived(
    clipper.settings?.capture === "games" && !clipper.state.game ? "Open a game, then press F8 to save the last minute" : "Saves the last minute",
  );
</script>

<div class="grid h-full place-items-center pb-16">
  <div class="flex flex-col items-center text-center">
    <kbd
      class="grid size-24 place-items-center rounded-[22px] bg-coal font-display text-[38px] font-semibold text-bone shadow-[inset_0_-5px_0_0_var(--color-ink),inset_0_1px_0_0_rgb(255_255_255/0.06)]"
    >
      F8
    </kbd>
    <p class="mt-6 font-display text-[22px] font-medium tracking-[-0.01em]">{line}</p>
  </div>
</div>
