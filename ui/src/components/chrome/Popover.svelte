<script lang="ts">
  import type { Snippet } from "svelte";
  import { fly } from "svelte/transition";
  import { outside } from "../../lib/actions/outside";
  import { portal } from "../../lib/actions/portal";

  const GAP = 8;
  const MARGIN = 8;

  let {
    open = $bindable(),
    anchor,
    width,
    side = "below",
    align = "start",
    label,
    role = "dialog",
    children,
  }: {
    open: boolean;
    anchor: HTMLElement | undefined;
    width: number;
    side?: "below" | "above";
    align?: "start" | "end";
    label: string;
    role?: "dialog" | "menu";
    children: Snippet;
  } = $props();

  const place = $derived.by(() => {
    if (!open || !anchor) return null;
    const box = anchor.getBoundingClientRect();
    const wanted = align === "start" ? box.left : box.right - width;
    return {
      left: Math.max(MARGIN, Math.min(wanted, innerWidth - width - MARGIN)),
      top: side === "below" ? box.bottom + GAP : null,
      bottom: side === "above" ? innerHeight - box.top + GAP : null,
    };
  });

  function leave(event: Event) {
    if (!anchor?.contains(event.target as Node)) open = false;
  }
</script>

<svelte:window onresize={() => (open = false)} />

{#if place}
  <div
    use:portal
    use:outside={leave}
    class="no-drag fixed z-50 overflow-hidden rounded-[14px] border border-edge/60 bg-raised text-fg shadow-[0_18px_48px_rgb(0_0_0/0.5)]"
    style:left="{place.left}px"
    style:top={place.top === null ? null : `${place.top}px`}
    style:bottom={place.bottom === null ? null : `${place.bottom}px`}
    style:width="{width}px"
    {role}
    aria-label={label}
    transition:fly={{ y: side === "below" ? -6 : 6, duration: 150 }}
  >
    {@render children()}
  </div>
{/if}
