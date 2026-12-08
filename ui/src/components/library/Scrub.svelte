<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { commands, type Clip, type Filmstrip } from "../../bindings";
  import { editedLength, sourceTime } from "../../lib/player/edit.svelte";

  let { clip, at }: { clip: Clip; at: number } = $props();

  let strip = $state<Filmstrip & { url: string }>();

  $effect(() => {
    const path = clip.path;
    let current = true;
    commands
      .libraryScrubber({ path })
      .then(async (film) => {
        const url = `${fileUrl(film.image)}?${clip.size}`;
        const sprite = new Image();
        sprite.src = url;
        await sprite.decode();
        if (current) strip = { ...film, url };
      })
      .catch(() => {});
    return () => (current = false);
  });

  const frame = $derived(
    strip ? Math.min(strip.frames - 1, Math.floor(sourceTime(clip, at * editedLength(clip)) / strip.every)) : 0,
  );
</script>

{#if strip}
  <div class="absolute inset-0 overflow-hidden">
    <div
      class="absolute top-1/2 left-1/2 min-h-full min-w-full -translate-1/2"
      style:aspect-ratio="{strip.frameWidth} / {strip.frameHeight}"
      style:background-image="url('{strip.url}')"
      style:background-size="{strip.frames * 100}% 100%"
      style:background-position-x="{strip.frames > 1 ? (frame / (strip.frames - 1)) * 100 : 0}%"
    ></div>
  </div>
{/if}
<div class="pointer-events-none absolute inset-y-0 w-0.5 -translate-x-1/2 bg-white shadow-[0_0_8px_rgb(0_0_0/0.7)]" style:left="{at * 100}%"></div>
<div class="absolute inset-x-0 bottom-0 h-[3px] bg-black/40">
  <div class="h-full bg-white" style:width="{at * 100}%"></div>
</div>
