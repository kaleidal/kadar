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
  class="flex h-[38px] items-center gap-[3px] rounded-[10px] p-[3px] transition-colors duration-200 ease-snap {recording
    ? 'bg-accent/12'
    : 'bg-panel hover:bg-chip'}"
  onclick={() => (recording = true)}
  onblur={() => (recording = false)}
>
  {#if recording}
    <span class="px-3 text-[13.5px] font-medium text-accent">Press a key</span>
  {:else}
    {#each parts(value) as part (part)}
      <kbd class="grid h-full min-w-[40px] place-items-center rounded-[8px] bg-edge px-3 font-sans text-[13.5px] font-semibold">{part}</kbd>
    {/each}
  {/if}
</button>
