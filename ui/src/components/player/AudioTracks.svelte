<script lang="ts">
  import { Mic, MicOff, Volume2, VolumeX } from "@lucide/svelte";
  import type { NativeVideoAudioTrack } from "@lantharos/sabine";

  let {
    tracks,
    enabled,
    names,
    onchange,
  }: { tracks: NativeVideoAudioTrack[]; enabled: string[]; names: string[]; onchange: (enabled: string[]) => void } = $props();

  function toggle(track: NativeVideoAudioTrack) {
    onchange(enabled.includes(track.id) ? enabled.filter((id) => id !== track.id) : [...enabled, track.id]);
  }
</script>

<div class="flex shrink-0 gap-1" role="group" aria-label="Audio">
  {#each tracks as track, index (track.id)}
    {@const name = names[index] || track.label || `Track ${index + 1}`}
    {@const microphone = name === "Microphone"}
    {@const on = enabled.includes(track.id)}
    <button
      type="button"
      aria-pressed={on}
      class="flex items-center gap-2 rounded-full px-3 py-1.5 text-[12.5px] font-medium transition-colors {on
        ? 'bg-ash text-bone hover:bg-smoke'
        : 'text-dust hover:bg-coal hover:text-bone'}"
      onclick={() => toggle(track)}
    >
      {#if microphone}
        {#if on}<Mic class="size-[15px]" strokeWidth={1.8} />{:else}<MicOff class="size-[15px]" strokeWidth={1.8} />{/if}
      {:else if on}
        <Volume2 class="size-[15px]" strokeWidth={1.8} />
      {:else}
        <VolumeX class="size-[15px]" strokeWidth={1.8} />
      {/if}
      {name}
    </button>
  {/each}
</div>
