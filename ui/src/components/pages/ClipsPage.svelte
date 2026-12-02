<script lang="ts">
  import { shell } from "@lantharos/sabine";
  import Folder from "~icons/solar/folder-open-bold";
  import { clipper } from "../../lib/clipper.svelte";
  import { size } from "../../lib/format";
  import { gamesFrom } from "../../lib/games";
  import { library } from "../../lib/library.svelte";
  import GameShelf from "../games/GameShelf.svelte";
  import ClipGrid from "../library/ClipGrid.svelte";
  import Empty from "../library/Empty.svelte";
  import PageHeader from "./PageHeader.svelte";

  const total = $derived(library.clips.reduce((sum, clip) => sum + clip.size, 0));
  const games = $derived(gamesFrom(library.clips, clipper.state.game));
</script>

{#if library.clips.length === 0}
  <Empty />
{:else}
  <div class="scrollbar-thin flex h-full flex-col gap-9 overflow-y-auto px-8 pt-7 pb-10">
    {#if games.length > 0}
      <section class="flex flex-col gap-4">
        <PageHeader title="Your games" />
        <GameShelf {games} />
      </section>
    {/if}
    <section class="flex flex-col gap-1">
      <PageHeader title="Clips" detail="{library.clips.length} · {size(total)}">
        <button
          type="button"
          class="flex items-center gap-2 rounded-xl px-3 py-1.5 text-[13px] font-semibold text-muted transition-colors hover:bg-raised hover:text-fg"
          onclick={() => shell.showFolder(library.folder)}
        >
          <Folder class="size-4" />
          Open folder
        </button>
      </PageHeader>
      <ClipGrid clips={library.clips} />
    </section>
  </div>
{/if}
