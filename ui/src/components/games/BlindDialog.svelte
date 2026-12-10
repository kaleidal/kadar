<script lang="ts">
  import { dialogs } from "../../lib/dialogs.svelte";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";

  const blind = $derived(clipper.state.blind);
  const game = $derived(clipper.state.game?.name ?? "This game");
</script>

{#if blind}
  <Modal title="Kadar can't see {game}" {footer} onclose={() => dialogs.close()}>
    <p class="text-[14px] leading-relaxed">
      {#if blind.antiCheat}
        It's in exclusive fullscreen, and {blind.antiCheat} keeps Kadar from capturing it from inside the game.
      {:else}
        It's in exclusive fullscreen, which hides it from Kadar.
      {/if}
    </p>
    <p class="mt-3 text-[13.5px] text-muted">Set its display mode to borderless or windowed to clip it.</p>
  </Modal>
{/if}

{#snippet footer()}
  <Button variant="primary" onclick={() => dialogs.close()}>Got it</Button>
{/snippet}
