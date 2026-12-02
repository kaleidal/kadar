<script lang="ts">
  import type { Hotkey } from "../../bindings";
  import { fromEvent, parts } from "../../lib/hotkey";

  let { value, label, onchange }: { value: Hotkey; label: string; onchange: (value: Hotkey) => void } = $props();

  let recording = $state(false);
  let button = $state<HTMLButtonElement>();

  function record(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.code === "Escape") return button?.blur();
    const hotkey = fromEvent(event);
    if (!hotkey) return;
    button?.blur();
    onchange(hotkey);
  }
</script>

<svelte:window onkeydowncapture={record} />

<button
  bind:this={button}
  type="button"
  aria-label={label}
  aria-pressed={recording}
  class="-mr-1 flex h-[34px] items-center gap-1.5 rounded-full px-1 transition-colors duration-200 ease-snap {recording
    ? 'bg-accent/12'
    : 'hover:bg-raised/60'}"
  onclick={() => (recording = true)}
  onblur={() => (recording = false)}
>
  {#if recording}
    <span class="px-3 text-[13px] font-medium text-accent">Press a key</span>
  {:else}
    {#each parts(value) as part (part)}
      <kbd class="rounded-lg bg-raised px-3 py-1.5 font-sans text-[13px] font-medium shadow-[inset_0_-2px_0_0_var(--color-panel)]">{part}</kbd>
    {/each}
  {/if}
</button>
