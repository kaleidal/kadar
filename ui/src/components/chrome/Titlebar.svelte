<script lang="ts">
  import { library } from "../../lib/library.svelte";
  import Mark from "./Mark.svelte";
  import SaveButton from "./SaveButton.svelte";
  import WindowControls from "./WindowControls.svelte";
</script>

<header class="drag flex h-[38px] shrink-0 items-center pl-[calc(var(--sabine-controls-left,0px)+16px)]">
  <button
    type="button"
    class="no-drag flex items-center gap-2 rounded-md py-1 pr-2 text-[15px] font-semibold tracking-[-0.01em] font-display"
    onclick={() => (library.open = null)}
  >
    <Mark class="size-[18px]" />
    Kadar
  </button>
  <div class="ml-auto flex items-center gap-3">
    <SaveButton />
    <WindowControls />
  </div>
</header>
