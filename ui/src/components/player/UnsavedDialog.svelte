<script lang="ts">
  import { navigation } from "../../lib/navigation.svelte";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";
</script>

<Modal title="Save your edits?" detail="You've changed this clip since it was last saved." width={420} onclose={() => navigation.settle("stay")} {footer}>
  <p class="text-[13.5px] text-muted">Save them to keep them, or discard them to put the clip back the way it was.</p>
</Modal>

{#snippet footer()}
  <Button variant="danger" onclick={() => navigation.settle("discard")}>Discard</Button>
  <span class="flex-1"></span>
  <Button onclick={() => navigation.settle("stay")}>Keep editing</Button>
  <Button variant="primary" onclick={() => navigation.settle("save")}>Save</Button>
{/snippet}
