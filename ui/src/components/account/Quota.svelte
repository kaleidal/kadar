<script lang="ts">
  import { size } from "../../lib/format";

  let { used, limit }: { used: number; limit: number } = $props();

  const share = $derived(Math.min(1, used / limit));
</script>

<div class="flex items-center gap-3">
  <span class="text-[13px] text-muted tabular-nums">{size(used)} of {size(limit)}</span>
  <div class="h-1.5 w-[140px] overflow-hidden rounded-full bg-raised">
    <div class="h-full rounded-full {share > 0.9 ? 'bg-accent' : 'bg-fg'}" style:width="{share * 100}%"></div>
  </div>
</div>
