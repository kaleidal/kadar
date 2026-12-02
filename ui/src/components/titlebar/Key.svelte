<script lang="ts">
  let { art, keys }: { art: boolean; keys: string } = $props();
</script>

<kbd class="-ml-1.5 rounded-[9px] px-2 py-[5px] font-sans text-[12px] font-bold {art ? 'bg-white/15' : 'bg-chip'}">{keys}</kbd>
