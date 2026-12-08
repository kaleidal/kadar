<script lang="ts">
  import { cloud } from "../../lib/cloud.svelte";
  import Button from "../chrome/Button.svelte";
  import Discord from "../chrome/Discord.svelte";
  import TextField from "./TextField.svelte";

  let { creating = $bindable(false) }: { creating?: boolean } = $props();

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

<form class="flex flex-col gap-2.5" onsubmit={submit}>
  <Button wide external disabled={cloud.awaitingDiscord} onclick={() => cloud.discord()}>
    <Discord class="size-[18px]" />
    {cloud.awaitingDiscord ? "Waiting for Discord…" : "Continue with Discord"}
  </Button>

  <div class="my-1.5 flex items-center gap-3 text-[12px] text-muted">
    <span class="h-px flex-1 bg-edge/70"></span>
    or with email
    <span class="h-px flex-1 bg-edge/70"></span>
  </div>

  {#if creating}
    <TextField bind:value={name} placeholder="Name" autocomplete="name" />
  {/if}
  <TextField bind:value={email} placeholder="Email" type="email" autocomplete="email" />
  <TextField bind:value={password} placeholder="Password" type="password" autocomplete={creating ? "new-password" : "current-password"} />

  <div class="mt-2">
    <Button variant="primary" type="submit" wide disabled={!ready || cloud.busy}>
      {creating ? "Create account" : "Sign in"}
    </Button>
  </div>

  <p class="mt-1 text-center text-[13px] text-muted">
    {creating ? "Already have an account?" : "New to Kadar?"}
    <button type="button" class="font-medium text-fg hover:underline" onclick={() => (creating = !creating)}>
      {creating ? "Sign in" : "Create one"}
    </button>
  </p>
</form>
