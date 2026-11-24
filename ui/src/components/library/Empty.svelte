<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";

  const line = $derived(
    clipper.settings?.capture === "games" && !clipper.state.game ? `Open a game, then press ${clipper.saveKey} to save the last minute` : "Saves the last minute",
  );
</script>

<div class="grid h-full place-items-center pb-16">
  <div class="flex flex-col items-center text-center">
    <kbd
      class="grid h-24 min-w-24 place-items-center rounded-[22px] bg-coal px-6 font-display {clipper.saveKey.length > 3
        ? 'text-[28px]'
        : 'text-[38px]'} font-semibold text-bone shadow-[inset_0_-5px_0_0_var(--color-ink),inset_0_1px_0_0_rgb(255_255_255/0.06)]"
    >
      {clipper.saveKey}
    </kbd>
    <p class="mt-6 font-display text-[22px] font-medium tracking-[-0.01em]">{line}</p>
  </div>
</div>
