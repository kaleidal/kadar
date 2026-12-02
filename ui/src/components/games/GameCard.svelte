<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import Gamepad from "~icons/solar/gamepad-bold";
  import type { GameEntry } from "../../lib/games";
  import { navigation } from "../../lib/navigation.svelte";

  let { entry, playing }: { entry: GameEntry; playing: boolean } = $props();
</script>

<button type="button" class="group block w-full text-left" onclick={() => navigation.go({ name: "game", id: entry.game.id })}>
  <div class="relative aspect-[2/3] overflow-hidden rounded-2xl bg-raised">
    {#if entry.game.cover}
      <img
        src={fileUrl(entry.game.cover)}
        alt=""
        class="size-full object-cover transition duration-500 ease-snap group-hover:scale-[1.04]"
        draggable="false"
      />
    {:else}
      <div class="grid size-full place-items-center p-4 text-center">
        <Gamepad class="size-9 text-muted/50" />
      </div>
    {/if}
    {#if playing}
      <span class="absolute top-3 left-3 size-2.5 rounded-full bg-accent shadow-[0_0_0_4px_rgb(0_0_0/0.45)]"></span>
    {/if}
  </div>
  <span class="mt-2.5 flex items-baseline gap-2 px-0.5">
    <span class="min-w-0 flex-1 truncate text-[14px] font-semibold">{entry.game.name}</span>
    <span class="shrink-0 text-[12.5px] font-medium text-muted tabular-nums">{entry.clips.length}</span>
  </span>
</button>
