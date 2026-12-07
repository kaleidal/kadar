<script lang="ts">
  import { cloud } from "../../lib/cloud.svelte";
  import Button from "../chrome/Button.svelte";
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
    <svg viewBox="0 0 24 24" class="size-[18px]" fill="currentColor" aria-hidden="true">
      <path
        d="M20.3 4.4A19.6 19.6 0 0 0 15.4 3l-.6 1.3a18 18 0 0 0-5.6 0L8.6 3a19.5 19.5 0 0 0-4.9 1.5C.6 9.1-.3 13.6.2 18.1a19.7 19.7 0 0 0 6 3l1.3-2.1c-.7-.3-1.4-.6-2-1l.5-.4a14 14 0 0 0 12 0l.5.4c-.6.4-1.3.7-2 1l1.3 2.1a19.6 19.6 0 0 0 6-3c.5-5.2-.9-9.7-3.5-13.7ZM8 15.3c-1.2 0-2.2-1.1-2.2-2.4S6.8 10.5 8 10.5s2.2 1.1 2.2 2.4-1 2.4-2.2 2.4Zm8 0c-1.2 0-2.2-1.1-2.2-2.4s1-2.4 2.2-2.4 2.2 1.1 2.2 2.4-1 2.4-2.2 2.4Z"
      />
    </svg>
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
