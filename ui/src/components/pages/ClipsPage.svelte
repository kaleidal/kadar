<script lang="ts">
  import { shell } from "@lantharos/sabine";
  import { size } from "../../lib/format";
  import { library } from "../../lib/library.svelte";
  import ClipGrid from "../library/ClipGrid.svelte";
  import Empty from "../library/Empty.svelte";
  import PageHeader from "./PageHeader.svelte";

  const total = $derived(library.clips.reduce((sum, clip) => sum + clip.size, 0));
</script>

{#if library.clips.length === 0}
  <Empty />
{:else}
  <div class="scrollbar-thin h-full overflow-y-auto pr-8 pb-10 pl-4">
    <PageHeader title="Clips" detail="{library.clips.length} · {size(total)}">
      <button
        type="button"
        class="rounded-lg px-2.5 py-1 text-[13px] text-dust transition-colors hover:bg-ash hover:text-bone"
        onclick={() => shell.showFolder(library.folder)}
      >
        Open folder
      </button>
    </PageHeader>
    <ClipGrid clips={library.clips} />
  </div>
{/if}
