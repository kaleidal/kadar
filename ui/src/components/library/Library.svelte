<script lang="ts">
  import { shell } from "@lantharos/sabine";
  import { flip } from "svelte/animate";
  import { library } from "../../lib/library.svelte";
  import { day, size } from "../../lib/format";
  import ClipTile from "./ClipTile.svelte";
  import Empty from "./Empty.svelte";

  const groups = $derived.by(() => {
    const byDay = new Map<string, typeof library.clips>();
    for (const clip of library.clips) {
      const label = day(clip.recordedAt);
      byDay.set(label, [...(byDay.get(label) ?? []), clip]);
    }
    return [...byDay];
  });

  const total = $derived(library.clips.reduce((sum, clip) => sum + clip.size, 0));
</script>

{#if library.clips.length === 0}
  <Empty />
{:else}
  <div class="scrollbar-thin h-full overflow-y-auto px-8 pb-10">
    <div class="flex items-end gap-4 pt-5 pb-1">
      <h1 class="font-display text-[34px] leading-none font-semibold tracking-[-0.02em]">Clips</h1>
      <span class="pb-[3px] text-[13.5px] text-dust tabular-nums">
        {library.clips.length} · {size(total)}
      </span>
      <button
        type="button"
        class="ml-auto rounded-lg px-2.5 py-1 text-[13px] text-dust transition-colors hover:bg-ash hover:text-bone"
        onclick={() => shell.showFolder(library.folder)}
      >
        Open folder
      </button>
    </div>
    {#each groups as [label, clips] (label)}
      <section>
        <h2 class="mt-7 mb-3 text-[14.5px] font-medium text-dust">{label}</h2>
        <div class="grid grid-cols-[repeat(auto-fill,minmax(250px,1fr))] gap-x-5 gap-y-6">
          {#each clips as clip (clip.path)}
            <div animate:flip={{ duration: 360 }}>
              <ClipTile {clip} />
            </div>
          {/each}
        </div>
      </section>
    {/each}
  </div>
{/if}
