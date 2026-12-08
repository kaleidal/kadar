<script lang="ts">
  import Crown from "~icons/solar/crown-minimalistic-bold";
  import type { Limits } from "../../bindings";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { size } from "../../lib/format";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";
  import CloudUsage from "./CloudUsage.svelte";

  const account = $derived(cloud.account);
  const paid = $derived(account?.plan === "paid");

  function length(seconds: number) {
    return seconds >= 3600 ? `${seconds / 3600} hr` : `${Math.round(seconds / 60)} min`;
  }

  function lasting(days: number | null) {
    return days === null ? "Forever" : `${days} days`;
  }

  const rows: { label: string; value: (limits: Limits) => string }[] = [
    { label: "Cloud storage", value: (limits) => size(limits.storage) },
    { label: "Biggest upload", value: (limits) => size(limits.upload) },
    { label: "Longest clip", value: (limits) => length(limits.seconds) },
    { label: "Links last", value: (limits) => lasting(limits.days) },
    { label: "Cloud backup", value: (limits) => (limits.backup ? "Automatic" : "No") },
  ];

  $effect(() => {
    if (!account) dialogs.close();
  });
</script>

{#if account}
  <Modal title={paid ? "Your plan" : "Kadar Plus"} width={480} footer={actions} onclose={() => dialogs.close()}>
    <div class="flex items-center gap-3.5">
      <span class="grid size-11 shrink-0 place-items-center rounded-[12px] bg-accent text-on-accent">
        <Crown class="size-[22px]" />
      </span>
      <div class="min-w-0">
        <p class="text-[15px] font-semibold">{paid ? "You're on Kadar Plus" : "More room for your clips"}</p>
        <p class="text-[13px] text-muted">
          {paid ? "Thanks for backing Kadar." : "Automatic backups, bigger uploads and links that never run out."}
        </p>
      </div>
    </div>

    {#if paid}
      <div class="mt-5 rounded-[12px] bg-panel px-4 py-3.5">
        <CloudUsage {account} />
      </div>
      <dl class="mt-1 rounded-[12px] bg-panel py-1.5 text-[13px]">
        {#each rows.slice(1) as row (row.label)}
          <div class="flex items-center justify-between px-4 py-2">
            <dt class="text-muted">{row.label}</dt>
            <dd class="font-medium tabular-nums">{row.value(account.limits)}</dd>
          </div>
        {/each}
      </dl>
    {:else}
      <div class="mt-5 grid grid-cols-[minmax(0,1fr)_88px_104px] overflow-hidden rounded-[12px] bg-panel text-[13px]">
        <span></span>
        <span class="px-3 pt-3.5 pb-2 text-[12px] font-medium text-muted">Free</span>
        <span class="flex items-center gap-1.5 bg-fg/[0.06] px-3 pt-3.5 pb-2 text-[12px] font-semibold">
          <Crown class="size-3.5" />Plus
        </span>
        {#each rows as row, index (row.label)}
          {@const last = index === rows.length - 1}
          <span class="px-4 py-2.5 text-muted">{row.label}</span>
          <span class="px-3 py-2.5 text-muted tabular-nums">{row.value(account.limits)}</span>
          <span class="bg-fg/[0.06] px-3 py-2.5 font-semibold tabular-nums {last ? 'pb-3.5' : ''}">
            {account.plus ? row.value(account.plus) : "More"}
          </span>
        {/each}
      </div>
    {/if}
  </Modal>
{/if}

{#snippet actions()}
  {#if paid}
    <Button onclick={() => dialogs.close()}>Done</Button>
  {:else}
    <Button variant="ghost" onclick={() => dialogs.close()}>Maybe later</Button>
    <Button variant="primary" external disabled={cloud.busy} onclick={() => cloud.upgrade()}>Upgrade…</Button>
  {/if}
{/snippet}
