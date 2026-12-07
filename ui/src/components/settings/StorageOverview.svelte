<script lang="ts">
  import CloudIcon from "~icons/solar/cloud-check-bold";
  import Monitor from "~icons/solar/monitor-bold";
  import type { Account, Storage } from "../../bindings";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { size } from "../../lib/format";
  import Button from "../chrome/Button.svelte";

  type Part = { label: string; bytes: number; tone: string };
  type Meter = { used: number; of: number | null; parts: Part[]; total: number; warn: boolean };

  let { storage, limit, account }: { storage: Storage | null; limit: number | null; account: Account | null } = $props();

  // Against the limit when there is one, otherwise against the whole drive,
  // the rest of which other things fill.
  const local = $derived.by<Meter | null>(() => {
    if (!storage) return null;
    const used = storage.clips + storage.exports + storage.other;
    const parts = [
      { label: "Clips", bytes: storage.clips, tone: "bg-fg" },
      { label: "Exports", bytes: storage.exports, tone: "bg-fg/65" },
      { label: "Thumbnails", bytes: storage.other, tone: "bg-fg/45" },
    ].filter((part) => part.bytes > 0 || part.label === "Clips");
    if (limit) return { used, of: limit, parts, total: limit, warn: used / limit > 0.9 };
    const drive = storage.drive;
    if (!drive) return { used, of: null, parts, total: used, warn: false };
    const others = Math.max(0, drive.total - drive.free - used);
    return {
      used,
      of: null,
      parts: [...parts, { label: "Other", bytes: others, tone: "bg-fg/20" }],
      total: drive.total,
      warn: drive.free / drive.total < 0.1,
    };
  });

  const remote = $derived<Meter | null>(
    account && {
      used: account.used,
      of: account.limits.storage,
      parts: [{ label: "Shared clips", bytes: account.used, tone: "bg-fg" }],
      total: account.limits.storage,
      warn: account.used / account.limits.storage > 0.9,
    },
  );
</script>

<div class="grid grid-cols-2 divide-x divide-edge/50">
  <section class="flex min-w-0 flex-col p-5" aria-label="Storage on this PC">
    {@render head(Monitor, "This PC", null)}
    {#if local}
      {@render meter(local)}
    {:else}
      <div class="mt-4 h-[92px] animate-pulse rounded-[10px] bg-chip/60"></div>
    {/if}
  </section>

  <section class="flex min-w-0 flex-col p-5" aria-label="Cloud storage">
    {@render head(CloudIcon, "Cloud", account ? (account.plan === "paid" ? "Kadar Plus" : "Free plan") : null)}
    {#if remote && account}
      {@render meter(remote)}
      <div class="pt-4">
        <Button variant="subtle" onclick={() => dialogs.show("plan")}>{account.plan === "free" ? "Upgrade…" : "Plan details…"}</Button>
      </div>
    {:else}
      <p class="mt-4 text-[17px] leading-tight font-semibold tracking-[-0.01em]">Share clips with a link</p>
      <p class="mt-1.5 text-[12.5px] text-muted">Sign in to upload clips and see your cloud space.</p>
      <div class="pt-4">
        <Button onclick={() => dialogs.show("account")}>Sign in…</Button>
      </div>
    {/if}
  </section>
</div>

{#snippet head(Icon: typeof Monitor, title: string, tag: string | null)}
  <div class="flex items-center gap-2.5">
    <span class="grid size-7 place-items-center rounded-[8px] bg-chip text-muted"><Icon class="size-[15px]" /></span>
    <span class="text-[13.5px] font-medium">{title}</span>
    {#if tag}<span class="ml-auto rounded-full bg-chip px-2 py-0.5 text-[11.5px] font-medium text-muted">{tag}</span>{/if}
  </div>
{/snippet}

{#snippet meter({ used, of, parts, total, warn }: Meter)}
  <p class="mt-4 flex items-baseline gap-1.5 tabular-nums">
    <span class="text-[26px] leading-none font-semibold tracking-[-0.02em]">{size(used)}</span>
    <span class="text-[13px] text-muted">{of ? `of ${size(of)}` : "used"}</span>
  </p>
  <div class="mt-3.5 flex h-2 gap-[2px] overflow-hidden rounded-full bg-sunken">
    {#each parts.filter((part) => part.bytes > 0) as part (part.label)}
      <div
        class="h-full min-w-[3px] transition-[width] duration-500 ease-snap {warn && part.tone === 'bg-fg' ? 'bg-live' : part.tone}"
        style:width="{total > 0 ? Math.min(100, (part.bytes / total) * 100) : 0}%"
      ></div>
    {/each}
  </div>
  {#if parts.length > 1}
  <div class="mt-3 flex flex-wrap gap-x-3.5 gap-y-1 text-[12.5px]">
    {#each parts as part (part.label)}
      <span class="flex items-center gap-1.5">
        <span class="size-2 rounded-full {part.tone}"></span>
        <span class="text-muted">{part.label}</span>
        <span class="tabular-nums">{size(part.bytes)}</span>
      </span>
    {/each}
  </div>
  {/if}
{/snippet}
