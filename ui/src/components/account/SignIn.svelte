<script lang="ts">
  import { cloud } from "../../lib/cloud.svelte";
  import TextField from "./TextField.svelte";

  let creating = $state(false);
  let name = $state("");
  let email = $state("");
  let password = $state("");

  const ready = $derived(email.includes("@") && password.length >= 8 && (!creating || name.trim().length > 0));

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!ready || cloud.busy) return;
    if (creating) cloud.signUp(name, email, password);
    else cloud.signIn(email, password);
  }
</script>

<form class="flex max-w-[340px] flex-col gap-2.5 pt-1 pb-4" onsubmit={submit}>
  {#if creating}
    <TextField bind:value={name} placeholder="Name" autocomplete="name" />
  {/if}
  <TextField bind:value={email} placeholder="Email" type="email" autocomplete="email" />
  <TextField bind:value={password} placeholder="Password" type="password" autocomplete={creating ? "new-password" : "current-password"} />
  <div class="mt-1.5 flex items-center gap-2">
    <button
      type="submit"
      class="h-9 rounded-full bg-bone px-4 text-[13px] font-semibold text-ink transition-opacity disabled:opacity-40"
      disabled={!ready || cloud.busy}
    >
      {creating ? "Create account" : "Sign in"}
    </button>
    <button
      type="button"
      class="h-9 rounded-full bg-ash px-4 text-[13px] font-medium transition-colors hover:bg-smoke disabled:opacity-60"
      disabled={cloud.awaitingDiscord}
      onclick={() => cloud.discord()}
    >
      {cloud.awaitingDiscord ? "Waiting for Discord" : "Use Discord"}
    </button>
    <button
      type="button"
      class="ml-auto h-9 px-1 text-[13px] text-dust transition-colors hover:text-bone"
      onclick={() => (creating = !creating)}
    >
      {creating ? "I have an account" : "New here?"}
    </button>
  </div>
</form>
