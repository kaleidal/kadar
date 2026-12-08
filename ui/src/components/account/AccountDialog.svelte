<script lang="ts">
  import { onMount } from "svelte";
  import Crown from "~icons/solar/crown-minimalistic-bold";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";
  import Avatar from "./Avatar.svelte";
  import CloudUsage from "./CloudUsage.svelte";
  import SignIn from "./SignIn.svelte";

  let creating = $state(false);

  const account = $derived(cloud.account);
  const title = $derived(account ? "Account" : creating ? "Create your account" : "Sign in to Kadar");

  onMount(() => {
    void cloud.load();
    const refresh = () => cloud.account && cloud.load();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  });
</script>

<Modal {title} width={account ? 460 : 400} footer={account || (cloud.loaded && !cloud.reachable) ? actions : undefined} onclose={() => dialogs.close()}>
  {#if account}
    <div class="flex items-center gap-3.5">
      <Avatar {account} class="size-12 text-[17px]" />
      <div class="min-w-0">
        <p class="truncate text-[15px] font-semibold">{account.name}</p>
        <p class="truncate text-[13px] text-muted">{account.email}</p>
      </div>
    </div>

    <div class="mt-5 overflow-hidden rounded-[14px] border border-edge/60 bg-panel">
      <div class="flex items-center gap-3 px-4 py-3.5">
        <span class="grid size-9 place-items-center rounded-[10px] {account.plan === 'paid' ? 'bg-accent text-on-accent' : 'bg-chip text-muted'}">
          <Crown class="size-[18px]" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="text-[14px] font-medium">{account.plan === "paid" ? "Kadar Plus" : "Free plan"}</p>
          <p class="text-[12.5px] text-muted">
            {account.limits.days ? `Links last ${account.limits.days} days` : "Links never expire"}
          </p>
        </div>
        {#if account.plan === "free"}
          <Button variant="primary" onclick={() => dialogs.show("plan")}>Upgrade…</Button>
        {/if}
      </div>
      <div class="border-t border-edge/60 px-4 py-3.5">
        <CloudUsage {account} />
      </div>
    </div>
  {:else if cloud.loaded && !cloud.reachable}
    <p class="rounded-[12px] bg-panel px-4 py-3.5 text-[13.5px] text-muted">
      Kadar can't reach its servers right now. Check your connection and try again.
    </p>
  {:else}
    <SignIn bind:creating />
  {/if}
</Modal>

{#snippet actions()}
  {#if account}
    <div class="mr-auto">
      <Button variant="danger" disabled={cloud.busy} onclick={() => cloud.signOut()}>Sign out</Button>
    </div>
    <Button onclick={() => dialogs.close()}>Done</Button>
  {:else if cloud.loaded && !cloud.reachable}
    <Button onclick={() => cloud.load()}>Try again</Button>
  {/if}
{/snippet}
