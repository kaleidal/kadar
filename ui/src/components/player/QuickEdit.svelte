<script lang="ts">
  import Back from "~icons/solar/rewind-5-seconds-back-bold";
  import Forward from "~icons/solar/rewind-5-seconds-forward-bold";
  import Gamepad from "~icons/solar/gamepad-bold";
  import Microphone from "~icons/solar/microphone-bold";
  import Monitor from "~icons/solar/monitor-bold";
  import Pause from "~icons/solar/pause-bold";
  import Play from "~icons/solar/play-bold";
  import Restart from "~icons/solar/restart-bold";
  import Scissors from "~icons/solar/scissors-bold";
  import Loud from "~icons/solar/volume-loud-bold";
  import { appearance } from "../../lib/appearance.svelte";
  import { SHORTEST, type AudioLane, type Editor } from "../../lib/player/edit.svelte";
  import { outside } from "../../lib/actions/outside";
  import { portal } from "../../lib/actions/portal";
  import type { Preview } from "../../lib/player/preview.svelte";
  import { drawFilmstrip, prepare } from "../editor/lanes";
  import { drawRuler } from "../editor/ruler";
  import VolumeSlider from "../editor/VolumeSlider.svelte";

  const RULER = 22;
  const STRIP = 52;
  const STEP = 5;
  const END = 0.03;

  let {
    editor,
    preview,
    audio,
    time,
    playing,
    ontoggle,
    onseek,
    onopen,
  }: {
    editor: Editor;
    preview: Preview;
    audio: AudioLane[];
    time: number;
    playing: boolean;
    ontoggle: () => void;
    onseek: (to: number, precise: boolean) => void;
    onopen: () => void;
  } = $props();

  let lane = $state<HTMLElement>();
  let width = $state(0);
  let rulerCanvas = $state<HTMLCanvasElement>();
  let stripCanvas = $state<HTMLCanvasElement>();
  let handle = $state<"start" | "end" | null>(null);
  let scrubbing = $state(false);

  const scale = $derived(width / Math.max(editor.duration, 0.1));
  const first = $derived(editor.segments[0]);
  const last = $derived(editor.segments[editor.segments.length - 1]);
  const playhead = $derived(editor.toSource(time));
  /** The parts of the source the edit leaves out, dimmed on the filmstrip. */
  const cut = $derived(
    [{ start: 0, end: first.start }, ...editor.segments.slice(1).map((segment, index) => ({ start: editor.segments[index].end, end: segment.start })), { start: last.end, end: editor.duration }].filter(
      (gap) => gap.end - gap.start > 0.001,
    ),
  );

  $effect(() => {
    if (!rulerCanvas || !stripCanvas || width === 0) return;
    drawRuler(prepare(rulerCanvas, width, RULER), scale, 0, width, RULER, { tick: appearance.color("edge"), label: appearance.color("muted") });
    const strip = prepare(stripCanvas, width, STRIP);
    const view = { segments: [{ start: 0, end: editor.duration }], starts: [0], scale, scroll: 0, width: width + 2, radius: appearance.square ? 0 : 8 };
    if (preview.filmstrip) drawFilmstrip(strip, view, STRIP, preview.filmstrip, appearance.color("chip"));
    else {
      strip.fillStyle = appearance.color("chip");
      strip.beginPath();
      strip.roundRect(0, 0, width, STRIP, view.radius);
      strip.fill();
    }
  });

  function sourceAt(event: PointerEvent) {
    const box = lane!.getBoundingClientRect();
    return Math.min(editor.duration, Math.max(0, (event.clientX - box.left) / scale));
  }

  /** Where `source` lands in the edited clip, or the next part the edit keeps. */
  function editedAt(source: number) {
    const inside = editor.toEdited(source);
    if (inside !== null) return inside;
    const next = editor.nextStart(source);
    return next === null ? editor.length - END : (editor.toEdited(next) ?? 0);
  }

  function down(event: PointerEvent) {
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    scrubbing = true;
    onseek(editedAt(sourceAt(event)), false);
  }

  function grab(event: PointerEvent, edge: "start" | "end") {
    event.preventDefault();
    event.stopPropagation();
    lane!.setPointerCapture(event.pointerId);
    editor.grab();
    handle = edge;
  }

  function move(event: PointerEvent) {
    if (handle === "start") {
      editor.trimTo(Math.min(sourceAt(event), last.end - SHORTEST), last.end);
      onseek(0, false);
    } else if (handle === "end") {
      editor.trimTo(first.start, Math.max(sourceAt(event), first.start + SHORTEST));
      onseek(editor.length - END, false);
    } else if (scrubbing) {
      onseek(editedAt(sourceAt(event)), false);
    }
  }

  function up() {
    if (handle) editor.release();
    if (handle || scrubbing) onseek(time, true);
    handle = null;
    scrubbing = false;
  }

  let mixing = $state(false);
  let adjusting = false;
  let mixButton = $state<HTMLElement>();
  let mixClosed = 0;
  let mixAt = $state({ right: 0, bottom: 0 });

  function openMix() {
    if (performance.now() - mixClosed < 250) return;
    const box = mixButton!.getBoundingClientRect();
    mixAt = { right: window.innerWidth - box.right, bottom: window.innerHeight - box.top + 8 };
    mixing = true;
  }

  function closeMix() {
    mixing = false;
    mixClosed = performance.now();
  }

  function icon(name: string) {
    if (/game|shipping|client|\.exe$/i.test(name)) return Gamepad;
    if (/mic/i.test(name)) return Microphone;
    if (/desktop|system|all/i.test(name)) return Monitor;
    return Loud;
  }

  const reset = $derived(editor.volumes.some((volume, index) => volume !== editor.defaults[index]));
</script>

<div class="flex flex-col gap-1 px-5 pt-2.5 pb-4 select-none">
  <div class="relative flex h-11 items-center gap-2">
    {#if editor.dirty}
      <button
        type="button"
        class="h-9 rounded-[10px] border border-edge px-3.5 text-[13.5px] font-medium transition-colors hover:bg-chip"
        onclick={() => editor.discard()}
      >
        Cancel
      </button>
      <button
        type="button"
        class="h-9 rounded-[10px] bg-fg px-3.5 text-[13.5px] font-medium text-panel transition-opacity hover:opacity-85"
        onclick={() => editor.keep()}
      >
        Save edits
      </button>
    {:else}
      <button
        type="button"
        class="flex h-9 items-center gap-2 rounded-[10px] border border-edge px-3.5 text-[13.5px] font-medium transition-colors hover:bg-chip"
        onclick={onopen}
      >
        <Scissors class="size-4" />
        Open in editor
      </button>
    {/if}

    <div class="absolute left-1/2 flex -translate-x-1/2 items-center gap-1.5">
      <button
        type="button"
        aria-label="Back 5 seconds"
        class="grid size-9 place-items-center rounded-lg text-fg/85 transition-colors hover:bg-chip hover:text-fg"
        onclick={() => onseek(time - STEP, true)}
      >
        <Back class="size-[20px]" />
      </button>
      <button
        type="button"
        aria-label={playing ? "Pause" : "Play"}
        class="grid size-10 place-items-center rounded-lg transition-colors hover:bg-chip"
        onclick={ontoggle}
      >
        {#if playing}<Pause class="size-[22px]" />{:else}<Play class="size-[22px]" />{/if}
      </button>
      <button
        type="button"
        aria-label="Forward 5 seconds"
        class="grid size-9 place-items-center rounded-lg text-fg/85 transition-colors hover:bg-chip hover:text-fg"
        onclick={() => onseek(time + STEP, true)}
      >
        <Forward class="size-[20px]" />
      </button>
    </div>

    {#if audio.length > 0}
      <button
        bind:this={mixButton}
        type="button"
        aria-label="Audio"
        aria-expanded={mixing}
        class="ml-auto grid size-9 place-items-center rounded-lg transition-colors hover:bg-chip {mixing ? 'bg-chip text-fg' : 'text-fg/85'}"
        onclick={() => (mixing ? closeMix() : openMix())}
      >
        <Loud class="size-[19px]" />
      </button>
    {/if}
  </div>

  <div
    bind:this={lane}
    bind:clientWidth={width}
    class="relative touch-none"
    style:height="{RULER + 4 + STRIP}px"
    role="group"
    aria-label="Trim"
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
  >
    <canvas
      bind:this={rulerCanvas}
      class="block"
      style:width="{width}px"
      style:height="{RULER}px"
      onpointerdown={down}
    ></canvas>
    <div class="relative mt-1" style:height="{STRIP}px" role="presentation" onpointerdown={down}>
      <canvas bind:this={stripCanvas} class="block" style:width="{width}px" style:height="{STRIP}px"></canvas>
      {#each cut as gap (gap.start)}
        <div class="pointer-events-none absolute inset-y-0 bg-black/65" style:left="{gap.start * scale}px" style:width="{(gap.end - gap.start) * scale}px"></div>
      {/each}
      <div
        class="absolute inset-y-0 rounded-[8px] border-y-2 border-white"
        style:left="{first.start * scale}px"
        style:width="{(last.end - first.start) * scale}px"
        role="presentation"
      >
        {#each ["start", "end"] as const as edge (edge)}
          <span
            class="absolute -inset-y-0.5 flex w-3 cursor-ew-resize items-center justify-center bg-white {edge === 'start'
              ? '-left-px rounded-l-[8px]'
              : '-right-px rounded-r-[8px]'}"
            role="separator"
            aria-label={edge === "start" ? "Trim start" : "Trim end"}
            onpointerdown={(event) => grab(event, edge)}
          >
            <span class="h-4 w-[2px] rounded-full bg-black/45"></span>
          </span>
        {/each}
      </div>
    </div>
    <div class="pointer-events-none absolute top-0 bottom-0 w-[2px] -translate-x-1/2 bg-accent" style:left="{playhead * scale}px">
      <span class="absolute top-0 left-1/2 h-2.5 w-2.5 -translate-x-1/2 rounded-b-[3px] bg-accent"></span>
    </div>
  </div>
</div>

{#if mixing}
  <div
    use:portal
    use:outside={closeMix}
    class="fixed z-40 w-[320px] rounded-[14px] border border-edge/70 bg-raised p-4 shadow-2xl shadow-black/50"
    style:right="{mixAt.right}px"
    style:bottom="{mixAt.bottom}px"
    role="dialog"
    aria-label="Audio"
  >
    <div class="mb-3 flex items-center">
      <p class="text-[14.5px] font-semibold">Audio</p>
      <button
        type="button"
        aria-label="Reset audio"
        title="Reset audio"
        class="ml-auto grid size-7 place-items-center rounded-lg text-muted transition-colors enabled:hover:bg-chip enabled:hover:text-fg disabled:opacity-35"
        disabled={!reset}
        onclick={() => {
          editor.grab();
          editor.defaults.forEach((volume, index) => editor.setVolume(index, volume));
          editor.release();
        }}
      >
        <Restart class="size-4" />
      </button>
    </div>
    <div class="flex flex-col gap-3">
      {#each audio as { track, name } (track)}
        {@const Icon = icon(name)}
        <div class="flex items-center gap-3">
          {#if /discord/i.test(name)}
            <svg viewBox="0 0 24 24" class="size-[18px] shrink-0 text-muted" fill="currentColor" aria-hidden="true">
              <path
                d="M20.3 4.4A19.6 19.6 0 0 0 15.4 3l-.6 1.3a18 18 0 0 0-5.6 0L8.6 3a19.5 19.5 0 0 0-4.9 1.5C.6 9.1-.3 13.6.2 18.1a19.7 19.7 0 0 0 6 3l1.3-2.1c-.7-.3-1.4-.6-2-1l.5-.4a14 14 0 0 0 12 0l.5.4c-.6.4-1.3.7-2 1l1.3 2.1a19.6 19.6 0 0 0 6-3c.5-5.2-.9-9.7-3.5-13.7ZM8 15.3c-1.2 0-2.2-1.1-2.2-2.4S6.8 10.5 8 10.5s2.2 1.1 2.2 2.4-1 2.4-2.2 2.4Zm8 0c-1.2 0-2.2-1.1-2.2-2.4s1-2.4 2.2-2.4 2.2 1.1 2.2 2.4-1 2.4-2.2 2.4Z"
              />
            </svg>
          {:else}
            <Icon class="size-[18px] shrink-0 text-muted" />
          {/if}
          <div class="min-w-0 flex-1">
            <div class="flex items-baseline text-[13px]">
              <span class="truncate font-medium">{name}</span>
              <span class="ml-auto pl-2 text-muted tabular-nums">{Math.round((editor.volumes[track] ?? 1) * 100)}%</span>
            </div>
            <VolumeSlider
              label="{name} volume"
              width="w-full"
              value={editor.volumes[track] ?? 1}
              onchange={(value) => {
                if (!adjusting) editor.grab();
                adjusting = true;
                editor.setVolume(track, value);
              }}
              ondone={() => {
                adjusting = false;
                editor.release();
              }}
            />
          </div>
        </div>
      {/each}
    </div>
  </div>
{/if}
