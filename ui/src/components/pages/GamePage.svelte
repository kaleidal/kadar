<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { ArrowLeft } from "@lucide/svelte";
  import { clipper } from "../../lib/clipper.svelte";
  import { gamesFrom } from "../../lib/games";
  import { library } from "../../lib/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import ClipGrid from "../library/ClipGrid.svelte";

  let { id }: { id: string } = $props();

  const entry = $derived(gamesFrom(library.clips, clipper.state.game).find((entry) => entry.game.id === id));
</script>

<div class="scrollbar-thin h-full overflow-y-auto pr-8 pb-10 pl-4">
  {#if entry}
    <div class="relative mt-1 h-[260px] overflow-hidden rounded-2xl bg-coal">
      {#if entry.game.hero}
        <img src={fileUrl(entry.game.hero)} alt="" class="size-full object-cover" draggable="false" />
        <div class="absolute inset-0 bg-[linear-gradient(to_top,rgb(14_13_12/0.85),rgb(14_13_12/0)_60%)]"></div>
      {/if}
      <button
        type="button"
        aria-label="Back to games"
        class="absolute top-4 left-4 grid size-9 place-items-center rounded-full bg-black/40 text-bone backdrop-blur-md transition-colors hover:bg-black/60"
        onclick={() => navigation.go({ name: "games" })}
      >
        <ArrowLeft class="size-[18px]" strokeWidth={1.8} />
      </button>
      <div class="absolute right-6 bottom-5 left-6 flex items-end justify-between gap-6">
        {#if entry.game.logo}
          <img src={fileUrl(entry.game.logo)} alt={entry.game.name} class="max-h-[96px] max-w-[340px] object-contain object-left-bottom" />
        {:else}
          <h1 class="font-display text-[34px] leading-none font-semibold tracking-[-0.02em]">{entry.game.name}</h1>
        {/if}
        <span class="shrink-0 pb-1 text-[13.5px] text-bone/80">
          {entry.clips.length === 1 ? "1 clip" : `${entry.clips.length} clips`}
        </span>
      </div>
    </div>
    {#if entry.clips.length === 0}
      <p class="mt-10 text-[15px] text-dust">Press {clipper.saveKey} while you play to save the last minute.</p>
    {:else}
      <ClipGrid clips={entry.clips} showGame={false} />
    {/if}
  {/if}
</div>
