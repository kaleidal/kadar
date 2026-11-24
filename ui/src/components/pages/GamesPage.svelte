<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";
  import { gamesFrom } from "../../lib/games";
  import { library } from "../../lib/library.svelte";
  import GameCard from "../games/GameCard.svelte";
  import PageHeader from "./PageHeader.svelte";

  const games = $derived(gamesFrom(library.clips, clipper.state.game));
</script>

<div class="scrollbar-thin h-full overflow-y-auto pr-8 pb-10 pl-4">
  <PageHeader title="Games" />
  {#if games.length === 0}
    <p class="mt-10 text-[15px] text-dust">Games you clip show up here.</p>
  {:else}
    <div class="mt-7 grid grid-cols-[repeat(auto-fill,minmax(170px,1fr))] gap-x-5 gap-y-7">
      {#each games as entry (entry.game.id)}
        <GameCard {entry} playing={clipper.state.game?.id === entry.game.id} />
      {/each}
    </div>
  {/if}
</div>
