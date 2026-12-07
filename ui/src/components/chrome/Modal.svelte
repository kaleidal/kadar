<script lang="ts">
  import type { Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, scale } from "svelte/transition";
  import { portal } from "../../lib/actions/portal";

  let {
    title,
    detail,
    width = 420,
    onclose,
    children,
    footer,
  }: {
    title: string;
    detail?: string;
    width?: number;
    onclose: () => void;
    children: Snippet;
    footer?: Snippet;
  } = $props();

  let card = $state<HTMLElement>();

  $effect(() => {
    const previous = document.activeElement as HTMLElement | null;
    card?.querySelector<HTMLElement>("input, button:not([data-close])")?.focus();
    return () => previous?.focus?.();
  });

  function key(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    onclose();
  }
</script>

<svelte:window onkeydown={key} />

<!-- Outside the app's root, so it shows over a playing video too. -->
<div use:portal class="no-drag fixed inset-0 z-50 grid place-items-center p-6">
  <button
    type="button"
    aria-label="Close"
    tabindex="-1"
    class="absolute inset-0 cursor-default bg-black/65"
    transition:fade={{ duration: 160 }}
    onclick={onclose}
  ></button>
  <div
    bind:this={card}
    role="dialog"
    aria-modal="true"
    aria-label={title}
    class="relative flex max-h-full w-full flex-col overflow-hidden rounded-[18px] border border-edge/70 bg-frame shadow-[0_24px_80px_rgb(0_0_0/0.6)]"
    style:max-width="{width}px"
    transition:scale={{ start: 0.96, duration: 180, easing: cubicOut }}
  >
    <header class="flex items-start gap-4 px-6 pt-5 pb-1">
      <div class="min-w-0 flex-1">
        <h2 class="text-[17px] font-semibold tracking-[-0.01em]">{title}</h2>
        {#if detail}<p class="mt-1 text-[13px] text-muted">{detail}</p>{/if}
      </div>
      <button
        type="button"
        data-close
        aria-label="Close"
        class="-mt-0.5 -mr-2 grid size-8 shrink-0 place-items-center rounded-lg text-muted transition-colors hover:bg-fg/8 hover:text-fg"
        onclick={onclose}
      >
        <svg viewBox="0 0 12 12" class="size-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M2 2l8 8m0-8l-8 8" /></svg>
      </button>
    </header>
    <div class="scrollbar-thin min-h-0 overflow-y-auto px-6 pt-3 pb-6">
      {@render children()}
    </div>
    {#if footer}
      <footer class="flex items-center justify-end gap-2 border-t border-edge/60 bg-panel/40 px-6 py-3.5">
        {@render footer()}
      </footer>
    {/if}
  </div>
</div>
