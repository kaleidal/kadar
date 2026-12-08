<script lang="ts">
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { duration } from "../../lib/format";
  import Menu from "./Menu.svelte";
  import RecordingPanel from "./panels/RecordingPanel.svelte";
  import Chip from "./Chip.svelte";
  import Key from "./Key.svelte";

  let now = $state(Date.now());

  const started = $derived(clipper.state.recording);
  const ready = $derived(clipper.state.capturing && clipper.state.seen);

  $effect(() => {
    if (started === null) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 250);
    return () => clearInterval(timer);
  });
</script>

<Menu label="Recording">
  {#snippet chip()}
    <span class="flex items-center gap-2.5 transition-opacity {started === null && !ready ? 'opacity-50' : ''}">
      {#if clipper.recordBound}<Key keys={clipper.recordKey} />{/if}
      {#if started === null}
        Record
      {:else}
        <span class="size-2 rounded-full bg-live"></span>
        <span class="tabular-nums">{duration((now - started) / 1000)}</span>
      {/if}
    </span>
  {/snippet}
  {#snippet children(close)}
    <RecordingPanel {close} />
  {/snippet}
</Menu>
{#if started !== null}
  <Chip label="Mark a moment" onclick={() => clipper.mark()}>
    {#if clipper.markBound}<Key keys={clipper.markKey} />{/if}
    Mark
    {#if clipper.state.marks > 0}<span class="text-muted tabular-nums">{clipper.state.marks}</span>{/if}
  </Chip>
{/if}
