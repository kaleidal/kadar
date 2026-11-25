<script lang="ts">
  import { ArrowLeft, FolderOpen, Pause, Play } from "@lucide/svelte";
  import { fileUrl, NativeVideo, shell, type NativeVideoAudioTrack } from "@lantharos/sabine";
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import type { Clip, Trim } from "../../bindings";
  import { duration as format } from "../../lib/format";
  import { library } from "../../lib/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import { problem } from "../../lib/report.svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import ExportButton from "./ExportButton.svelte";
  import ShareButton from "./ShareButton.svelte";
  import NameField from "./NameField.svelte";
  import Timeline from "./Timeline.svelte";
  import AudioTracks from "./AudioTracks.svelte";

  const STEP = 5;
  const CONTROLS = 56;

  let { clip, root }: { clip: Clip; root: HTMLElement } = $props();

  let stage = $state<HTMLElement>();
  let video = $state<NativeVideo | null>(null);
  let ready = $state(false);
  let playing = $state(false);
  let time = $state(0);
  const opened = untrack(() => clip);
  let length = $state(opened.duration);
  let trim = $state<Trim>(opened.trim ?? { start: 0, end: opened.duration });
  let tracks = $state<NativeVideoAudioTrack[]>([]);
  let enabled = $state<string[]>([]);
  let mixed = false;

  const ratio = $derived(clip.width > 0 && clip.height > 0 ? clip.width / clip.height : 16 / 9);
  const trimmed = $derived(trim.start > 0.05 || trim.end < length - 0.05);
  const audible = $derived(
    tracks.length > 1
      ? tracks.flatMap((track, index) => (enabled.includes(track.id) ? [index] : []))
      : clip.audioTracks.map((_, index) => index),
  );

  onMount(() => {
    let closed = false;
    let frame = 0;

    const follow = () => {
      if (!video) return;
      time = video.currentTime;
      if (time >= trim.end - 0.02) {
        video.currentTime = trim.start;
        time = trim.start;
      }
      frame = requestAnimationFrame(follow);
    };

    NativeVideo.create(fileUrl(clip.path), { element: stage, cutout: root, autoplay: true })
      .then((native) => {
        if (closed) return native.destroy();
        video = native;
        if (trim.start > 0) native.currentTime = trim.start;
        native.addEventListener("loadeddata", () => {
          ready = true;
          if (Number.isFinite(native.duration)) length = native.duration;
        });
        native.addEventListener("playing", () => {
          playing = true;
          cancelAnimationFrame(frame);
          follow();
        });
        native.addEventListener("pause", () => {
          playing = false;
          cancelAnimationFrame(frame);
        });
        native.addEventListener("seeked", () => (time = native.currentTime));
        native.addEventListener("trackschange", () => {
          tracks = native.audioTracks;
          if (mixed || tracks.length < 2) return;
          mixed = true;
          mix(tracks.map((track) => track.id));
        });
        native.addEventListener("error", () => (problem.message = native.error?.message ?? "This clip can't be played"));
      })
      .catch((error: Error) => (problem.message = error.message));

    return () => {
      closed = true;
      cancelAnimationFrame(frame);
      video?.destroy();
    };
  });

  function mix(next: string[]) {
    if (!video) return;
    enabled = next;
    video.muted = next.length === 0;
    if (next.length > 0) video.setAudioTracks(next.map((id) => ({ id }))).catch((error: Error) => (problem.message = error.message));
  }

  function toggle() {
    if (!video) return;
    if (video.paused) video.play();
    else video.pause();
  }

  function seek(to: number, precise: boolean) {
    time = to;
    if (!video) return;
    if (precise) video.currentTime = to;
    else video.fastSeek(to);
  }

  function setTrim(next: Trim, done: boolean) {
    trim = next;
    if (!done) return;
    const whole = next.start <= 0.05 && next.end >= length - 0.05;
    library.trim(clip, whole ? null : next);
  }

  function resetTrim() {
    setTrim({ start: 0, end: length }, true);
  }

  function keydown(event: KeyboardEvent) {
    const clamp = (value: number) => Math.min(trim.end, Math.max(trim.start, value));
    switch (event.key) {
      case " ":
        toggle();
        break;
      case "ArrowLeft":
        seek(clamp(time - STEP), true);
        break;
      case "ArrowRight":
        seek(clamp(time + STEP), true);
        break;
      case "i":
        setTrim({ start: Math.min(time, trim.end - 0.5), end: trim.end }, true);
        break;
      case "o":
        setTrim({ start: trim.start, end: Math.max(time, trim.start + 0.5) }, true);
        break;
      case "Escape":
        navigation.back();
        break;
      default:
        return;
    }
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={keydown} />

<div class="flex h-full flex-col gap-4 px-6 pt-2 pb-5" in:fade={{ duration: 180 }}>
  <div class="flex items-center gap-2">
    <button
      type="button"
      aria-label="Back"
      class="grid size-8 shrink-0 place-items-center rounded-lg text-dust transition-colors hover:bg-ash hover:text-bone"
      onclick={() => (navigation.back())}
    >
      <ArrowLeft class="size-[18px]" strokeWidth={1.8} />
    </button>
    <NameField name={clip.name} onrename={(name) => library.rename(clip, name)} />
    <div class="ml-auto flex items-center gap-1">
      <ShareButton {clip} {trim} tracks={audible} />
      <ExportButton {clip} {trim} tracks={audible} />
      <button
        type="button"
        aria-label="Open folder"
        class="grid size-8 place-items-center rounded-lg text-dust transition-colors hover:bg-ash hover:text-bone"
        onclick={() => shell.showFolder(library.folder)}
      >
        <FolderOpen class="size-[17px]" strokeWidth={1.8} />
      </button>
      <DeleteButton ondelete={() => library.remove(clip)} />
    </div>
  </div>

  <div class="min-h-0 flex-1 [container-type:size]">
    <div class="flex flex-col gap-4">
      <div
        bind:this={stage}
        class="relative mx-auto overflow-hidden rounded-[12px]"
        style:aspect-ratio={ratio}
        style:width="min(100cqw, calc((100cqh - {CONTROLS}px) * {ratio}))"
        role="button"
        tabindex="-1"
        aria-label={playing ? "Pause" : "Play"}
        onclick={toggle}
        onkeydown={() => {}}
      >
        {#if !ready && clip.thumbnail}
          <img
            src={fileUrl(clip.thumbnail)}
            alt=""
            class="absolute inset-0 size-full bg-black object-contain"
            draggable="false"
            out:fade={{ duration: 200 }}
          />
        {/if}
      </div>

      <div class="flex items-center gap-4">
        <button
          type="button"
          aria-label={playing ? "Pause" : "Play"}
          class="grid size-10 shrink-0 place-items-center rounded-full bg-bone text-ink transition-transform duration-200 ease-snap hover:scale-105 active:scale-95"
          onclick={toggle}
        >
          {#if playing}
            <Pause class="size-[17px]" fill="currentColor" strokeWidth={0} />
          {:else}
            <Play class="ml-0.5 size-[17px]" fill="currentColor" strokeWidth={0} />
          {/if}
        </button>
        <span class="w-[92px] shrink-0 text-[13.5px] tabular-nums">
          {format(time - trim.start)}<span class="text-dust">{" / "}{format(trim.end - trim.start)}</span>
        </span>
        <div class="min-w-0 flex-1">
          <Timeline duration={length} {time} {trim} onseek={seek} ontrim={setTrim} />
        </div>
        {#if trimmed}
          <button
            type="button"
            class="shrink-0 rounded-lg px-2.5 py-1 text-[13px] text-dust transition-colors hover:bg-ash hover:text-bone"
            onclick={resetTrim}
            transition:fade={{ duration: 150 }}
          >
            Reset
          </button>
        {/if}
        {#if tracks.length > 1}
          <AudioTracks {tracks} {enabled} names={clip.audioTracks} onchange={mix} />
        {/if}
      </div>
    </div>
  </div>
</div>
