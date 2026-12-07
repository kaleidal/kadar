<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    variant = "secondary",
    type = "button",
    disabled = false,
    wide = false,
    external = false,
    onclick,
    children,
  }: {
    variant?: "primary" | "secondary" | "subtle" | "ghost" | "danger";
    type?: "button" | "submit";
    disabled?: boolean;
    wide?: boolean;
    /** Takes you out of Kadar, to the browser or a folder. Only these get the hand cursor. */
    external?: boolean;
    onclick?: () => void;
    children: Snippet;
  } = $props();

  const VARIANTS = {
    primary: "bg-accent text-on-accent enabled:hover:bg-accent/85",
    secondary: "bg-chip text-fg enabled:hover:bg-edge",
    subtle: "bg-fg/8 text-fg enabled:hover:bg-fg/14",
    ghost: "text-muted enabled:hover:bg-fg/8 enabled:hover:text-fg",
    danger: "bg-danger/12 text-danger enabled:hover:bg-danger/20",
  } as const;
</script>

<button
  {type}
  {disabled}
  {onclick}
  class="inline-flex h-9 shrink-0 items-center justify-center gap-2 rounded-[10px] px-4 text-[13.5px] font-medium whitespace-nowrap transition-colors duration-150 disabled:opacity-45 {VARIANTS[
    variant
  ]} {wide ? 'w-full' : ''} {external ? 'enabled:cursor-pointer' : ''}"
>
  {@render children()}
</button>
