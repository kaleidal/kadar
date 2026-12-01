<script lang="ts">
  import { Check, Download, X } from "@lucide/svelte";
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
  <div class="flex h-8 items-center gap-2.5 rounded-lg bg-ash pr-1 pl-3" in:fade={{ duration: 150 }}>
    <div
      class="h-[5px] w-24 overflow-hidden rounded-full bg-smoke"
      role="progressbar"
      aria-label="Exporting"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(current.progress * 100)}
    >
      <div
        class="h-full rounded-full bg-signal transition-[width] duration-150 ease-linear"
        style:width="{current.progress * 100}%"
      ></div>
    </div>
    <span class="w-8 text-right text-[12.5px] text-dust tabular-nums">{Math.round(current.progress * 100)}%</span>
    <button
      type="button"
      aria-label="Cancel export"
      class="grid size-6 place-items-center rounded-md text-dust transition-colors hover:bg-smoke hover:text-bone"
      onclick={() => exports.cancel(clip)}
    >
      <X class="size-[15px]" strokeWidth={1.8} />
    </button>
  </div>
{:else if current}
  <button
    type="button"
    class="flex h-8 items-center gap-2 rounded-lg bg-ash px-2.5 text-[13px] font-medium transition-colors hover:bg-smoke"
    onclick={() => shell.showFolder(current.folder)}
    in:fade={{ duration: 150 }}
  >
    <Check class="size-[16px]" strokeWidth={2} />
    Show in folder
  </button>
{:else if choosing}
  <div
    class="flex h-8 items-center rounded-lg bg-ash p-[3px]"
    role="group"
    aria-label="Export quality"
    onmouseleave={() => (choosing = false)}
    in:fade={{ duration: 120 }}
  >
    {#each QUALITIES as quality (quality.value)}
      <button
        type="button"
        class="h-full rounded-md px-2.5 text-[13px] font-medium text-dust transition-colors hover:bg-smoke hover:text-bone"
        onclick={() => start(quality.value)}
      >
        {quality.label}
      </button>
    {/each}
  </div>
{:else}
  <button
    type="button"
    class="flex h-8 items-center gap-2 rounded-lg px-2 text-[13px] font-medium text-dust transition-colors hover:bg-ash hover:text-bone"
    onclick={() => (choosing = true)}
  >
    <Download class="size-[16px]" strokeWidth={1.8} />
    Export
  </button>
{/if}
