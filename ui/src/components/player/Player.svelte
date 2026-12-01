<script lang="ts">
  import { ArrowLeft, FolderOpen } from "@lucide/svelte";
  import { fileUrl, NativeVideo, shell, type NativeVideoAudioTrack } from "@lantharos/sabine";
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import type { Clip } from "../../bindings";
  import { Editor } from "../../lib/edit.svelte";
  import { library } from "../../lib/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import { Preview } from "../../lib/preview.svelte";
  import { problem } from "../../lib/report.svelte";
  import Timeline from "../editor/Timeline.svelte";
  import Toolbar from "../editor/Toolbar.svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import ExportButton from "./ExportButton.svelte";
  import NameField from "./NameField.svelte";
  import ShareButton from "./ShareButton.svelte";

  const STEP = 5;
  const FRAME = 1 / 30;
  const END = 0.03;

  let { clip, root }: { clip: Clip; root: HTMLElement } = $props();

  const opened = untrack(() => clip);
  const editor = new Editor(opened, opened.duration);
  const preview = new Preview(opened);

  let stage = $state<HTMLElement>();
  let video = $state<NativeVideo | null>(null);
  let ready = $state(false);
  let playing = $state(false);
  let time = $state(0);
  let zoom = $state(1);
  let limit = $state(1);
  let tracks = $state<NativeVideoAudioTrack[]>([]);

  const ratio = $derived(clip.width > 0 && clip.height > 0 ? clip.width / clip.height : 16 / 9);
  const names = $derived(clip.audioTracks.map((name, index) => name || `Track ${index + 1}`));

  onMount(() => {
    let closed = false;
    let frame = 0;

    const follow = () => {
      if (!video) return;
      const source = video.currentTime;
      const index = editor.segments.findIndex((segment) => source >= segment.start - 0.001 && source < segment.end - END);
      if (index < 0) {
        const next = editor.nextStart(source) ?? editor.segments[0].start;
        video.currentTime = next;
        time = editor.toEdited(next) ?? 0;
      } else {
        time = editor.starts[index] + source - editor.segments[index].start;
      }
      frame = requestAnimationFrame(follow);
    };

    NativeVideo.create(fileUrl(clip.path), { element: stage, cutout: root, autoplay: true })
      .then((native) => {
        if (closed) return native.destroy();
        video = native;
        native.currentTime = editor.segments[0].start;
        native.addEventListener("loadeddata", () => {
          ready = true;
          if (Number.isFinite(native.duration)) editor.resize(native.duration);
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
        native.addEventListener("trackschange", () => (tracks = native.audioTracks));
        native.addEventListener("error", () => (problem.message = native.error?.message ?? "This clip can't be played"));
      })
      .catch((error: Error) => (problem.message = error.message));

    return () => {
      closed = true;
      cancelAnimationFrame(frame);
      video?.destroy();
    };
  });

  $effect(() => {
    if (!video || tracks.length === 0) return;
    const audible = tracks.flatMap((track, index) => ((editor.volumes[index] ?? 1) > 0 ? [{ id: track.id, volume: editor.volumes[index] ?? 1 }] : []));
    video.muted = audible.length === 0;
    if (audible.length > 0) video.setAudioTracks(audible).catch((error: Error) => (problem.message = error.message));
  });

  function toggle() {
    if (!video) return;
    if (video.paused) video.play();
    else video.pause();
  }

  function seek(to: number, precise: boolean) {
    time = Math.min(editor.length, Math.max(0, to));
    if (!video) return;
    const source = editor.toSource(time);
    if (precise) video.currentTime = source;
    else video.fastSeek(source);
  }

  function keydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement;
    if (target.closest("input, [contenteditable]")) return;
    const command = event.ctrlKey || event.metaKey;
    switch (true) {
      case event.key === " ":
        toggle();
        break;
      case command && event.key.toLowerCase() === "z" && event.shiftKey:
      case command && event.key.toLowerCase() === "y":
        editor.redo();
        break;
      case command && event.key.toLowerCase() === "z":
        editor.undo();
        break;
      case command:
        return;
      case event.key === "ArrowLeft":
        seek(time - (event.shiftKey ? FRAME : STEP), true);
        break;
      case event.key === "ArrowRight":
        seek(time + (event.shiftKey ? FRAME : STEP), true);
        break;
      case event.key === "Home":
        seek(0, true);
        break;
      case event.key === "End":
        seek(editor.length - END, true);
        break;
      case event.key === "s" || event.key === "c":
        editor.split(time);
        break;
      case event.key === "Delete" || event.key === "Backspace":
        if (editor.selected !== null) editor.remove(editor.selected);
        break;
      case event.key === "i":
        editor.keepAfter(time);
        seek(0, true);
        break;
      case event.key === "o":
        editor.keepBefore(time);
        break;
      case event.key === "Escape":
        if (editor.selected !== null) editor.selected = null;
        else navigation.back();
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
      onclick={() => navigation.back()}
    >
      <ArrowLeft class="size-[18px]" strokeWidth={1.8} />
    </button>
    <NameField name={clip.name} onrename={(name) => library.rename(clip, name)} />
    <div class="ml-auto flex items-center gap-1">
      <ShareButton {clip} mix={editor.mix} />
      <ExportButton {clip} mix={editor.mix} />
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
    <div
      bind:this={stage}
      class="relative mx-auto overflow-hidden rounded-[12px]"
      style:aspect-ratio={ratio}
      style:width="min(100cqw, calc(100cqh * {ratio}))"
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
  </div>

  <div class="flex shrink-0 flex-col gap-3">
    <Toolbar {editor} {time} {playing} bind:zoom {limit} ontoggle={toggle} />
    <Timeline {editor} {preview} {names} {time} {playing} bind:zoom bind:limit onseek={seek} />
  </div>
</div>
