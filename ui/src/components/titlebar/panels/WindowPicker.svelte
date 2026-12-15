<script lang="ts">
  import WindowFrame from "~icons/solar/window-frame-bold";
  import { onMount } from "svelte";
  import type { Window } from "../../../bindings";
  import { clipper } from "../../../lib/recording/clipper.svelte";

  let { back, close }: { back: () => void; close: () => void } = $props();

  let windows = $state<Window[] | null>(null);

  onMount(async () => {
    windows = await clipper.windows();
  });

  async function pick(window: Window) {
    close();
    await clipper.choose(window);
  }
</script>

<div class="flex h-12 items-center gap-2 px-2.5">
  <button
    type="button"
    aria-label="Back"
    class="grid size-8 place-items-center rounded-[8px] text-muted transition-colors hover:bg-fg/5 hover:text-fg"
    onclick={back}
  >
    <svg viewBox="0 0 12 12" class="size-3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 2.5L4 6l3.5 3.5" /></svg>
  </button>
  <span class="text-[14.5px] font-semibold">Choose a window</span>
</div>

<div class="mb-2 max-h-[300px] overflow-y-auto px-2">
  {#if windows === null}
    <p class="px-3 py-6 text-center text-[13.5px] text-muted">Looking for windows</p>
  {:else if windows.length === 0}
    <p class="px-3 py-6 text-center text-[13.5px] text-muted">No windows are open</p>
  {:else}
    {#each windows as window (window.handle ?? `${window.appId}:${window.title}`)}
      <button
        type="button"
        class="flex w-full items-center gap-3 rounded-[10px] px-2.5 py-2 text-left transition-colors hover:bg-fg/5"
        onclick={() => pick(window)}
      >
        <span class="grid size-9 shrink-0 place-items-center rounded-[9px] bg-raised text-muted">
          <WindowFrame class="size-[18px]" />
        </span>
        <span class="min-w-0">
          <span class="block truncate text-[14px] font-medium">{window.title}</span>
          {#if window.appId}<span class="block truncate text-[12.5px] text-muted">{window.appId}</span>{/if}
        </span>
      </button>
    {/each}
  {/if}
</div>
