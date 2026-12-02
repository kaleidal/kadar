<script lang="ts">
  import { flip } from "svelte/animate";
  import type { Clip } from "../../bindings";
  import { day } from "../../lib/format";
  import ClipTile from "./ClipTile.svelte";

  let { clips, showGame = true }: { clips: Clip[]; showGame?: boolean } = $props();

  const groups = $derived.by(() => {
    const byDay = new Map<string, Clip[]>();
    for (const clip of clips) {
      const label = day(clip.recordedAt);
      byDay.set(label, [...(byDay.get(label) ?? []), clip]);
    }
    return [...byDay];
  });
</script>

{#each groups as [label, group] (label)}
  <section>
    <h3 class="mt-6 mb-3 text-[14px] font-semibold text-muted">{label}</h3>
    <div class="grid grid-cols-[repeat(auto-fill,minmax(280px,1fr))] gap-4">
      {#each group as clip (clip.path)}
        <div animate:flip={{ duration: 360 }}>
          <ClipTile {clip} {showGame} />
        </div>
      {/each}
    </div>
  </section>
{/each}
