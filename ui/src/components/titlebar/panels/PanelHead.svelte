<script lang="ts">
  import type { Snippet } from "svelte";
  import { navigation } from "../../../lib/navigation.svelte";

  let { title, section, close, children }: { title: string; section?: string; close: () => void; children?: Snippet } = $props();
</script>

<div class="flex h-12 items-center justify-between px-4">
  <span class="text-[12px] font-semibold tracking-[0.06em] text-muted uppercase">{title}</span>
  {#if children}
    {@render children()}
  {:else if section}
    <button
      type="button"
      class="flex items-center gap-1.5 text-[13px] font-medium text-fg/85 transition-colors hover:text-fg"
      onclick={() => {
        close();
        navigation.settings(section);
      }}
    >
      Manage hotkeys
      <svg viewBox="0 0 12 12" class="size-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6h8M6.5 2.5L10 6l-3.5 3.5" /></svg>
    </button>
  {/if}
</div>
