<script lang="ts">
  import { dialogs } from "../../lib/dialogs.svelte";
  import { updates } from "../../lib/updates.svelte";
  import Button from "../chrome/Button.svelte";
  import Row from "../settings/Row.svelte";

  const hint = $derived.by(() => {
    const state = updates.state;
    const next = state?.update?.version;
    switch (state?.status) {
      case "idle":
        return "Up to date";
      case "checking":
        return "Checking for updates…";
      case "available":
        return `Version ${next} is available`;
      case "downloading": {
        const progress = state.progress;
        return progress?.total ? `Downloading ${next} · ${Math.round((progress.downloaded / progress.total) * 100)}%` : `Downloading ${next}…`;
      }
      case "downloaded":
        return `Version ${next} is ready`;
      case "error":
        return state.error ?? "Couldn't check for updates";
    }
  });
</script>

{#if updates.version}
  <Row label="Kadar {updates.version}" {hint}>
    {#if updates.ready}
      <Button variant="primary" onclick={() => dialogs.show("update")}>Update…</Button>
    {:else if updates.enabled}
      <Button disabled={updates.busy} onclick={() => updates.check()}>Check for updates</Button>
    {/if}
  </Row>
{/if}
