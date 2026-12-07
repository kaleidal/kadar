<script lang="ts">
  import Trash2 from "~icons/solar/trash-bin-minimalistic-bold";
  import { outside } from "../../lib/actions/outside";

  /** `labelled` says "Delete" before it's armed too, for when it sits among other labelled actions. */
  let { ondelete, labelled = false }: { ondelete: () => void; labelled?: boolean } = $props();

  let armed = $state(false);
</script>

<button
  type="button"
  aria-label="Move to trash"
  class="flex h-9 items-center gap-2 rounded-[10px] text-[13.5px] font-medium transition-all duration-300 ease-snap {labelled
    ? 'px-3'
    : 'px-2'} {armed ? 'bg-danger pr-3 text-on-danger' : 'text-muted hover:bg-chip hover:text-fg'}"
  onclick={() => (armed ? ondelete() : (armed = true))}
  use:outside={armed ? () => (armed = false) : null}
>
  <Trash2 class="size-[17px]" />
  {#if armed}<span>Move to trash</span>{:else if labelled}<span>Delete</span>{/if}
</button>
