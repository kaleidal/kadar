<script lang="ts">
  let { art, keys }: { art: boolean; keys: string } = $props();
</script>

<kbd class="-ml-1.5 rounded-[6px] px-1.5 py-[3px] font-sans text-[12px] font-medium {art ? 'bg-white/15' : 'bg-chip'}">{keys}</kbd>
