<script lang="ts">
  import type { Account } from "../../bindings";
  import { size } from "../../lib/format";

  let { account }: { account: Account } = $props();

  const share = $derived(Math.min(1, account.used / account.limits.storage));
</script>

<div class="flex items-baseline justify-between text-[13px]">
  <span class="font-medium">Cloud storage</span>
  <span class="text-muted tabular-nums">{size(account.used)} of {size(account.limits.storage)}</span>
</div>
<div class="mt-2.5 h-1.5 overflow-hidden rounded-full bg-chip">
  <div class="h-full rounded-full transition-[width] duration-500 ease-snap {share > 0.9 ? 'bg-danger' : 'bg-fg'}" style:width="{share * 100}%"></div>
</div>
