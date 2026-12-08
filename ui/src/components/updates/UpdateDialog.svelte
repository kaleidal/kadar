<script lang="ts">
  import { dialogs } from "../../lib/dialogs.svelte";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { updates } from "../../lib/updates.svelte";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";

  const update = $derived(updates.ready);
  const recording = $derived(clipper.state.recording !== null);
  const notes = $derived(
    (update?.notes ?? "")
      .split("\n")
      .map((line) => line.trim())
      .filter(Boolean)
      .map((line) => (line.startsWith("- ") ? { point: true, text: line.slice(2) } : { point: false, text: line })),
  );
</script>

{#if update}
  <Modal title="Kadar {update.version} is ready" width={440} {footer} onclose={() => dialogs.close()}>
    {#if notes.length > 0}
      <div class="flex max-h-[50vh] flex-col gap-2 overflow-y-auto text-[14px] leading-relaxed">
        {#each notes as note, index (index)}
          {#if note.point}
            <p class="flex gap-2.5"><span class="mt-[9px] size-1.5 shrink-0 rounded-full bg-muted"></span>{note.text}</p>
          {:else}
            <p>{note.text}</p>
          {/if}
        {/each}
      </div>
    {/if}
    <p class="text-[13.5px] text-muted {notes.length > 0 ? 'mt-5' : ''}">
      {recording ? "Kadar can restart once your recording ends." : "Kadar closes for a moment and opens again on the new version."}
    </p>
  </Modal>
{/if}

{#snippet footer()}
  <Button onclick={() => dialogs.close()}>Later</Button>
  <Button variant="primary" disabled={recording} onclick={() => updates.install()}>Restart now</Button>
{/snippet}
