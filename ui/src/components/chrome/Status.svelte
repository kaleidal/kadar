<script lang="ts">
  import { clipper } from "../../lib/clipper.svelte";
  import { problem } from "../../lib/report.svelte";
  import RecordButton from "./RecordButton.svelte";

  let saving = $state(false);
  let saved = $state(false);

  const current = $derived(clipper.state);
  const waiting = $derived(clipper.settings?.capture === "games" && !current.game);

  $effect(() => {
    if (current.error) problem.message = current.error;
  });

  async function save() {
    saving = true;
    await clipper.save();
    saving = false;
    if (problem.message) return;
    saved = true;
    setTimeout(() => (saved = false), 1400);
  }
</script>

<div class="no-drag flex items-center gap-3 text-[13px]">
  {#if current.error}
    <span class="text-dust">Recording stopped</span>
    <button type="button" class="h-[26px] rounded-full bg-ash px-3 font-medium transition-colors hover:bg-smoke" onclick={() => clipper.retry()}>
      Try again
    </button>
  {:else if current.paused}
    <span class="text-dust">Paused</span>
    <button type="button" class="h-[26px] rounded-full bg-ash px-3 font-medium transition-colors hover:bg-smoke" onclick={() => clipper.pause(false)}>
      Resume
    </button>
  {:else if current.capturing && !current.seen}
    <span class="max-w-[300px] truncate text-dust">
      {current.game ? `Looking for ${current.game.name}` : "Starting"}
    </span>
  {:else if current.capturing}
    {#if current.game}
      <span class="flex items-center gap-2 text-dust">
        <span class="relative grid size-2 place-items-center">
          <span class="absolute size-2 animate-ping rounded-full bg-signal/60"></span>
          <span class="size-1.5 rounded-full bg-signal"></span>
        </span>
        <span class="max-w-[260px] truncate text-bone">{current.game.name}</span>
      </span>
    {/if}
    <button
      type="button"
      class="group flex h-[26px] items-center gap-2.5 rounded-full bg-ash pr-1.5 pl-3 font-medium transition-colors hover:bg-smoke disabled:opacity-60"
      disabled={saving}
      onclick={save}
    >
      <span class="grid">
        <span class="col-start-1 row-start-1 transition-all duration-300 ease-snap {saved ? '-translate-y-1.5 opacity-0' : ''}">Save clip</span>
        <span class="col-start-1 row-start-1 text-signal transition-all duration-300 ease-snap {saved ? '' : 'translate-y-1.5 opacity-0'}">Saved</span>
      </span>
      <kbd class="rounded-full bg-ink px-2 py-[1px] font-sans text-[11.5px] text-dust">{clipper.saveKey}</kbd>
    </button>
  {:else if waiting}
    <span class="text-dust">Waiting for a game</span>
  {/if}
  {#if !current.error}
    <RecordButton />
  {/if}
</div>
