<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { Gamepad2 } from "@lucide/svelte";
  import type { GameEntry } from "../../lib/games";
  import { navigation } from "../../lib/navigation.svelte";

  let { entry, playing }: { entry: GameEntry; playing: boolean } = $props();
</script>

<button type="button" class="group block w-full text-left" onclick={() => navigation.go({ name: "game", id: entry.game.id })}>
  <div class="relative aspect-[2/3] overflow-hidden rounded-xl bg-coal">
    {#if entry.game.cover}
      <img
        src={fileUrl(entry.game.cover)}
        alt=""
        class="size-full object-cover transition duration-500 ease-snap group-hover:scale-[1.04]"
        draggable="false"
      />
    {:else}
      <div class="grid size-full place-items-center p-4 text-center">
        <Gamepad2 class="size-8 text-dust/50" strokeWidth={1.5} />
      </div>
    {/if}
    {#if playing}
      <span class="absolute top-2.5 left-2.5 size-2 rounded-full bg-signal shadow-[0_0_0_3px_rgb(0_0_0/0.45)]"></span>
    {/if}
  </div>
  <span class="mt-2.5 block truncate px-0.5 text-[14px] font-medium">{entry.game.name}</span>
  <span class="block px-0.5 text-[12.5px] text-dust">
    {entry.clips.length === 1 ? "1 clip" : `${entry.clips.length} clips`}
  </span>
</button>
