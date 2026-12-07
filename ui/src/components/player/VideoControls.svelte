<script lang="ts">
  import FullScreen from "~icons/solar/full-screen-bold";
  import Pause from "~icons/solar/pause-bold";
  import Play from "~icons/solar/play-bold";
  import QuitFullScreen from "~icons/solar/quit-full-screen-bold";
  import Loud from "~icons/solar/volume-loud-bold";
  import Off from "~icons/solar/volume-cross-bold";
  import Quiet from "~icons/solar/volume-small-bold";
  import { onMount } from "svelte";
  import { duration } from "../../lib/format";
  import { playback } from "../../lib/player/playback.svelte";
  import { portal } from "../../lib/actions/portal";
  import VolumeSlider from "../editor/VolumeSlider.svelte";

  let {
    stage,
    time,
    length,
    playing,
    hidden,
    fullscreen,
    ontoggle,
    onseek,
    onfullscreen,
  }: {
    stage: HTMLElement;
    time: number;
    length: number;
    playing: boolean;
    hidden: boolean;
    fullscreen: boolean;
    ontoggle: () => void;
    onseek: (to: number, precise: boolean) => void;
    onfullscreen: () => void;
  } = $props();

  // The video shows through a hole in the app, so the controls live outside
  // it and follow the stage's place on screen.
  let box = $state({ left: 0, top: 0, width: 0, height: 0 });
  onMount(() => {
    const measure = () => {
      const rect = stage.getBoundingClientRect();
      box = { left: rect.left, top: rect.top, width: rect.width, height: rect.height };
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(stage);
    observer.observe(document.body);
    window.addEventListener("resize", measure);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", measure);
    };
  });

  let track = $state<HTMLElement>();
  let dragging = $state(false);
  const share = $derived(length > 0 ? Math.min(1, Math.max(0, time / length)) : 0);
  const silent = $derived(playback.muted || playback.volume === 0);

  function at(event: PointerEvent) {
    const rect = track!.getBoundingClientRect();
    return Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width)) * length;
  }
</script>

<div
  use:portal
  class="pointer-events-none fixed z-30 flex flex-col justify-end overflow-hidden {fullscreen ? 'inset-0' : 'rounded-[12px]'}"
  style:left={fullscreen ? undefined : `${box.left}px`}
  style:top={fullscreen ? undefined : `${box.top}px`}
  style:width={fullscreen ? undefined : `${box.width}px`}
  style:height={fullscreen ? undefined : `${box.height}px`}
>
  <div
    style="--color-fg: white; --color-edge: rgb(255 255 255 / 0.25)"
    class="pointer-events-auto bg-[linear-gradient(to_top,rgb(0_0_0/0.7),rgb(0_0_0/0.3)_60%,transparent)] text-white transition-opacity duration-300 {fullscreen
      ? 'px-6 pt-20 pb-4'
      : 'px-4 pt-12 pb-2.5'} {hidden ? 'pointer-events-none opacity-0' : 'opacity-100'}"
  >
    <div
      bind:this={track}
      class="group relative flex h-4 items-center"
      role="slider"
      tabindex="-1"
      aria-label="Seek"
      aria-valuemin={0}
      aria-valuemax={length}
      aria-valuenow={time}
      onpointerdown={(event) => {
        dragging = true;
        track!.setPointerCapture(event.pointerId);
        onseek(at(event), false);
      }}
      onpointermove={(event) => dragging && onseek(at(event), false)}
      onpointerup={(event) => {
        if (!dragging) return;
        dragging = false;
        onseek(at(event), true);
      }}
      onpointercancel={() => (dragging = false)}
    >
      <div class="h-[3px] w-full overflow-hidden rounded-full bg-white/25 transition-[height] duration-150 group-hover:h-[5px] {dragging ? 'h-[5px]' : ''}">
        <div class="h-full bg-accent" style:width="{share * 100}%"></div>
      </div>
      <span
        class="absolute size-3 -translate-x-1/2 rounded-full bg-accent shadow-md shadow-black/40 transition-transform duration-150 {dragging
          ? 'scale-100'
          : 'scale-0 group-hover:scale-100'}"
        style:left="{share * 100}%"
      ></span>
    </div>

    <div class="flex h-9 items-center gap-1">
      <button
        type="button"
        aria-label={playing ? "Pause" : "Play"}
        class="-ml-1.5 grid size-9 place-items-center rounded-lg transition-colors hover:bg-white/10"
        onclick={ontoggle}
      >
        {#if playing}<Pause class="size-[19px]" />{:else}<Play class="size-[19px]" />{/if}
      </button>
      <div class="group/volume flex items-center">
        <button
          type="button"
          aria-label={silent ? "Unmute" : "Mute"}
          class="grid size-9 place-items-center rounded-lg transition-colors hover:bg-white/10"
          onclick={() => (playback.muted = !playback.muted)}
        >
          {#if silent}<Off class="size-[19px]" />{:else if playback.volume < 0.5}<Quiet class="size-[19px]" />{:else}<Loud class="size-[19px]" />{/if}
        </button>
        <div class="w-0 overflow-hidden transition-[width] duration-200 group-hover/volume:w-[84px] group-focus-within/volume:w-[84px]">
          <div class="pr-3 pl-1.5">
            <VolumeSlider
              label="Volume"
              width="w-[66px]"
              value={playback.muted ? 0 : playback.volume}
              onchange={(value) => {
                playback.volume = value;
                playback.muted = false;
              }}
              ondone={() => playback.save()}
            />
          </div>
        </div>
      </div>
      <span class="ml-1.5 text-[13px] font-medium tabular-nums">
        {duration(time)} <span class="text-white/60">/ {duration(length)}</span>
      </span>
      <button
        type="button"
        aria-label={fullscreen ? "Exit fullscreen" : "Fullscreen"}
        title={fullscreen ? "Exit fullscreen (F)" : "Fullscreen (F)"}
        class="-mr-1.5 ml-auto grid size-9 place-items-center rounded-lg transition-colors hover:bg-white/10"
        onclick={onfullscreen}
      >
        {#if fullscreen}<QuitFullScreen class="size-[19px]" />{:else}<FullScreen class="size-[19px]" />{/if}
      </button>
    </div>
  </div>
</div>
