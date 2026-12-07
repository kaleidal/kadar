<script lang="ts">
  import Crown from "~icons/solar/crown-minimalistic-bold";
  import type { Limits } from "../../bindings";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { size } from "../../lib/format";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";

  const account = $derived(cloud.account);
  const paid = $derived(account?.plan === "paid");
  const share = $derived(account ? Math.min(1, account.used / account.limits.storage) : 0);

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
    { label: "Links and backups last", value: (limits) => lasting(limits.days) },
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
          {paid ? "Thanks for backing Kadar." : "Bigger uploads, longer clips and links that never run out."}
        </p>
      </div>
    </div>

    {#if paid}
      <div class="mt-5 rounded-[14px] border border-edge/60 bg-panel px-4 py-3.5">
        <div class="flex items-baseline justify-between text-[13px]">
          <span class="font-medium">Cloud storage</span>
          <span class="text-muted tabular-nums">{size(account.used)} of {size(account.limits.storage)}</span>
        </div>
        <div class="mt-2.5 h-1.5 overflow-hidden rounded-full bg-chip">
          <div class="h-full rounded-full bg-fg transition-[width] duration-500 ease-snap" style:width="{share * 100}%"></div>
        </div>
      </div>
      <dl class="mt-3 divide-y divide-edge/50 rounded-[14px] border border-edge/60 bg-panel text-[13px]">
        {#each rows.slice(1) as row (row.label)}
          <div class="flex items-center justify-between px-4 py-3">
            <dt class="text-muted">{row.label}</dt>
            <dd class="font-medium tabular-nums">{row.value(account.limits)}</dd>
          </div>
        {/each}
      </dl>
    {:else}
      <div class="mt-5 grid grid-cols-[minmax(0,1fr)_88px_104px] overflow-hidden rounded-[14px] border border-edge/60 bg-panel text-[13px]">
        <span></span>
        <span class="px-3 pt-3.5 pb-2 text-[12px] font-medium text-muted">Free</span>
        <span class="flex items-center gap-1.5 bg-fg/[0.06] px-3 pt-3.5 pb-2 text-[12px] font-semibold">
          <Crown class="size-3.5" />Plus
        </span>
        {#each rows as row, index (row.label)}
          {@const last = index === rows.length - 1}
          <span class="border-t border-edge/50 px-4 py-3 text-muted">{row.label}</span>
          <span class="border-t border-edge/50 px-3 py-3 text-muted tabular-nums">{row.value(account.limits)}</span>
          <span class="border-t border-edge/50 bg-fg/[0.06] px-3 py-3 font-semibold tabular-nums {last ? 'pb-3.5' : ''}">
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
