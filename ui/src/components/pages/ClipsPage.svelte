<script lang="ts">
  import { library } from "../../lib/library/library.svelte";
  import ClipGrid from "../library/ClipGrid.svelte";
  import DateRail from "../library/DateRail.svelte";
  import Empty from "../library/Empty.svelte";
  import SelectionBar from "../library/SelectionBar.svelte";

  let scroller = $state<HTMLElement>();
</script>

{#if library.clips.length === 0}
  <Empty />
{:else}
  <div bind:this={scroller} class="scrollbar-none h-full overflow-y-auto pt-6 pr-[72px] pb-24 pl-8">
    <ClipGrid clips={library.clips} />
  </div>
  <DateRail {scroller} version={library.clips} />
  <SelectionBar clips={library.clips} />
{/if}
