<script lang="ts">
  import type { GameEntry } from "../../lib/library/games";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import GameCard from "./GameCard.svelte";

  let { games }: { games: GameEntry[] } = $props();
</script>

<div class="scrollbar-thin -mx-1 grid auto-cols-[164px] grid-flow-col gap-4 overflow-x-auto px-1 pb-2">
  {#each games as entry (entry.game.id)}
    <GameCard {entry} playing={clipper.state.game?.id === entry.game.id} />
  {/each}
</div>
