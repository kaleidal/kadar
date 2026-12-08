<script lang="ts">
  import Restart from "~icons/solar/restart-bold";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { updates } from "../../lib/updates.svelte";
  import RailButton from "../rail/RailButton.svelte";
</script>

{#if updates.ready}
  <RailButton label="Update ready" active={false} onclick={() => dialogs.show("update")}>
    <Restart class="size-[22px]" />
    <span class="absolute top-2.5 right-2.5 size-2 rounded-full bg-accent ring-2 ring-frame"></span>
  </RailButton>
{/if}
