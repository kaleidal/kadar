<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";
  import { duration } from "../../lib/format";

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

<button
  type="button"
  class="flex h-[26px] items-center gap-2.5 rounded-full pr-1.5 pl-3 font-medium transition-colors disabled:opacity-60 {started === null
    ? 'bg-ash hover:bg-smoke'
    : 'bg-signal/15 hover:bg-signal/25'}"
  disabled={busy}
  onclick={toggle}
>
  {#if started === null}
    <span class="size-2 rounded-full bg-signal"></span>
    Record
  {:else}
    <span class="size-2 rounded-[2px] bg-signal"></span>
    <span class="tabular-nums">{duration((now - started) / 1000)}</span>
  {/if}
  <kbd class="rounded-full bg-ink px-2 py-[1px] font-sans text-[11.5px] text-dust">F9</kbd>
</button>
