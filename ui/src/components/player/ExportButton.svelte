<script lang="ts">
  import Check from "~icons/solar/check-circle-bold";
  import Download from "~icons/solar/download-minimalistic-bold";
  import X from "~icons/solar/close-circle-bold";
  import { shell } from "@lantharos/sabine";
  import { onDestroy } from "svelte";
  import { fade } from "svelte/transition";
  import type { Clip, ExportQuality } from "../../bindings";
  import type { Mix } from "../../lib/edit.svelte";
  import { exports } from "../../lib/exports.svelte";

  const QUALITIES: { value: ExportQuality; label: string }[] = [
    { value: "high", label: "High" },
    { value: "balanced", label: "Balanced" },
    { value: "small", label: "Small" },
  ];

  let { clip, mix }: { clip: Clip; mix: Mix } = $props();

  let choosing = $state(false);
  const current = $derived(exports.states[clip.path]);

  onDestroy(() => exports.dismiss(clip));

  function start(quality: ExportQuality) {
    choosing = false;
    exports.start(clip, mix, quality);
  }
</script>

{#if current && "progress" in current}
  <div class="flex h-10 items-center gap-2.5 rounded-[14px] bg-chip pr-1 pl-3" in:fade={{ duration: 150 }}>
    <div
      class="h-[5px] w-24 overflow-hidden rounded-full bg-edge"
      role="progressbar"
      aria-label="Exporting"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(current.progress * 100)}
    >
      <div
        class="h-full rounded-full bg-accent transition-[width] duration-150 ease-linear"
        style:width="{current.progress * 100}%"
      ></div>
    </div>
    <span class="w-8 text-right text-[12.5px] text-muted tabular-nums">{Math.round(current.progress * 100)}%</span>
    <button
      type="button"
      aria-label="Cancel export"
      class="grid size-6 place-items-center rounded-[10px] text-muted transition-colors hover:bg-edge hover:text-fg"
      onclick={() => exports.cancel(clip)}
    >
      <X class="size-[15px]" />
    </button>
  </div>
{:else if current}
  <button
    type="button"
    class="flex h-10 items-center gap-2 rounded-[14px] bg-chip px-2.5 text-[13.5px] font-semibold transition-colors hover:bg-edge"
    onclick={() => shell.showFolder(current.folder)}
    in:fade={{ duration: 150 }}
  >
    <Check class="size-[16px]" />
    Show in folder
  </button>
{:else if choosing}
  <div
    class="flex h-10 items-center rounded-[14px] bg-chip p-[3px]"
    role="group"
    aria-label="Export quality"
    onmouseleave={() => (choosing = false)}
    in:fade={{ duration: 120 }}
  >
    {#each QUALITIES as quality (quality.value)}
      <button
        type="button"
        class="h-full rounded-[10px] px-2.5 text-[13.5px] font-semibold text-muted transition-colors hover:bg-edge hover:text-fg"
        onclick={() => start(quality.value)}
      >
        {quality.label}
      </button>
    {/each}
  </div>
{:else}
  <button
    type="button"
    class="flex h-10 items-center gap-2 rounded-[14px] bg-white/8 px-4 text-[13.5px] font-semibold text-fg transition-colors hover:bg-white/14"
    onclick={() => (choosing = true)}
  >
    <Download class="size-[16px]" />
    Export
  </button>
{/if}
