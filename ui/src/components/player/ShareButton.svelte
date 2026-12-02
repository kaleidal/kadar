<script lang="ts">
  import Check from "~icons/solar/check-circle-bold";
  import Link from "~icons/solar/link-round-bold";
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
  <div class="flex h-10 items-center gap-2.5 rounded-[14px] bg-chip px-3" in:fade={{ duration: 150 }}>
    <span class="text-[12.5px] text-muted">Sharing</span>
    <div
      class="h-[5px] w-24 overflow-hidden rounded-full bg-edge"
      role="progressbar"
      aria-label="Sharing"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(current.progress * 100)}
    >
      <div class="h-full rounded-full bg-accent transition-[width] duration-150 ease-linear" style:width="{current.progress * 100}%"></div>
    </div>
  </div>
{:else if current}
  <button
    type="button"
    class="flex h-10 items-center gap-2 rounded-[14px] bg-chip px-2.5 text-[13.5px] font-semibold transition-colors hover:bg-edge"
    onclick={() => shell.openLink(current.url)}
    in:fade={{ duration: 150 }}
  >
    <Check class="size-[16px] text-accent" />
    Link copied
  </button>
{:else}
  <button
    type="button"
    class="flex h-10 items-center gap-2 rounded-[14px] bg-accent px-4 text-[13.5px] font-semibold text-on-accent transition-colors hover:bg-accent/85"
    onclick={() => sharing.share(clip, mix)}
  >
    <Link class="size-[16px]" />
    Share
  </button>
{/if}
