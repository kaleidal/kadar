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
  import { problem } from "../../lib/report.svelte";
  import Timeline from "../editor/Timeline.svelte";
  import Toolbar from "../editor/Toolbar.svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import Details from "./Details.svelte";
  import ExportButton from "./ExportButton.svelte";
  import QuickEdit from "./QuickEdit.svelte";
  import ShareButton from "./ShareButton.svelte";
  import VideoControls from "./VideoControls.svelte";
  import WindowControls from "../titlebar/WindowControls.svelte";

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
  /** Whether the video itself is playing. */
  let running = $state(false);
  /** Whether playback is crossing room between pieces, with the video paused on the frame it holds. */
  let holding = $state(false);
  const playing = $derived(running || holding);
  let time = $state(0);
  let zoom = $state(1);
  let limit = $state(1);
  let tracks = $state<NativeVideoAudioTrack[]>([]);
  const editing = $derived(navigation.editing);
  const fullscreen = $derived(navigation.fullscreen && !navigation.editing);

  const ratio = $derived(clip.width > 0 && clip.height > 0 ? clip.width / clip.height : 16 / 9);
  const audio = $derived(audioLanes(clip));
  const siblings = $derived(
    navigation.page.name === "game" ? library.clips.filter((other) => other.game?.id === (navigation.page as { id: string }).id) : library.clips,
  );
  const position = $derived(siblings.findIndex((other) => other.path === clip.path));
  const previous = $derived(position > 0 ? siblings[position - 1] : null);
  const next = $derived(position >= 0 && position < siblings.length - 1 ? siblings[position + 1] : null);

  let hold: { from: number; until: number; since: number } | null = null;
  let frame = 0;
  let looping = false;

  const span = (index: number) => editor.segments[index].end - editor.segments[index].start;

  function loop() {
    if (looping) return;
    looping = true;
    frame = requestAnimationFrame(tick);
  }

  // Keeps the playhead with the video and carries it from one piece of the
  // edit to the next, through any room between them.
  function tick() {
    if (!video || (!running && !hold)) {
      looping = false;
      return;
    }
    if (hold) {
      time = Math.min(hold.until, hold.from + (performance.now() - hold.since) / 1000);
      if (time >= hold.until) {
        const index = editor.segmentAt(hold.until);
        hold = null;
        holding = false;
        video.currentTime = editor.segments[index].start;
        time = editor.segments[index].at;
        video.play();
      }
    } else {
      const source = video.currentTime;
      const index = editor.segments.findIndex((segment) => source >= segment.start - 0.001 && source < segment.end - END);
      if (index >= 0) {
        time = editor.segments[index].at + source - editor.segments[index].start;
      } else {
        const next = editor.segments.findIndex((segment) => segment.start > source - 0.0005);
        // Past the last piece it starts over from the top.
        if (next < 0) reach(0, 0);
        else reach(next, next > 0 ? editor.segments[next - 1].at + span(next - 1) : time);
      }
    }
    frame = requestAnimationFrame(tick);
  }

  /** Plays on into piece `index` from `from`, holding the frame until it starts. */
  function reach(index: number, from: number) {
    if (!video) return;
    const target = editor.segments[index];
    if (target.at - from > 0.03) {
      video.pause();
      hold = { from, until: target.at, since: performance.now() };
      holding = true;
      time = from;
      loop();
    } else {
      video.currentTime = target.start;
      time = target.at;
      if (video.paused) video.play();
    }
  }

  onMount(() => {
    let closed = false;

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
          running = true;
          loop();
        });
        native.addEventListener("pause", () => (running = false));
        native.addEventListener("trackschange", () => (tracks = native.audioTracks));
        native.addEventListener("error", () => (problem.message = native.error?.message ?? "This clip can't be played"));
      })
      .catch((error: Error) => (problem.message = error.message));

    const unsaved = { has: () => editor.dirty, save: () => editor.keep(), discard: () => editor.discard() };
    navigation.unsaved = unsaved;

    return () => {
      closed = true;
      cancelAnimationFrame(frame);
      video?.destroy();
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

  // The window follows the player into and out of fullscreen, and the player
  // follows the window when something else, like F11, takes it out.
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

  // The controls float over the video. While it plays they fade after a
  // moment without the mouse moving, or once the mouse leaves the video, and
  // in fullscreen the pointer fades with them.
  let resting = $state(false);
  let over = $state(false);
  let restTimer = 0;
  function stir() {
    resting = false;
    clearTimeout(restTimer);
    restTimer = setTimeout(() => (resting = true), 2500);
  }
  const hidden = $derived(playing && (resting || (!fullscreen && !over)));
  $effect(() => {
    if (fullscreen) untrack(stir);
  });
  $effect(() => {
    document.body.style.cursor = fullscreen && hidden ? "none" : "";
  });

  function pointer(event: MouseEvent) {
    if (fullscreen) return stir();
    if (!stage) return;
    const box = stage.getBoundingClientRect();
    over = event.clientX >= box.left && event.clientX <= box.right && event.clientY >= box.top && event.clientY <= box.bottom;
    if (over) stir();
  }
  onMount(() => () => {
    clearTimeout(restTimer);
    document.body.style.cursor = "";
  });

  // The video shows through a hole in the page, so a click on it lands on the
  // page's root rather than the stage. Count it as a click on the video when
  // it falls inside the stage and hit nothing else.
  function clickthrough(event: MouseEvent) {
    const target = event.target as Element;
    if (!stage || stage.contains(target) || target.closest("button, a, input, textarea, [role=slider], [role=dialog]")) return;
    const box = stage.getBoundingClientRect();
    if (event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom) return;
    // A double click toggles fullscreen and undoes the first click's pause.
    toggle();
    if (event.detail === 2) navigation.fullscreen = !navigation.fullscreen;
  }

  function toggle() {
    if (!video) return;
    if (holding) {
      hold = null;
      holding = false;
    } else if (!video.paused) {
      video.pause();
    } else {
      if (time >= editor.length - END) seek(0, true);
      const index = editor.pieceAt(time);
      if (index === null) reach(editor.segmentAt(time), time);
      else video.play();
    }
  }

  function seek(to: number, precise: boolean) {
    time = Math.min(editor.length, Math.max(0, to));
    if (!video) return;
    const place = (source: number) => (precise ? (video!.currentTime = source) : video!.fastSeek(source));
    if (editor.pieceAt(time) === null) {
      // Between pieces the frame before the room shows, as it does when playing through.
      const next = editor.segmentAt(time);
      place(next > 0 ? editor.segments[next - 1].end - FRAME : editor.segments[next].start);
      if (playing) {
        video.pause();
        hold = { from: time, until: editor.segments[next].at, since: performance.now() };
        holding = true;
        loop();
      }
    } else {
      place(editor.toSource(time));
      if (holding) {
        hold = null;
        holding = false;
        video.play();
      }
    }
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
  {#if editing}
    <header class="drag col-start-1 row-start-1 flex h-[60px] items-center gap-3 pr-[var(--sabine-controls-right,0px)] pl-[calc(var(--sabine-controls-left,0px)+12px)]">
      <button
        type="button"
        class="no-drag flex h-9 items-center gap-1.5 rounded-[10px] pr-3 pl-2 text-[13.5px] font-medium text-muted transition-colors hover:bg-fg/8 hover:text-fg"
        onclick={() => navigation.back()}
      >
        <svg viewBox="0 0 12 12" class="size-3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 2.5L4 6l3.5 3.5" /></svg>
        Back
      </button>
      <span class="min-w-0 truncate text-[15px] font-semibold">{clip.name}</span>
      <div class="no-drag ml-auto flex items-center gap-2 pr-2">
        <ExportButton {clip} mix={editor.mix} />
        <button
          type="button"
          class="h-9 shrink-0 rounded-[10px] bg-fg px-4 text-[13.5px] font-medium text-panel transition-opacity enabled:hover:opacity-85 disabled:opacity-40"
          disabled={!editor.dirty}
          onclick={() => editor.keep()}
        >
          {editor.dirty || !editor.edited ? "Save" : "Saved"}
        </button>
      </div>
      <div class="flex h-full self-stretch"><WindowControls art={false} /></div>
    </header>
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

  {#if editing}
    <div class="col-start-1 row-start-3 m-4 mt-3 flex flex-col gap-3 rounded-[14px] bg-panel px-4 pt-4 pb-3" in:fade={{ duration: 150 }}>
      <Toolbar {editor} {time} {playing} bind:zoom {limit} ontoggle={toggle} />
      <Timeline {editor} {preview} {audio} {time} {playing} bind:zoom bind:limit onseek={seek} />
    </div>
  {:else}
    {#each [{ to: previous, side: "left-3", label: "Previous clip", path: "M7.5 2.5L4 6l3.5 3.5" }, { to: next, side: "right-3", label: "Next clip", path: "M4.5 2.5L8 6l-3.5 3.5" }] as arrow (arrow.label)}
      {#if arrow.to && !fullscreen}
        {@const to = arrow.to}
        <button
          type="button"
          aria-label={arrow.label}
          class="z-10 col-start-1 row-start-1 grid size-10 place-items-center self-center rounded-full bg-chip/90 text-fg/80 transition-colors hover:bg-edge hover:text-fg {arrow.side ===
          'left-3'
            ? 'ml-3 justify-self-start'
            : 'mr-3 justify-self-end'}"
          onclick={() => navigation.step(clip, to)}
        >
          <svg viewBox="0 0 12 12" class="size-3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d={arrow.path} /></svg>
        </button>
      {/if}
    {/each}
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
    {#if !fullscreen}
      <div class="col-start-2 row-start-1 min-h-0 border-l border-edge/60 bg-sunken">
        <Details {clip} length={editor.length} />
      </div>
      <div class="col-start-2 row-start-2 flex items-end gap-2 border-t border-l border-edge/60 bg-sunken px-4 pb-4">
        <DeleteButton ondelete={() => library.remove(clip)} />
        <div class="ml-auto flex items-center gap-2">
          <ExportButton {clip} mix={editor.mix} />
          {#if cloud.account || clip.upload}<ShareButton {clip} mix={editor.mix} />{/if}
        </div>
      </div>
    {/if}
  {/if}
</div>
