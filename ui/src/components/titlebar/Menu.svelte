<script lang="ts">
  import type { Snippet } from "svelte";
  import Popover from "../chrome/Popover.svelte";
  import Chip from "./Chip.svelte";

  let {
    label,
    width = 400,
    chip,
    trigger,
    children,
  }: {
    label: string;
    width?: number;
    chip?: Snippet;
    trigger?: Snippet<[boolean]>;
    children: Snippet<[() => void]>;
  } = $props();

  let open = $state(false);
  let anchor = $state<HTMLElement>();

  const toggle = () => (open = !open);
  const close = () => (open = false);
</script>

<div bind:this={anchor} class="shrink-0">
  {#if trigger}
    <button type="button" aria-label={label} class="no-drag block" onclick={toggle}>{@render trigger(open)}</button>
  {:else if chip}
    <Chip {label} active={open} onclick={toggle}>
      {@render chip()}
    </Chip>
  {/if}
</div>

<Popover bind:open {anchor} {width} {label}>
  {@render children(close)}
</Popover>
