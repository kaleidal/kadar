<script lang="ts">
  import { clipboard, fileUrl } from "@lantharos/sabine";
  import Check from "~icons/solar/check-circle-bold";
  import Cloud from "~icons/solar/cloud-bold";
  import CloudCheck from "~icons/solar/cloud-check-bold";
  import CloudUpload from "~icons/solar/cloud-upload-linear";
  import Copy from "~icons/solar/copy-linear";
  import Link from "~icons/solar/link-linear";
  import Scissors from "~icons/solar/scissors-bold";
  import { scale } from "svelte/transition";
  import { commands, type Clip } from "../../bindings";
  import { editedLength, savedMix } from "../../lib/player/edit.svelte";
  import { duration, when } from "../../lib/format";
  import { navigation } from "../../lib/navigation.svelte";
  import { cloud } from "../../lib/cloud.svelte";
  import { title, untitled } from "../../lib/library/names";
  import { selection } from "../../lib/library/selection.svelte";
  import { liveUpload, sharing } from "../../lib/player/sharing.svelte";
  import Mark from "../chrome/Mark.svelte";
  import Scrub from "./Scrub.svelte";

  let { clip }: { clip: Clip } = $props();

  let copied = $state(false);
  let made = $state<string>();
  const thumbnail = $derived(clip.thumbnail ?? made);

  $effect(() => {
    if (clip.thumbnail || clip.recording || clip.cloud || made) return;
    commands.libraryThumbnail({ path: clip.path }).then((path) => (made = path), () => {});
  });
  const selected = $derived(selection.has(clip));
  let scrubbing = $state<number | null>(null);

  function scrub(event: PointerEvent) {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    scrubbing = Math.min(Math.max((event.clientX - box.left) / box.width, 0), 1);
  }

  const length = $derived(editedLength(clip));
  const upload = $derived(liveUpload(clip));
  const share = $derived(sharing.states[clip.path]);
  const progress = $derived(share && "progress" in share ? share.progress : null);
  $effect(() => {
    if (!copied) return;
    const timer = setTimeout(() => (copied = false), 1400);
    return () => clearTimeout(timer);
  });

  async function link() {
    if (upload) {
      await clipboard.write({ "text/plain": upload.url });
      copied = true;
      return;
    }
    if (progress === null && !clip.recording) await sharing.share(clip, savedMix(clip));
  }
</script>

<div
  class="group relative overflow-hidden rounded-[12px] bg-raised transition-shadow duration-150 {selected
    ? 'ring-2 ring-fg'
    : 'ring-2 ring-transparent hover:ring-fg/45'}"
  in:scale={{ start: 0.96, duration: 360, opacity: 0 }}
>
  <button type="button" class="block w-full text-left" onclick={() => (selection.active ? selection.toggle(clip) : navigation.open(clip))}>
    <div
      class="relative aspect-video overflow-hidden bg-panel {clip.recording || clip.cloud ? '' : 'cursor-none'}"
      role="presentation"
      onpointermove={clip.recording || clip.cloud ? undefined : scrub}
      onpointerleave={() => (scrubbing = null)}
    >
      {#if thumbnail}
        <img
          src={fileUrl(thumbnail)}
          alt=""
          class="size-full object-cover"
          draggable="false"
        />
      {:else}
        <div class="grid size-full place-items-center">
          <Mark class="size-9 opacity-25" />
        </div>
      {/if}
      {#if scrubbing !== null}<Scrub {clip} at={scrubbing} />{/if}
      <span class="absolute right-2 bottom-2 flex items-center gap-1.5 rounded-[6px] bg-black/75 px-1.5 py-0.5 text-[12.5px] font-semibold text-white tabular-nums">
        {#if clip.recording}<span class="size-1.5 rounded-full bg-live"></span>{/if}
        {duration(length)}
      </span>
    </div>
    <div class="px-3.5 pt-3 pb-2.5">
      <p class="truncate text-[15px] font-semibold {untitled(clip) ? 'text-muted' : ''}">{title(clip)}</p>
      <p class="mt-1 flex min-w-0 items-center gap-1.5 text-[12.5px] text-muted">
        {#if clip.game?.cover}
          <img src={fileUrl(clip.game.cover)} alt="" class="size-4 shrink-0 rounded-[4px] object-cover" draggable="false" />
        {/if}
        {#if clip.game}
          <span class="min-w-0 truncate text-fg/80">{clip.game.name}</span>
          <span aria-hidden="true">•</span>
        {/if}
        <span class="min-w-0 truncate">{when(clip.recordedAt)}</span>
        {#if clip.edit}<Scissors class="size-3.5 shrink-0" aria-label="Edited" />{/if}
        {#if clip.cloud}<Cloud class="ml-auto size-4 shrink-0" aria-label="Only in the cloud" />{/if}
      </p>
    </div>
  </button>

  {#if !clip.cloud}
  <button
    type="button"
    aria-label={selected ? "Deselect" : "Select"}
    aria-pressed={selected}
    class="absolute top-2.5 left-2.5 grid size-6 place-items-center rounded-full border-2 transition-[opacity,background-color,border-color] duration-150 {selected
      ? 'border-fg bg-fg text-panel opacity-100'
      : `border-white/85 bg-black/30 text-transparent hover:bg-black/50 ${selection.active ? 'opacity-100' : 'opacity-0 group-hover:opacity-100'}`}"
    onclick={() => selection.toggle(clip)}
  >
    <svg viewBox="0 0 12 12" class="size-3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 6.2l2.3 2.3 4.7-4.9" /></svg>
  </button>
  {/if}

  {#if cloud.account || upload}
  <button
    type="button"
    class="flex h-11 w-full items-center gap-2 border-t border-edge/40 px-3.5 text-[13.5px] font-medium transition-colors {upload
      ? 'text-fg hover:bg-fg/5'
      : 'text-muted hover:bg-fg/5 hover:text-fg'}"
    disabled={clip.recording}
    onclick={link}
  >
    {#if progress !== null}
      <span class="text-muted">Uploading</span>
      <span class="h-1 flex-1 overflow-hidden rounded-full bg-edge">
        <span class="block h-full rounded-full bg-fg transition-[width] duration-150" style:width="{progress * 100}%"></span>
      </span>
      <span class="w-9 text-right text-muted tabular-nums">{Math.round(progress * 100)}%</span>
    {:else if copied}
      <Check class="size-[17px]" />
      Link copied
    {:else if upload}
      <Copy class="size-[17px]" />
      Copy link
      <CloudCheck class="ml-auto size-[18px] text-muted" />
    {:else}
      <Link class="size-[17px]" />
      Create link
      <CloudUpload class="ml-auto size-[18px]" />
    {/if}
  </button>
  {/if}
</div>
