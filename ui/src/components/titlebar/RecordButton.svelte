<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";
  import { duration } from "../../lib/format";
  import Chip from "./Chip.svelte";
  import Key from "./Key.svelte";

  let { art }: { art: boolean } = $props();

  let busy = $state(false);
  let now = $state(Date.now());

  const started = $derived(clipper.state.recording);

  $effect(() => {
    if (started === null) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 250);
    return () => clearInterval(timer);
  });

  async function toggle() {
    busy = true;
    await clipper.record(started === null);
    busy = false;
  }
</script>

<Chip {art} disabled={busy} onclick={toggle} label={started === null ? "Start recording" : "Stop recording"}>
  <Key {art} keys="F9" />
  {#if started === null}
    Record
  {:else}
    <span class="size-2 rounded-full bg-live"></span>
    <span class="tabular-nums">{duration((now - started) / 1000)}</span>
  {/if}
</Chip>
