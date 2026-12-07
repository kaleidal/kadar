<script lang="ts">
  import { fileUrl, shell } from "@lantharos/sabine";
  import CloudCheck from "~icons/solar/cloud-check-bold";
  import Cloud from "~icons/solar/cloud-linear";
  import Monitor from "~icons/solar/monitor-bold";
  import type { Clip } from "../../bindings";
  import { clock, day, duration, size } from "../../lib/format";
  import { library } from "../../lib/library/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import { audioLanes } from "../../lib/player/edit.svelte";
  import { expiresIn, liveUpload, sharing } from "../../lib/player/sharing.svelte";

  let { clip, length }: { clip: Clip; length: number } = $props();

  let draft = $state("");
  let focused = $state(false);

  $effect(() => {
    if (!focused) draft = clip.name;
  });

  function commit() {
    focused = false;
    const next = draft.trim();
    if (next && next !== clip.name) library.rename(clip, next);
    else draft = clip.name;
  }

  const lanes = $derived(audioLanes(clip).length);
  const upload = $derived(liveUpload(clip));
  const uploading = $derived(sharing.states[clip.path] !== undefined && "progress" in sharing.states[clip.path]);
  const cloudNote = $derived(
    uploading ? "Uploading…" : upload ? expiresIn(upload.expiresAt) : clip.upload ? "Link expired" : "Only on this PC",
  );

  const facts = $derived([
    { label: "Length", value: duration(length) },
    { label: "Resolution", value: clip.width > 0 ? `${clip.width} × ${clip.height}` : "—" },
    { label: "Size", value: size(clip.size) },
    { label: "Audio", value: lanes === 1 ? "1 track" : `${lanes} tracks` },
  ]);
</script>

<div class="relative flex h-full flex-col">
  <div class="flex shrink-0 items-center gap-2 px-5 pt-5 pb-1">
    <input
      bind:value={draft}
      aria-label="Title"
      placeholder="Untitled clip"
      spellcheck="false"
      class="h-11 min-w-0 flex-1 rounded-[10px] border border-edge/70 bg-panel px-3.5 text-[14.5px] font-medium transition-colors outline-none select-text focus:border-fg/35"
      onfocus={() => (focused = true)}
      onblur={commit}
      onkeydown={(event) => {
        event.stopPropagation();
        if (event.key === "Enter") event.currentTarget.blur();
        if (event.key === "Escape") {
          draft = clip.name;
          event.currentTarget.blur();
        }
      }}
    />
    <button
      type="button"
      aria-label="Close"
      class="grid size-11 shrink-0 place-items-center rounded-[10px] border border-edge/70 bg-panel text-muted transition-colors hover:border-fg/35 hover:bg-chip hover:text-fg"
      onclick={() => navigation.back()}
    >
      <svg viewBox="0 0 12 12" class="size-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M2.5 2.5l7 7m0-7l-7 7" /></svg>
    </button>
  </div>

  <div class="scrollbar-thin min-h-0 flex-1 overflow-y-auto px-5 pb-5">

    {#if clip.game}
      <div class="mt-6 border-t border-edge/40 pt-5">
        <span class="text-[11.5px] font-semibold tracking-[0.06em] text-muted uppercase">Game</span>
        <button
          type="button"
          class="mt-2.5 flex w-full items-center gap-3 rounded-[10px] text-left"
          onclick={() => clip.game && navigation.go({ name: "game", id: clip.game.id })}
        >
          {#if clip.game.cover}
            <img src={fileUrl(clip.game.cover)} alt="" class="size-9 rounded-[8px] object-cover" draggable="false" />
          {/if}
          <span class="truncate text-[14.5px] font-medium hover:underline">{clip.game.name}</span>
        </button>
      </div>
    {/if}

    <div class="mt-6 border-t border-edge/40 pt-5">
      <span class="text-[11.5px] font-semibold tracking-[0.06em] text-muted uppercase">Recorded</span>
      <p class="mt-2 text-[14.5px] font-medium">{day(clip.recordedAt)}, {clock(clip.recordedAt)}</p>
    </div>

    <div class="mt-6 grid grid-cols-2 gap-x-4 gap-y-4 border-t border-edge/40 pt-5">
      {#each facts as fact (fact.label)}
        <div>
          <span class="text-[11.5px] font-semibold tracking-[0.06em] text-muted uppercase">{fact.label}</span>
          <p class="mt-1.5 text-[14.5px] font-medium tabular-nums">{fact.value}</p>
        </div>
      {/each}
    </div>

    <div class="mt-6 border-t border-edge/40 pt-5">
      <span class="text-[11.5px] font-semibold tracking-[0.06em] text-muted uppercase">Stored</span>
      <div class="mt-3 flex flex-col gap-3">
        <div class="flex items-center gap-3">
          <span class="grid size-9 shrink-0 place-items-center rounded-[10px] bg-fg/8 text-fg"><Monitor class="size-[17px]" /></span>
          <div class="min-w-0 flex-1">
            <p class="text-[14px] font-medium">This PC</p>
            <p class="text-[12.5px] text-muted">In your clips folder</p>
          </div>
          <button
            type="button"
            class="cursor-pointer rounded-[8px] px-2 py-1 text-[12.5px] font-medium text-muted transition-colors hover:bg-fg/8 hover:text-fg"
            onclick={() => shell.showFolder(library.folder)}
          >
            Show
          </button>
        </div>
        <div class="flex items-center gap-3">
          <span class="grid size-9 shrink-0 place-items-center rounded-[10px] {upload ? 'bg-fg/8 text-fg' : 'bg-fg/4 text-muted'}">
            {#if upload}<CloudCheck class="size-[17px]" />{:else}<Cloud class="size-[17px]" />{/if}
          </span>
          <div class="min-w-0 flex-1">
            <p class="text-[14px] font-medium {upload ? '' : 'text-muted'}">{upload ? "Cloud" : "Not in the cloud"}</p>
            <p class="text-[12.5px] {clip.upload && !upload && !uploading ? 'text-live' : 'text-muted'}">{cloudNote}</p>
          </div>
          {#if upload}
            <button
              type="button"
              class="cursor-pointer rounded-[8px] px-2 py-1 text-[12.5px] font-medium text-muted transition-colors hover:bg-fg/8 hover:text-fg"
              onclick={() => upload && shell.openLink(upload.url)}
            >
              Open
            </button>
          {/if}
        </div>
      </div>
    </div>
  </div>


</div>
