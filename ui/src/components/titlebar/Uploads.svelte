<script lang="ts">
  import { library } from "../../lib/library/library.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import { sharing } from "../../lib/player/sharing.svelte";

  const RING = 2 * Math.PI * 8;

  const listed = (path: string) => {
    if (navigation.clip) return false;
    const page = navigation.page;
    if (page.name === "clips") return true;
    return page.name === "game" && library.clips.some((clip) => clip.path === path && clip.game?.id === page.id);
  };

  const hidden = $derived(
    Object.entries(sharing.states).flatMap(([path, state]) =>
      "progress" in state && path !== navigation.clip?.path && !listed(path) ? [{ path, progress: state.progress }] : [],
    ),
  );
  const progress = $derived(hidden.reduce((sum, upload) => sum + upload.progress, 0) / hidden.length);

  function open() {
    const clip = library.clips.find((clip) => clip.path === hidden[0].path);
    if (clip) navigation.open(clip);
  }
</script>

{#if hidden.length > 0}
  <button
    type="button"
    class="no-drag mr-2 flex h-9 shrink-0 items-center gap-2.5 rounded-[10px] px-3 text-[14px] whitespace-nowrap transition-colors hover:bg-raised"
    onclick={open}
  >
    <svg viewBox="0 0 20 20" class="size-[18px] -rotate-90" aria-hidden="true">
      <circle cx="10" cy="10" r="8" fill="none" stroke="currentColor" stroke-opacity="0.18" stroke-width="2.5" />
      <circle
        cx="10"
        cy="10"
        r="8"
        fill="none"
        stroke="currentColor"
        stroke-width="2.5"
        stroke-linecap="round"
        stroke-dasharray={RING}
        stroke-dashoffset={RING * (1 - progress)}
        class="transition-[stroke-dashoffset] duration-150"
      />
    </svg>
    <span class="opacity-80">{hidden.length === 1 ? "Uploading" : `Uploading ${hidden.length} clips`}</span>
    <span class="text-muted tabular-nums">{Math.round(progress * 100)}%</span>
  </button>
{/if}
