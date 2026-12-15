<script lang="ts">
  import { appWindow, fileUrl, NativeVideo, type NativeVideoAudioTrack } from "@lantharos/sabine";
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import type { Clip } from "../../bindings";
  import { cloud } from "../../lib/cloud.svelte";
  import { Editor, audioLanes } from "../../lib/player/edit.svelte";
  import { library } from "../../lib/library/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import { playback } from "../../lib/player/playback.svelte";
  import { Preview } from "../../lib/player/preview.svelte";
  import { END, FRAME, STEP, Transport } from "../../lib/player/transport.svelte";
  import { problem } from "../../lib/report.svelte";
  import Timeline from "../editor/Timeline.svelte";
  import Toolbar from "../editor/Toolbar.svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import Details from "./Details.svelte";
  import EditorHeader from "./EditorHeader.svelte";
  import ExportButton from "./ExportButton.svelte";
  import QuickEdit from "./QuickEdit.svelte";
  import ShareButton from "./ShareButton.svelte";
  import VideoControls from "./VideoControls.svelte";

  const REST = 2500;

  let { clip, root }: { clip: Clip; root: HTMLElement } = $props();

  const opened = untrack(() => clip);
  const editor = new Editor(opened, opened.duration);
  const preview = opened.cloud ? null : new Preview(opened);
  const transport = new Transport(editor);

  let stage = $state<HTMLElement>();
  let ready = $state(false);
  let zoom = $state(1);
  let limit = $state(1);
  let tracks = $state<NativeVideoAudioTrack[]>([]);
  const video = $derived(transport.video);
  const time = $derived(transport.time);
  const playing = $derived(transport.playing);
  const editing = $derived(navigation.editing);
  const fullscreen = $derived(navigation.fullscreen && !navigation.editing);

  const ratio = $derived(clip.width > 0 && clip.height > 0 ? clip.width / clip.height : 16 / 9);
  const audio = $derived(audioLanes(clip));
  const siblings = $derived.by(() => {
    const page = navigation.page;
    return page.name === "game" ? library.clips.filter((other) => other.game?.id === page.id) : library.clips;
  });
  const position = $derived(siblings.findIndex((other) => other.path === clip.path));
  const previous = $derived(position > 0 ? siblings[position - 1] : null);
  const next = $derived(position >= 0 && position < siblings.length - 1 ? siblings[position + 1] : null);

  $effect(() => editor.follow(clip));

  const toggle = () => transport.toggle();
  const seek = (to: number, precise: boolean) => transport.seek(to, precise);

  onMount(() => {
    let closed = false;

    NativeVideo.create(clip.cloud ? clip.path : fileUrl(clip.path), { element: stage, cutout: root, autoplay: true })
      .then((native) => {
        if (closed) return native.destroy();
        transport.attach(native);
        native.addEventListener("loadeddata", () => {
          ready = true;
          if (Number.isFinite(native.duration)) editor.resize(native.duration);
        });
        native.addEventListener("trackschange", () => (tracks = native.audioTracks));
        native.addEventListener("error", () => (problem.message = native.error?.message ?? "This clip can't be played"));
      })
      .catch((error: Error) => (problem.message = error.message));

    const unsaved = { has: () => editor.dirty, save: () => editor.keep(), discard: () => editor.discard() };
    navigation.unsaved = unsaved;

    return () => {
      closed = true;
      transport.destroy();
      if (navigation.unsaved === unsaved) navigation.unsaved = null;
    };
  });

  $effect(() => {
    if (!video || tracks.length === 0) return;
    const audible = tracks.flatMap((track, index) => ((editor.volumes[index] ?? 1) > 0 ? [{ id: track.id, volume: editor.volumes[index] ?? 1 }] : []));
    video.muted = audible.length === 0 || playback.muted;
    if (audible.length > 0) video.setAudioTracks(audible).catch((error: Error) => (problem.message = error.message));
  });

  $effect(() => {
    if (video) video.volume = playback.volume;
  });

  let windowed = true;
  $effect(() => {
    if (fullscreen === !windowed) return;
    windowed = !fullscreen;
    appWindow.setFullscreen(fullscreen);
  });
  onMount(() => {
    const stop = appWindow.onStateChanged((state) => {
      if (!state.fullscreen && navigation.fullscreen) navigation.fullscreen = false;
    });
    return () => {
      stop();
      if (!windowed) appWindow.setFullscreen(false);
      navigation.fullscreen = false;
    };
  });

  let resting = $state(false);
  let over = $state(false);
  let restTimer = 0;
  function stir() {
    resting = false;
    clearTimeout(restTimer);
    restTimer = setTimeout(() => (resting = true), REST);
  }
  const hidden = $derived(playing && (resting || (!fullscreen && !over)));
  $effect(() => {
    if (fullscreen) untrack(stir);
  });
  $effect(() => {
    document.body.style.cursor = fullscreen && hidden ? "none" : "";
  });
  onMount(() => () => {
    clearTimeout(restTimer);
    document.body.style.cursor = "";
  });

  function onStage(event: MouseEvent) {
    const box = stage!.getBoundingClientRect();
    return event.clientX >= box.left && event.clientX <= box.right && event.clientY >= box.top && event.clientY <= box.bottom;
  }

  function pointer(event: MouseEvent) {
    if (fullscreen) return stir();
    if (!stage) return;
    over = onStage(event);
    if (over) stir();
  }

  function clickthrough(event: MouseEvent) {
    const target = event.target as Element;
    if (!stage || stage.contains(target) || target.closest("button, a, input, textarea, [role=slider], [role=dialog]") || !onStage(event)) return;
    toggle();
    if (event.detail === 2) navigation.fullscreen = !navigation.fullscreen;
  }

  function keydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement;
    if (target.closest("input, [contenteditable]") || document.querySelector("[aria-modal]")) return;
    const command = event.ctrlKey || event.metaKey;
    switch (true) {
      case event.key === " ":
        toggle();
        break;
      case !editing && (command || ["s", "c", "i", "o", "Delete", "Backspace"].includes(event.key)):
        return;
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
      case event.key === "f" && !editing:
        navigation.fullscreen = !navigation.fullscreen;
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

<svelte:window onkeydown={keydown} onclick={clickthrough} onmousemove={pointer} />
<svelte:document onmouseleave={() => (over = false)} />

<div
  in:fade={{ duration: 140 }}
  class="relative grid min-w-0 flex-1 overflow-hidden {editing
    ? 'grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)_auto] bg-frame'
    : fullscreen
      ? 'grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)] bg-black'
      : 'grid-cols-[minmax(0,1fr)_360px] grid-rows-[minmax(0,1fr)_auto] bg-black/60 backdrop-blur-2xl'}"
>
  {#if editing && preview}
    <EditorHeader {clip} {editor} />
  {/if}

  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    onclick={(event) => {
      if (!editing && !fullscreen && event.target === event.currentTarget) navigation.back();
    }}
    class="relative flex min-h-0 items-center [container-type:size] {editing
      ? 'col-start-1 row-start-2 mx-4 rounded-[14px] bg-panel p-6'
      : fullscreen
        ? 'col-start-1 row-start-1'
        : 'col-start-1 row-start-1 px-16 py-6'}"
  >
    <div
      bind:this={stage}
      class="relative mx-auto overflow-hidden bg-black {fullscreen ? '' : 'rounded-[12px] ring-1 ring-white/12'}"
      style:aspect-ratio={ratio}
      style:width="min(100cqw, calc(100cqh * {ratio}))"
      role="button"
      tabindex="-1"
      aria-label={playing ? "Pause" : "Play"}
      onclick={toggle}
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

  {#if editing && preview}
    <div class="col-start-1 row-start-3 m-4 mt-3 flex flex-col gap-3 rounded-[14px] bg-panel px-4 pt-4 pb-3" in:fade={{ duration: 150 }}>
      <Toolbar {editor} {time} {playing} bind:zoom {limit} ontoggle={toggle} />
      <Timeline {editor} {preview} {audio} marks={clip.marks} {time} {playing} bind:zoom bind:limit onseek={seek} />
    </div>
  {:else}
    {#if !fullscreen}
      {#if previous}{@render arrow(previous, "Previous clip", "M7.5 2.5L4 6l3.5 3.5", "ml-3 justify-self-start")}{/if}
      {#if next}{@render arrow(next, "Next clip", "M4.5 2.5L8 6l-3.5 3.5", "mr-3 justify-self-end")}{/if}
    {/if}
    {#if stage}
      <VideoControls
        {stage}
        {time}
        length={editor.length}
        {playing}
        {hidden}
        {fullscreen}
        ontoggle={toggle}
        onseek={seek}
        onfullscreen={() => (navigation.fullscreen = !navigation.fullscreen)}
      />
    {/if}
    {#if !fullscreen}
      {#if preview}
      <div class="col-start-1 row-start-2 border-t border-edge/60 bg-sunken">
        <QuickEdit
          {editor}
          {preview}
          {audio}
          {time}
          {playing}
          ontoggle={toggle}
          onseek={seek}
          onopen={() => (navigation.editing = true)}
        />
      </div>
      {/if}
      <div class="col-start-2 row-start-1 min-h-0 border-l border-edge/60 bg-sunken">
        <Details {clip} length={editor.length} />
      </div>
      <div class="col-start-2 row-start-2 flex items-end gap-2 border-t border-l border-edge/60 bg-sunken px-4 pb-4 {preview ? '' : 'pt-4'}">
        <DeleteButton ondelete={() => library.remove(clip)} action={clip.cloud ? "Delete from cloud" : "Delete"} />
        <div class="ml-auto flex items-center gap-2">
          {#if !clip.cloud}<ExportButton {clip} mix={editor.mix} />{/if}
          {#if cloud.account || clip.upload}<ShareButton {clip} mix={editor.mix} />{/if}
        </div>
      </div>
    {/if}
  {/if}
</div>

{#snippet arrow(to: Clip, label: string, path: string, side: string)}
  <button
    type="button"
    aria-label={label}
    class="z-10 col-start-1 row-start-1 grid size-10 place-items-center self-center rounded-full bg-chip/90 text-fg/80 transition-colors hover:bg-edge hover:text-fg {side}"
    onclick={() => navigation.step(clip, to)}
  >
    <svg viewBox="0 0 12 12" class="size-3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d={path} /></svg>
  </button>
{/snippet}
