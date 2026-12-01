<script lang="ts">
  import { Pause, Play, Redo2, RotateCcw, Scissors, Trash2, Undo2, ZoomIn } from "@lucide/svelte";
  import type { Editor } from "../../lib/edit.svelte";
  import { timecode } from "../../lib/format";

  let {
    editor,
    time,
    playing,
    zoom = $bindable(1),
    limit,
    ontoggle,
  }: { editor: Editor; time: number; playing: boolean; zoom: number; limit: number; ontoggle: () => void } = $props();

  let bar = $state<HTMLElement>();
  let zooming = false;

  const level = $derived(limit > 1 ? Math.log(zoom) / Math.log(limit) : 0);

  function setZoom(event: PointerEvent) {
    const box = bar!.getBoundingClientRect();
    zoom = Math.exp(Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) * Math.log(limit));
  }

  const tools = $derived([
    { label: "Split at playhead", icon: Scissors, run: () => editor.split(time), enabled: true },
    {
      label: "Delete segment",
      icon: Trash2,
      run: () => editor.selected !== null && editor.remove(editor.selected),
      enabled: editor.selected !== null && editor.segments.length > 1,
    },
    { label: "Undo", icon: Undo2, run: () => editor.undo(), enabled: editor.past.length > 0 },
    { label: "Redo", icon: Redo2, run: () => editor.redo(), enabled: editor.future.length > 0 },
    { label: "Reset edits", icon: RotateCcw, run: () => editor.reset(), enabled: editor.edited },
  ]);
</script>

<div class="flex items-center gap-4">
  <button
    type="button"
    aria-label={playing ? "Pause" : "Play"}
    class="grid size-10 shrink-0 place-items-center rounded-full bg-bone text-ink transition-transform duration-200 ease-snap hover:scale-105 active:scale-95"
    onclick={ontoggle}
  >
    {#if playing}
      <Pause class="size-[17px]" fill="currentColor" strokeWidth={0} />
    {:else}
      <Play class="ml-0.5 size-[17px]" fill="currentColor" strokeWidth={0} />
    {/if}
  </button>
  <span class="w-[118px] shrink-0 text-[13.5px] tabular-nums">
    {timecode(time)}<span class="text-dust">{" / "}{timecode(editor.length)}</span>
  </span>

  <div class="flex items-center gap-0.5" role="toolbar" aria-label="Edit">
    {#each tools as tool (tool.label)}
      <button
        type="button"
        aria-label={tool.label}
        class="grid size-8 place-items-center rounded-lg text-dust transition-colors enabled:hover:bg-ash enabled:hover:text-bone disabled:opacity-35"
        disabled={!tool.enabled}
        onclick={tool.run}
      >
        <tool.icon class="size-[17px]" strokeWidth={1.8} />
      </button>
    {/each}
  </div>

  <div class="ml-auto flex items-center gap-2.5 text-dust">
    <ZoomIn class="size-[16px]" strokeWidth={1.8} />
    <div
      bind:this={bar}
      class="group relative h-5 w-28 cursor-pointer touch-none"
      role="slider"
      tabindex="-1"
      aria-label="Zoom"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(level * 100)}
      onpointerdown={(event) => {
        (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
        zooming = true;
        setZoom(event);
      }}
      onpointermove={(event) => zooming && setZoom(event)}
      onpointerup={() => (zooming = false)}
    >
      <div class="absolute inset-x-0 top-1/2 h-1 -translate-y-1/2 rounded-full bg-smoke"></div>
      <div class="absolute top-1/2 left-0 h-1 -translate-y-1/2 rounded-full bg-dust" style:width="{level * 100}%"></div>
      <div
        class="absolute top-1/2 size-3 -translate-1/2 rounded-full bg-bone transition-transform duration-150 ease-snap group-hover:scale-110"
        style:left="{level * 100}%"
      ></div>
    </div>
  </div>
</div>
