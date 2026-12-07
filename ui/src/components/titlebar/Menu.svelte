<script lang="ts">
  import type { Snippet } from "svelte";
  import { fly } from "svelte/transition";
  import Chip from "./Chip.svelte";

  let {
    art,
    label,
    width = 400,
    chip,
    trigger,
    children,
  }: {
    art: boolean;
    label: string;
    width?: number;
    chip?: Snippet;
    /** Draws the whole button instead of a chip, given whether the menu is open. */
    trigger?: Snippet<[boolean]>;
    children: Snippet<[() => void]>;
  } = $props();

  let open = $state(false);
  let anchor = $state<HTMLElement>();
  let panel = $state<HTMLElement>();
  let left = $state(0);
  let top = $state(0);

  function toggle() {
    if (open) return void (open = false);
    if (!anchor) return;
    const box = anchor.getBoundingClientRect();
    left = Math.max(8, Math.min(box.left, innerWidth - width - 8));
    top = box.bottom + 8;
    open = true;
  }

  const close = () => (open = false);

  function pointerdown(event: PointerEvent) {
    const target = event.target as Node;
    if (open && !panel?.contains(target) && !anchor?.contains(target)) open = false;
  }

  function keydown(event: KeyboardEvent) {
    if (!open || event.key !== "Escape") return;
    event.stopPropagation();
    open = false;
  }
</script>

<svelte:window onpointerdowncapture={pointerdown} onkeydowncapture={keydown} onresize={close} />

<div bind:this={anchor} class="shrink-0">
  {#if trigger}
    <button type="button" aria-label={label} class="no-drag block" onclick={toggle}>{@render trigger(open)}</button>
  {:else if chip}
    <Chip {art} {label} active={open} onclick={toggle}>
      {@render chip()}
    </Chip>
  {/if}
</div>

{#if open}
  <div
    bind:this={panel}
    class="no-drag fixed z-50 overflow-hidden rounded-[14px] border border-edge/70 bg-frame text-fg shadow-[0_18px_48px_rgb(0_0_0/0.5)]"
    style:left="{left}px"
    style:top="{top}px"
    style:width="{width}px"
    transition:fly={{ y: -6, duration: 150 }}
  >
    {@render children(close)}
  </div>
{/if}
