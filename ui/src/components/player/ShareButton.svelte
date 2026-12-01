<script lang="ts">
  import { Check, Link } from "@lucide/svelte";
  import { shell } from "@lantharos/sabine";
  import { onDestroy } from "svelte";
  import { fade } from "svelte/transition";
  import type { Clip } from "../../bindings";
  import type { Mix } from "../../lib/edit.svelte";
  import { sharing } from "../../lib/sharing.svelte";

  let { clip, mix }: { clip: Clip; mix: Mix } = $props();

  const current = $derived(sharing.states[clip.path]);

  onDestroy(() => sharing.dismiss(clip));
</script>

{#if current && "progress" in current}
  <div class="flex h-8 items-center gap-2.5 rounded-lg bg-ash px-3" in:fade={{ duration: 150 }}>
    <span class="text-[12.5px] text-dust">Sharing</span>
    <div
      class="h-[5px] w-24 overflow-hidden rounded-full bg-smoke"
      role="progressbar"
      aria-label="Sharing"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(current.progress * 100)}
    >
      <div class="h-full rounded-full bg-signal transition-[width] duration-150 ease-linear" style:width="{current.progress * 100}%"></div>
    </div>
  </div>
{:else if current}
  <button
    type="button"
    class="flex h-8 items-center gap-2 rounded-lg bg-ash px-2.5 text-[13px] font-medium transition-colors hover:bg-smoke"
    onclick={() => shell.openLink(current.url)}
    in:fade={{ duration: 150 }}
  >
    <Check class="size-[16px] text-signal" strokeWidth={2.2} />
    Link copied
  </button>
{:else}
  <button
    type="button"
    class="flex h-8 items-center gap-2 rounded-lg px-2 text-[13px] font-medium text-dust transition-colors hover:bg-ash hover:text-bone"
    onclick={() => sharing.share(clip, mix)}
  >
    <Link class="size-[16px]" strokeWidth={1.8} />
    Share
  </button>
{/if}
