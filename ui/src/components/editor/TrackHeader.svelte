<script lang="ts">
  import Mic from "~icons/solar/microphone-bold";
  import MicOff from "~icons/solar/microphone-off-bold";
  import Volume2 from "~icons/solar/volume-loud-bold";
  import VolumeX from "~icons/solar/volume-cross-bold";
  import VolumeSlider from "./VolumeSlider.svelte";

  let { name, volume, onchange, ondone }: { name: string; volume: number; onchange: (volume: number) => void; ondone: () => void } =
    $props();

  let before = 1;
  const microphone = $derived(name === "Microphone");
  const muted = $derived(volume === 0);

  function toggle() {
    if (muted) onchange(before || 1);
    else {
      before = volume;
      onchange(0);
    }
    ondone();
  }
</script>

<div class="flex h-full items-center gap-2 pr-3 pl-1">
  <button
    type="button"
    aria-label={muted ? `Unmute ${name}` : `Mute ${name}`}
    aria-pressed={!muted}
    class="grid size-7 shrink-0 place-items-center rounded-md transition-colors hover:bg-chip {muted ? 'text-muted' : 'text-fg'}"
    onclick={toggle}
  >
    {#if microphone}
      {#if muted}<MicOff class="size-[15px]" />{:else}<Mic class="size-[15px]" />{/if}
    {:else if muted}
      <VolumeX class="size-[15px]" />
    {:else}
      <Volume2 class="size-[15px]" />
    {/if}
  </button>
  <div class="flex min-w-0 flex-col gap-0.5">
    <span class="truncate text-[12px] font-medium {muted ? 'text-muted' : ''}">{name}</span>
    <VolumeSlider value={volume} label="{name} volume" {onchange} {ondone} />
  </div>
</div>
