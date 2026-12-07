<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { gamesFrom } from "../../lib/library/games";
  import { library } from "../../lib/library/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import ClipGrid from "../library/ClipGrid.svelte";
  import DateRail from "../library/DateRail.svelte";
  import SelectionBar from "../library/SelectionBar.svelte";

  let { id }: { id: string } = $props();

  let scroller = $state<HTMLElement>();

  const entry = $derived(gamesFrom(library.clips, clipper.state.game).find((entry) => entry.game.id === id));
</script>

<div bind:this={scroller} class="scrollbar-none h-full overflow-y-auto pt-7 pr-[72px] pb-24 pl-8">
  {#if entry}
    <div class="relative h-[280px] overflow-hidden rounded-[20px] bg-raised">
      {#if entry.game.hero}
        <img src={fileUrl(entry.game.hero)} alt="" class="size-full object-cover" draggable="false" />
        <div class="absolute inset-0 bg-[linear-gradient(to_top,color-mix(in_oklab,var(--color-scrim)_90%,transparent),transparent_60%)]"></div>
      {/if}
      <div class="absolute right-6 bottom-5 left-6 flex items-end justify-between gap-6">
        {#if entry.game.logo}
          <img src={fileUrl(entry.game.logo)} alt={entry.game.name} class="max-h-[96px] max-w-[340px] object-contain object-left-bottom" />
        {:else}
          <h1 class="text-[34px] leading-none font-bold tracking-[-0.02em]">{entry.game.name}</h1>
        {/if}
        <span class="shrink-0 pb-1 text-[13.5px] text-fg/80">
          {entry.clips.length === 1 ? "1 clip" : `${entry.clips.length} clips`}
        </span>
      </div>
    </div>
    {#if entry.clips.length === 0}
      <p class="mt-10 text-[15px] text-muted">Press {clipper.saveKey} while you play to save the last minute.</p>
    {:else}
      <div class="mt-8"><ClipGrid clips={entry.clips} /></div>
    {/if}
  {/if}
</div>
<DateRail {scroller} version={entry?.clips} />
<SelectionBar clips={entry?.clips ?? []} />
