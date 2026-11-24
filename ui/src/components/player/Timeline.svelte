<script lang="ts">
  import type { Trim } from "../../bindings";

  const SHORTEST = 0.5;

  let {
    duration,
    time,
    trim,
    onseek,
    ontrim,
  }: {
    duration: number;
    time: number;
    trim: Trim;
    onseek: (time: number, precise: boolean) => void;
    ontrim: (trim: Trim, done: boolean) => void;
  } = $props();

  let bar = $state<HTMLElement>();
  let dragging = $state<"start" | "end" | "playhead" | null>(null);

  const percent = (value: number) => `${duration > 0 ? (value / duration) * 100 : 0}%`;

  function at(event: PointerEvent): number {
    const box = bar!.getBoundingClientRect();
    return Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) * duration;
  }

  function grab(event: PointerEvent, part: "start" | "end" | "playhead") {
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    dragging = part;
    move(event);
  }

  function move(event: PointerEvent) {
    if (!dragging) return;
    const value = at(event);
    if (dragging === "playhead") {
      onseek(Math.min(trim.end, Math.max(trim.start, value)), false);
      return;
    }
    const next =
      dragging === "start"
        ? { start: Math.min(value, trim.end - SHORTEST), end: trim.end }
        : { start: trim.start, end: Math.max(value, trim.start + SHORTEST) };
    ontrim(next, false);
    onseek(dragging === "start" ? next.start : next.end, false);
  }

  function release() {
    if (dragging === "start" || dragging === "end") {
      ontrim(trim, true);
      onseek(trim.start, true);
    } else if (dragging === "playhead") {
      onseek(time, true);
    }
    dragging = null;
  }
</script>

<div
  bind:this={bar}
  class="relative h-10 cursor-pointer touch-none"
  role="slider"
  tabindex="-1"
  aria-label="Position"
  aria-valuemin={0}
  aria-valuemax={duration}
  aria-valuenow={time}
  onpointerdown={(event) => grab(event, "playhead")}
  onpointermove={move}
  onpointerup={release}
  onpointercancel={release}
>
  <div class="absolute inset-x-0 top-1/2 h-[6px] -translate-y-1/2 rounded-full bg-smoke"></div>
  <div
    class="absolute top-1/2 h-[6px] -translate-y-1/2 bg-bone/20"
    style:left={percent(trim.start)}
    style:width={percent(trim.end - trim.start)}
  ></div>
  <div
    class="absolute top-1/2 h-[6px] -translate-y-1/2 bg-bone"
    style:left={percent(trim.start)}
    style:width={percent(Math.max(0, Math.min(time, trim.end) - trim.start))}
  ></div>
  <div
    class="pointer-events-none absolute top-1/2 h-5 w-[3px] -translate-1/2 rounded-full bg-bone shadow-[0_0_0_3px_var(--color-ink)]"
    style:left={percent(time)}
  ></div>
  {#each ["start", "end"] as const as part (part)}
    <button
      type="button"
      aria-label={part === "start" ? "Trim start" : "Trim end"}
      class="group absolute top-1/2 grid h-8 w-4 -translate-1/2 cursor-ew-resize place-items-center"
      style:left={percent(trim[part])}
      onpointerdown={(event) => {
        event.stopPropagation();
        grab(event, part);
      }}
    >
      <span
        class="h-7 w-[9px] rounded-[4px] bg-signal transition-transform duration-200 ease-snap group-hover:scale-y-110 {dragging ===
        part
          ? 'scale-y-110 bg-ember'
          : ''}"
      ></span>
    </button>
  {/each}
</div>
