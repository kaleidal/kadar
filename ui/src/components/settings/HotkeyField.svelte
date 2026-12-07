<script lang="ts">
  import type { Hotkey } from "../../bindings";
  import { fromEvent, parts } from "../../lib/recording/hotkey";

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
  class="-mr-1 flex h-[38px] items-center gap-1.5 rounded-[10px] px-1 transition-colors duration-200 ease-snap {recording
    ? 'bg-accent/12'
    : 'hover:bg-fg/6'}"
  onclick={() => (recording = true)}
  onblur={() => (recording = false)}
>
  {#if recording}
    <span class="px-3 text-[13.5px] font-medium text-accent">Press a key</span>
  {:else}
    {#each parts(value) as part (part)}
      <kbd class="rounded-[8px] border border-edge/70 bg-panel px-3 py-1.5 font-sans text-[13.5px] font-semibold">{part}</kbd>
    {/each}
  {/if}
</button>
