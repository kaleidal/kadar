<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import Gamepad from "~icons/solar/gamepad-bold";
  import Settings from "~icons/solar/settings-bold";
  import { clipper } from "../../lib/clipper.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import { problem } from "../../lib/report.svelte";
  import Chip from "./Chip.svelte";
  import Key from "./Key.svelte";
  import RecordButton from "./RecordButton.svelte";

  const QUALITY = { compact: "Smaller", balanced: "Balanced", best: "Sharper" } as const;

  let { art }: { art: boolean } = $props();

  let saving = $state(false);
  let saved = $state(false);

  const current = $derived(clipper.state);
  const settings = $derived(clipper.settings);
  const length = $derived.by(() => {
    const seconds = settings?.replaySeconds ?? 60;
    return seconds % 60 === 0 ? `${seconds / 60}m` : `${seconds}s`;
  });
  const ready = $derived(current.capturing && current.seen);

  $effect(() => {
    if (current.error) problem.message = current.error;
  });

  async function save() {
    saving = true;
    await clipper.save();
    saving = false;
    if (problem.message) return;
    saved = true;
    setTimeout(() => (saved = false), 1400);
  }
</script>

<div class="flex min-w-0 items-center gap-2 overflow-hidden">
  {#if current.error}
    <Chip {art} onclick={() => clipper.retry()}>Recording stopped · Try again</Chip>
  {:else if current.paused}
    <Chip {art} onclick={() => clipper.pause(false)}>Paused · Resume</Chip>
  {:else if current.game}
    <Chip {art}>
      {#if current.game.cover}
        <img src={fileUrl(current.game.cover)} alt="" class="-ml-2 size-[30px] rounded-[9px] object-cover" draggable="false" />
      {/if}
      <span class="max-w-[260px] truncate">{ready ? current.game.name : `Looking for ${current.game.name}`}</span>
      {#if ready}<span class="size-[7px] rounded-full bg-accent"></span>{/if}
    </Chip>
  {:else if current.capturing}
    <Chip {art}>
      <span class="size-[7px] rounded-full bg-accent"></span>
      Clipping your screen
    </Chip>
  {:else}
    <Chip {art}>
      <Gamepad class="-ml-0.5 size-[19px] opacity-70" />
      <span class="opacity-80">Waiting for a game</span>
    </Chip>
  {/if}

  {#if !current.error}
    <Chip {art} disabled={!ready || saving} onclick={save} label="Save a clip">
      {#if clipper.saveBound}<Key {art} keys={clipper.saveKey} />{/if}
      <span class="grid">
        <span class="col-start-1 row-start-1 transition-all duration-300 ease-snap {saved ? '-translate-y-1.5 opacity-0' : ''}">Clip {length}</span>
        <span class="col-start-1 row-start-1 transition-all duration-300 ease-snap {saved ? '' : 'translate-y-1.5 opacity-0'}">Saved</span>
      </span>
    </Chip>
    <RecordButton {art} />
  {/if}

  {#if settings}
    <Chip {art} onclick={() => navigation.go({ name: "settings" })} label="Recording settings">
      <Settings class="-ml-0.5 size-[18px] opacity-80" />
      <span class="opacity-85">{settings.framerate} fps · {QUALITY[settings.quality]}</span>
    </Chip>
  {/if}
</div>
