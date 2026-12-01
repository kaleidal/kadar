<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { scale } from "svelte/transition";
  import type { Clip } from "../../bindings";
  import { clock, duration } from "../../lib/format";
  import { navigation } from "../../lib/navigation.svelte";
  import Mark from "../chrome/Mark.svelte";

  let { clip, showGame }: { clip: Clip; showGame: boolean } = $props();

  const length = $derived(clip.edit ? clip.edit.segments.reduce((total, segment) => total + segment.end - segment.start, 0) : clip.duration);
</script>

<button
  type="button"
  class="group block w-full text-left"
  onclick={() => navigation.open(clip)}
  in:scale={{ start: 0.94, duration: 420, opacity: 0 }}
>
  <div class="relative aspect-video overflow-hidden rounded-[10px] bg-coal">
    {#if clip.thumbnail}
      <img
        src={fileUrl(clip.thumbnail)}
        alt=""
        class="size-full object-cover brightness-[0.92] transition duration-500 ease-snap group-hover:scale-[1.035] group-hover:brightness-105"
        draggable="false"
      />
    {:else}
      <div class="grid size-full place-items-center">
        <Mark class="size-9 opacity-25 grayscale" />
      </div>
    {/if}
    <span class="absolute right-2 bottom-2 flex items-center gap-1.5 rounded-md bg-black/60 px-1.5 py-[1px] text-[12px] font-medium tabular-nums backdrop-blur-md">
      {#if clip.recording}
        <span class="size-1.5 rounded-full bg-signal"></span>
      {/if}
      {duration(length)}
    </span>
    {#if clip.edit && clip.duration > 0}
      {#each clip.edit.segments as segment, index (index)}
        <span
          class="absolute bottom-0 h-[3px] rounded-full bg-signal"
          style:left="{(segment.start / clip.duration) * 100}%"
          style:width="{((segment.end - segment.start) / clip.duration) * 100}%"
        ></span>
      {/each}
    {/if}
  </div>
  <div class="mt-2.5 flex items-baseline gap-3 px-0.5">
    <span class="min-w-0 flex-1 truncate text-[14px] font-medium">{clip.name}</span>
    <span class="shrink-0 text-[12.5px] text-dust tabular-nums">{clock(clip.recordedAt)}</span>
  </div>
  {#if showGame && clip.game}
    <span class="mt-0.5 block truncate px-0.5 text-[12.5px] text-dust">{clip.game.name}</span>
  {/if}
</button>
