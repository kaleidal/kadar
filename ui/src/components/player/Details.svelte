<script lang="ts">
  import { fileUrl, shell } from "@lantharos/sabine";
  import CloudCheck from "~icons/solar/cloud-check-bold";
  import Cloud from "~icons/solar/cloud-linear";
  import Monitor from "~icons/solar/monitor-bold";
  import type { Clip } from "../../bindings";
  import { clock, day, duration, size } from "../../lib/format";
  import { library } from "../../lib/library/library.svelte";
  import { untitled } from "../../lib/library/names";
  import { navigation } from "../../lib/navigation.svelte";
  import { audioLanes } from "../../lib/player/edit.svelte";
  import { expiresIn, liveUpload, sharing } from "../../lib/player/sharing.svelte";

  let { clip, length }: { clip: Clip; length: number } = $props();

  let draft = $state("");
  let focused = $state(false);

  const shown = $derived(untitled(clip) ? "" : clip.name);

  $effect(() => {
    if (!focused) draft = shown;
  });

  function commit() {
    focused = false;
    const next = draft.trim();
    if (next && next !== clip.name) library.rename(clip, next);
    else draft = shown;
  }

  const lanes = $derived(audioLanes(clip).length);
  const upload = $derived(liveUpload(clip));
  const uploading = $derived(sharing.states[clip.path] !== undefined && "progress" in sharing.states[clip.path]);
  const cloudNote = $derived(uploading ? "Uploading…" : upload ? expiresIn(upload.expiresAt) : "Link expired");

  const facts = $derived([
    { label: "Recorded", value: `${day(clip.recordedAt)}, ${clock(clip.recordedAt)}`, wide: true },
    { label: "Length", value: duration(length) },
    { label: "Resolution", value: clip.width > 0 ? `${clip.width} × ${clip.height}` : "—" },
    { label: "Size", value: size(clip.size) },
    { label: "Audio", value: lanes === 1 ? "1 track" : `${lanes} tracks` },
  ]);
</script>

<div class="relative flex h-full flex-col">
  <div class="flex shrink-0 items-start gap-2 px-5 pt-5">
    <div class="min-w-0 flex-1">
      <input
        bind:value={draft}
        aria-label="Title"
        placeholder="Untitled"
        spellcheck="false"
        class="-mx-2 h-10 w-[calc(100%+16px)] rounded-[8px] bg-transparent px-2 text-[19px] font-semibold transition-colors outline-none select-text placeholder:text-muted hover:bg-fg/6 focus:bg-fg/6"
        onfocus={() => (focused = true)}
        onblur={commit}
        onkeydown={(event) => {
          event.stopPropagation();
          if (event.key === "Enter") event.currentTarget.blur();
          if (event.key === "Escape") {
            draft = shown;
            event.currentTarget.blur();
          }
        }}
      />
      {#if clip.game}
        {@const game = clip.game}
        <button type="button" class="group mt-1 flex max-w-full items-center gap-2 text-left text-[13.5px] text-muted" onclick={() => navigation.go({ name: "game", id: game.id })}>
          {#if game.cover}<img src={fileUrl(game.cover)} alt="" class="size-5 shrink-0 rounded-[5px] object-cover" draggable="false" />{/if}
          <span class="truncate transition-colors group-hover:text-fg">{game.name}</span>
        </button>
      {/if}
    </div>
    <button
      type="button"
      aria-label="Close"
      class="grid size-10 shrink-0 place-items-center rounded-[8px] text-muted transition-colors hover:bg-fg/6 hover:text-fg"
      onclick={() => navigation.back()}
    >
      <svg viewBox="0 0 12 12" class="size-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M2.5 2.5l7 7m0-7l-7 7" /></svg>
    </button>
  </div>

  <div class="scrollbar-thin flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pt-7 pb-5">
    <dl class="grid grid-cols-2 gap-x-4 gap-y-4">
      {#each facts as fact (fact.label)}
        <div class={fact.wide ? "col-span-2" : ""}>
          <dt class="text-[13px] text-muted">{fact.label}</dt>
          <dd class="mt-0.5 text-[14.5px] font-medium tabular-nums">{fact.value}</dd>
        </div>
      {/each}
    </dl>

    <div class="flex flex-col gap-3">
      {@render place(Monitor, "This PC", null, { label: "Show", run: () => shell.showFolder(library.folder) })}
      {#if upload}
        {@const url = upload.url}
        {@render place(CloudCheck, "Cloud", cloudNote, { label: "Open", run: () => shell.openLink(url) })}
      {:else}
        {@render place(Cloud, "Not in the cloud", uploading || clip.upload ? cloudNote : null, null)}
      {/if}
    </div>
  </div>
</div>

{#snippet place(Icon: typeof Monitor, title: string, note: string | null, action: { label: string; run: () => void } | null)}
  <div class="flex items-center gap-3">
    <span class="grid size-9 shrink-0 place-items-center rounded-[10px] {action ? 'bg-fg/8 text-fg' : 'bg-fg/4 text-muted'}"><Icon class="size-[17px]" /></span>
    <div class="min-w-0 flex-1">
      <p class="text-[14px] font-medium {action ? '' : 'text-muted'}">{title}</p>
      {#if note}<p class="text-[12.5px] {uploading || upload ? 'text-muted' : 'text-danger'}">{note}</p>{/if}
    </div>
    {#if action}
      <button
        type="button"
        class="cursor-pointer rounded-[8px] px-2 py-1 text-[12.5px] font-medium text-muted transition-colors hover:bg-fg/8 hover:text-fg"
        onclick={action.run}
      >
        {action.label}
      </button>
    {/if}
  </div>
{/snippet}
