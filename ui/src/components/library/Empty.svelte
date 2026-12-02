<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";

  const line = $derived.by(() => {
    if (!clipper.saveBound) return `Another app uses ${clipper.saveKey}, pick a key in Settings`;
    return clipper.settings?.capture === "games" && !clipper.state.game
      ? `Open a game, then press ${clipper.saveKey} to save the last minute`
      : "Saves the last minute";
  });
</script>

<div class="grid h-full place-items-center pb-16">
  <div class="flex flex-col items-center text-center">
    <kbd
      class="grid h-24 min-w-24 place-items-center rounded-[22px] bg-raised px-6 {clipper.saveKey.length > 3
        ? 'text-[28px]'
        : 'text-[38px]'} font-semibold {clipper.saveBound ? 'text-fg' : 'text-muted'} shadow-[inset_0_-5px_0_0_var(--color-panel),inset_0_1px_0_0_color-mix(in_oklab,var(--color-fg)_6%,transparent)]"
    >
      {clipper.saveKey}
    </kbd>
    <p class="mt-6 text-[22px] font-medium tracking-[-0.01em]">{line}</p>
  </div>
</div>
