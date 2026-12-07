<script lang="ts">
  import { navigation } from "../../../lib/navigation.svelte";

  let { label, section, close }: { label: string; section: string; close: () => void } = $props();
</script>

<button
  type="button"
  class="flex h-12 w-full items-center justify-between border-t border-edge/50 px-4 text-[13.5px] font-medium transition-colors hover:bg-fg/5"
  onclick={() => {
    close();
    navigation.settings(section);
  }}
>
  {label}
  <svg viewBox="0 0 12 12" class="size-3.5 text-muted" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6h8M6.5 2.5L10 6l-3.5 3.5" /></svg>
</button>
