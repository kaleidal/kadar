<script lang="ts">
  import { Film } from "@lucide/svelte";
  import type { Editor } from "../../lib/edit.svelte";
  import type { Preview } from "../../lib/preview.svelte";
  import { drawFilmstrip, drawWaveform, prepare, type View } from "./lanes";
  import { drawRuler } from "./ruler";
  import TrackHeader from "./TrackHeader.svelte";

  const RULER = 26;
  const VIDEO = 64;
  const AUDIO = 44;
  const GAP = 6;
  const HEADER = 136;
  const MOST_PIXELS_PER_SECOND = 400;

  let {
    editor,
    preview,
    names,
    time,
    playing,
    zoom = $bindable(1),
    limit = $bindable(1),
    onseek,
  }: {
    editor: Editor;
    preview: Preview;
    names: string[];
    time: number;
    playing: boolean;
    zoom: number;
    limit: number;
    onseek: (time: number, precise: boolean) => void;
  } = $props();

  let scroller = $state<HTMLElement>();
  let width = $state(0);
  let scroll = $state(0);
  let rulerCanvas = $state<HTMLCanvasElement>();
  let videoCanvas = $state<HTMLCanvasElement>();
  let audioCanvases = $state<HTMLCanvasElement[]>([]);
  let dragging = $state<{ index: number; edge: "start" | "end"; source: number; x: number } | null>(null);
  let scrubbing = false;
  let adjusting = false;

  const fit = $derived(width / Math.max(editor.duration, 0.1));
  const scale = $derived(fit * zoom);
  const content = $derived(Math.max(width, editor.length * scale));
  const lanes = $derived(VIDEO + names.length * (AUDIO + GAP));

  $effect(() => {
    limit = Math.max(1, MOST_PIXELS_PER_SECOND / Math.max(fit, 0.001));
  });

  function colors() {
    const style = getComputedStyle(document.documentElement);
    const color = (name: string) => style.getPropertyValue(`--color-${name}`).trim();
    return { coal: color("coal"), ash: color("ash"), smoke: color("smoke"), dust: color("dust"), bone: color("bone"), signal: color("signal") };
  }

  $effect(() => {
    if (!rulerCanvas || !videoCanvas || width === 0) return;
    const palette = colors();
    const view: View = { segments: editor.segments, starts: editor.starts, scale, scroll, width };
    drawRuler(prepare(rulerCanvas, width, RULER), scale, scroll, width, RULER, { tick: palette.smoke, label: palette.dust });
    const video = prepare(videoCanvas, width, VIDEO);
    if (preview.filmstrip) drawFilmstrip(video, view, VIDEO, preview.filmstrip, palette.ash);
    else drawWaveform(video, view, VIDEO, undefined, 1, { background: palette.ash, wave: palette.smoke });
    audioCanvases.forEach((canvas, track) => {
      if (!canvas) return;
      const muted = editor.volumes[track] === 0;
      drawWaveform(prepare(canvas, width, AUDIO), view, AUDIO, preview.waveforms?.tracks[track], preview.waveforms?.perSecond ?? 1, {
        background: palette.coal,
        wave: muted ? palette.smoke : palette.dust,
      });
    });
  });

  $effect(() => {
    if (!playing || !scroller) return;
    const x = time * scale;
    if (x < scroll || x > scroll + width - 24) scroller.scrollLeft = Math.max(0, x - 48);
  });

  function timeAt(event: PointerEvent) {
    const box = scroller!.getBoundingClientRect();
    return Math.min(editor.length, Math.max(0, (event.clientX - box.left + scroll) / scale));
  }

  function scrub(event: PointerEvent) {
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    scrubbing = true;
    onseek(timeAt(event), false);
  }

  function select(event: PointerEvent, index: number) {
    editor.selected = index;
    scrub(event);
  }

  function grabEdge(event: PointerEvent, index: number, edge: "start" | "end") {
    event.preventDefault();
    event.stopPropagation();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    editor.grab();
    editor.selected = index;
    dragging = { index, edge, source: editor.segments[index][edge], x: event.clientX };
  }

  function move(event: PointerEvent) {
    if (dragging) {
      editor.moveEdge(dragging.index, dragging.edge, dragging.source + (event.clientX - dragging.x) / scale);
      const segment = editor.segments[dragging.index];
      onseek(editor.starts[dragging.index] + (dragging.edge === "start" ? 0 : segment.end - segment.start - 0.01), false);
    } else if (scrubbing) {
      onseek(timeAt(event), false);
    }
  }

  function release() {
    if (dragging) {
      editor.release();
      dragging = null;
    }
    if (scrubbing) onseek(time, true);
    scrubbing = false;
  }

  function wheel(event: WheelEvent) {
    if (!scroller) return;
    if (event.ctrlKey || event.metaKey) {
      event.preventDefault();
      const box = scroller.getBoundingClientRect();
      const x = event.clientX - box.left;
      const anchor = (x + scroll) / scale;
      zoom = Math.min(limit, Math.max(1, zoom * Math.exp(-event.deltaY * 0.0025)));
      requestAnimationFrame(() => (scroller!.scrollLeft = anchor * fit * zoom - x));
    } else if (zoom > 1 && Math.abs(event.deltaY) > Math.abs(event.deltaX)) {
      event.preventDefault();
      scroller.scrollLeft += event.deltaY;
    }
  }

  function volume(track: number, value: number) {
    if (!adjusting) editor.grab();
    adjusting = true;
    editor.setVolume(track, value);
  }

  function settle() {
    adjusting = false;
    editor.release();
  }
</script>

<div class="flex select-none" style:height="{RULER + GAP + lanes}px">
  <div class="flex shrink-0 flex-col" style:width="{HEADER}px" style:padding-top="{RULER + GAP}px">
    <div class="flex items-center gap-2.5 pl-2.5 text-[12px] font-medium" style:height="{VIDEO}px">
      <Film class="size-[15px] text-dust" strokeWidth={1.8} />
      Video
    </div>
    {#each names as name, track (track)}
      <div style:height="{AUDIO}px" style:margin-top="{GAP}px">
        <TrackHeader {name} volume={editor.volumes[track]} onchange={(value) => volume(track, value)} ondone={settle} />
      </div>
    {/each}
  </div>

  <div
    bind:this={scroller}
    bind:clientWidth={width}
    onscroll={() => (scroll = scroller!.scrollLeft)}
    class="scrollbar-thin relative min-w-0 flex-1 touch-none overflow-x-auto overflow-y-hidden"
    role="group"
    aria-label="Timeline"
    onwheel={wheel}
    onpointermove={move}
    onpointerup={release}
    onpointercancel={release}
  >
    <div class="relative h-full" style:width="{content}px">
      <canvas
        bind:this={rulerCanvas}
        class="sticky left-0 block cursor-pointer"
        style:width="{width}px"
        style:height="{RULER}px"
        onpointerdown={scrub}
      ></canvas>
      <div class="sticky left-0" style:width="{width}px" style:margin-top="{GAP}px">
        <canvas bind:this={videoCanvas} class="block" style:width="{width}px" style:height="{VIDEO}px"></canvas>
        {#each names as _, track (track)}
          <canvas
            bind:this={audioCanvases[track]}
            class="block"
            style:width="{width}px"
            style:height="{AUDIO}px"
            style:margin-top="{GAP}px"
          ></canvas>
        {/each}
      </div>

      {#each editor.segments as segment, index (index)}
        {@const selected = editor.selected === index}
        <div
          class="group absolute rounded-[7px] ring-inset transition-shadow duration-150 {selected
            ? 'ring-2 ring-signal'
            : 'ring-1 ring-transparent hover:ring-bone/25'}"
          style:left="{editor.starts[index] * scale}px"
          style:width="{Math.max(0, (segment.end - segment.start) * scale - 2)}px"
          style:top="{RULER + GAP}px"
          style:height="{lanes}px"
          role="button"
          tabindex="-1"
          aria-label="Segment {index + 1}"
          aria-pressed={selected}
          onpointerdown={(event) => select(event, index)}
        >
          {#each ["start", "end"] as const as edge (edge)}
            <span
              class="absolute inset-y-0 w-2.5 cursor-ew-resize {edge === 'start' ? 'left-0' : 'right-0'}"
              role="separator"
              aria-label={edge === "start" ? "Trim segment start" : "Trim segment end"}
              onpointerdown={(event) => grabEdge(event, index, edge)}
            >
              <span
                class="absolute inset-y-2 w-1 rounded-full bg-signal opacity-0 transition-opacity duration-150 group-hover:opacity-100 {edge ===
                'start'
                  ? 'left-1'
                  : 'right-1'} {selected || dragging?.index === index ? 'opacity-100' : ''}"
              ></span>
            </span>
          {/each}
        </div>
      {/each}

      <div
        class="pointer-events-none absolute top-0 bottom-0 w-[2px] -translate-x-1/2 bg-bone"
        style:left="{time * scale}px"
      >
        <span class="absolute -top-px left-1/2 h-3 w-2.5 -translate-x-1/2 rounded-b-[3px] bg-bone"></span>
      </div>
    </div>
  </div>
</div>
