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
      .map((line) =>
        line.startsWith("## ")
          ? { kind: "heading", text: line.slice(3) }
          : line.startsWith("- ")
            ? { kind: "point", text: line.slice(2) }
            : { kind: "text", text: line },
      ),
  );
</script>

{#if update}
  <Modal title="Kadar {update.version} is ready" width={480} {footer} onclose={() => dialogs.close()}>
    {#if notes.length > 0}
      <div class="scrollbar-thin -mr-3 flex max-h-[50vh] flex-col gap-2 overflow-y-auto pr-3 text-[14px] leading-relaxed">
        {#each notes as note, index (index)}
          {#if note.kind === "heading"}
            <h3 class="font-semibold {index > 0 ? 'mt-3' : ''}">{note.text}</h3>
          {:else if note.kind === "point"}
            <p class="flex gap-2.5 text-fg/80"><span class="mt-[9px] size-1.5 shrink-0 rounded-full bg-muted"></span>{note.text}</p>
          {:else}
            <p>{note.text}</p>
          {/if}
        {/each}
      </div>
    {/if}
    <p class="text-[13.5px] text-muted {notes.length > 0 ? 'mt-5' : ''}">
      {recording ? "Kadar can restart once your recording ends." : "Kadar restarts to finish updating."}
    </p>
  </Modal>
{/if}

{#snippet footer()}
  <Button onclick={() => dialogs.close()}>Later</Button>
  <Button variant="primary" disabled={recording} onclick={() => updates.install()}>Restart now</Button>
{/snippet}
