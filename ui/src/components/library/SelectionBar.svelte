<script lang="ts">
  import { shell } from "@lantharos/sabine";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Folder from "~icons/solar/folder-open-bold";
  import type { Clip } from "../../bindings";
  import { size } from "../../lib/format";
  import { library } from "../../lib/library/library.svelte";
  import { selection } from "../../lib/library/selection.svelte";
  import Button from "../chrome/Button.svelte";
  import DeleteButton from "../player/DeleteButton.svelte";

  let { clips }: { clips: Clip[] } = $props();

  const count = $derived(selection.clips.length);
  const total = $derived(selection.clips.reduce((sum, clip) => sum + clip.size, 0));
  const local = $derived(clips.filter((clip) => !clip.cloud));
  const everything = $derived(local.every((clip) => selection.has(clip)));
</script>

{#if selection.active}
  <div class="pointer-events-none absolute inset-x-0 bottom-6 z-20 flex justify-center">
    <div
      class="pointer-events-auto flex h-[60px] items-center gap-1 rounded-[18px] border border-edge/70 bg-raised py-2 pr-2 pl-2 whitespace-nowrap shadow-[0_20px_50px_rgb(0_0_0/0.55)]"
      transition:fly={{ y: 16, duration: 220, easing: cubicOut }}
    >
      <button
        type="button"
        aria-label="Clear selection"
        class="grid size-10 place-items-center rounded-[12px] text-muted transition-colors hover:bg-fg/8 hover:text-fg"
        onclick={() => selection.clear()}
      >
        <svg viewBox="0 0 12 12" class="size-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M2 2l8 8m0-8l-8 8" /></svg>
      </button>

      <div class="flex items-center gap-3 pr-3 pl-1">
        <span class="grid h-7 min-w-7 place-items-center rounded-full bg-accent px-2 text-[13px] font-bold text-on-accent tabular-nums">
          {count}
        </span>
        <span class="flex flex-col leading-tight">
          <span class="text-[14px] font-semibold">{count === 1 ? "clip" : "clips"} selected</span>
          <span class="text-[12px] text-muted tabular-nums">{size(total)}</span>
        </span>
      </div>

      {#if !everything}
        <Button variant="ghost" onclick={() => local.forEach((clip) => selection.paths.add(clip.path))}>Select all</Button>
      {/if}

      <span class="mx-2 h-7 w-px bg-edge/80"></span>

      <Button variant="ghost" external onclick={() => shell.showFolder(library.folder)}>
        <Folder class="size-[17px]" />
        Show in folder
      </Button>
      <DeleteButton labelled ondelete={() => selection.remove()} />
    </div>
  </div>
{/if}
