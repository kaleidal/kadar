<script lang="ts">
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { gamesFrom } from "../../lib/library/games";
  import { library } from "../../lib/library/library.svelte";
  import GameCard from "../games/GameCard.svelte";
  import GamesEmpty from "../games/GamesEmpty.svelte";
  import PageHeader from "./PageHeader.svelte";

  const games = $derived(gamesFrom(library.clips, clipper.state.game));
</script>

{#if games.length === 0}
  <GamesEmpty />
{:else}
  <div class="scrollbar-thin flex h-full flex-col gap-6 overflow-y-auto px-8 pt-7 pb-10">
    <PageHeader title="Games" />
    <div class="grid grid-cols-[repeat(auto-fill,minmax(164px,1fr))] gap-x-4 gap-y-6">
      {#each games as entry (entry.game.id)}
        <GameCard {entry} playing={clipper.state.game?.id === entry.game.id} />
      {/each}
    </div>
  </div>
{/if}
