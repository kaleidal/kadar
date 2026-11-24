<script lang="ts">
  import type { NativeVideoTrack } from "@lantharos/sabine";

  let {
    tracks,
    names,
    onselect,
  }: { tracks: NativeVideoTrack[]; names: string[]; onselect: (track: NativeVideoTrack) => void } = $props();
</script>

<div class="flex shrink-0 rounded-full bg-coal p-[3px]" role="radiogroup" aria-label="Audio">
  {#each tracks as track, index (track.id)}
    <button
      type="button"
      role="radio"
      aria-checked={track.selected}
      class="rounded-full px-3 py-1 text-[12.5px] font-medium transition-colors {track.selected
        ? 'bg-smoke text-bone'
        : 'text-dust hover:text-bone'}"
      onclick={() => onselect(track)}
    >
      {names[index] || track.label || `Track ${index + 1}`}
    </button>
  {/each}
</div>
