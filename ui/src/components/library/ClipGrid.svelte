<script lang="ts">
  import { onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import type { Clip } from "../../bindings";
  import { period } from "../../lib/format";
  import { navigation } from "../../lib/navigation.svelte";
  import { selection } from "../../lib/library/selection.svelte";
  import ClipTile from "./ClipTile.svelte";

  let { clips }: { clips: Clip[] } = $props();

  const groups = $derived.by(() => {
    const byPeriod = new Map<string, Clip[]>();
    for (const clip of clips) {
      const label = period(clip.recordedAt);
      byPeriod.set(label, [...(byPeriod.get(label) ?? []), clip]);
    }
    return [...byPeriod];
  });

  onDestroy(() => selection.clear());

  function keydown(event: KeyboardEvent) {
    if (navigation.clip || !selection.active) return;
    if (event.key === "Escape") selection.clear();
    else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
      if ((event.target as HTMLElement).closest?.("input, [contenteditable]")) return;
      for (const clip of clips) selection.paths.add(clip.path);
    } else return;
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={keydown} />

<div class="flex flex-col gap-8">
  {#each groups as [label, group] (label)}
    <!-- Dated for the timeline down the side, which finds the sections by these. -->
    <section data-at={group[0].recordedAt} data-label={label}>
      <h3 class="mb-3.5 text-[19px] font-semibold tracking-[-0.01em]">{label}</h3>
      <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
        {#each group as clip (clip.path)}
          <div animate:flip={{ duration: 360 }}>
            <ClipTile {clip} />
          </div>
        {/each}
      </div>
    </section>
  {/each}
</div>

