<script lang="ts">
  import { library } from "../../lib/library.svelte";

  let saving = $state(false);
  let saved = $state(false);

  async function save() {
    saving = true;
    await library.save();
    saving = false;
    if (library.error) return;
    saved = true;
    setTimeout(() => (saved = false), 1400);
  }
</script>

{#if library.recording}
  <button
    type="button"
    class="no-drag group flex h-[26px] items-center gap-2.5 rounded-full bg-ash pr-1.5 pl-3 text-[13px] font-medium transition-colors hover:bg-smoke disabled:opacity-60"
    disabled={saving}
    onclick={save}
  >
    <span class="grid">
      <span class="col-start-1 row-start-1 transition-all duration-300 ease-snap {saved ? 'translate-y-[-6px] opacity-0' : ''}">Save clip</span>
      <span class="col-start-1 row-start-1 text-signal transition-all duration-300 ease-snap {saved ? '' : 'translate-y-[6px] opacity-0'}">Saved</span>
    </span>
    <kbd class="rounded-full bg-ink px-2 py-[1px] font-sans text-[11.5px] text-dust">F8</kbd>
  </button>
{:else}
  <button
    type="button"
    class="no-drag h-[26px] rounded-full bg-signal px-3.5 text-[13px] font-semibold text-ink transition-colors hover:bg-ember"
    onclick={() => library.start()}
  >
    Start recording
  </button>
{/if}
