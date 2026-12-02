<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { scale } from "svelte/transition";
  import type { Clip } from "../../bindings";
  import { clock, duration } from "../../lib/format";
  import { navigation } from "../../lib/navigation.svelte";
  import Mark from "../chrome/Mark.svelte";

  let { clip, showGame }: { clip: Clip; showGame: boolean } = $props();

  const length = $derived(clip.edit ? clip.edit.segments.reduce((total, segment) => total + segment.end - segment.start, 0) : clip.duration);
  const cover = $derived(showGame ? clip.game?.cover : null);
</script>

<button
  type="button"
  class="group block w-full overflow-hidden rounded-[18px] bg-raised text-left transition-colors duration-200 hover:bg-chip"
  onclick={() => navigation.open(clip)}
  in:scale={{ start: 0.94, duration: 420, opacity: 0 }}
>
  <div class="relative aspect-video overflow-hidden bg-panel">
    {#if clip.thumbnail}
      <img
        src={fileUrl(clip.thumbnail)}
        alt=""
        class="size-full object-cover transition duration-500 ease-snap group-hover:scale-[1.035]"
        draggable="false"
      />
    {:else}
      <div class="grid size-full place-items-center">
        <Mark class="size-9 opacity-25" />
      </div>
    {/if}
    <span class="absolute right-2.5 bottom-2.5 flex items-center gap-1.5 rounded-[9px] bg-black/65 px-2 py-[3px] text-[12px] font-semibold tabular-nums text-white backdrop-blur-md">
      {#if clip.recording}<span class="size-1.5 rounded-full bg-live"></span>{/if}
      {duration(length)}
    </span>
    {#if clip.edit && clip.duration > 0}
      {#each clip.edit.segments as segment, index (index)}
        <span
          class="absolute bottom-0 h-[3px] rounded-full bg-accent"
          style:left="{(segment.start / clip.duration) * 100}%"
          style:width="{((segment.end - segment.start) / clip.duration) * 100}%"
        ></span>
      {/each}
    {/if}
  </div>
  <div class="flex items-center gap-3 px-3.5 pt-3 pb-3.5">
    {#if cover}
      <img src={fileUrl(cover)} alt="" class="size-[30px] shrink-0 rounded-[9px] object-cover" draggable="false" />
    {/if}
    <span class="flex min-w-0 flex-1 flex-col gap-px">
      <span class="truncate text-[14px] font-semibold">{clip.name}</span>
      <span class="truncate text-[12.5px] font-medium text-muted">
        {showGame && clip.game ? `${clip.game.name} · ` : ""}{clock(clip.recordedAt)}
      </span>
    </span>
  </div>
</button>
