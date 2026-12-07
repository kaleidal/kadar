<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { fade } from "svelte/transition";
  import Gamepad from "~icons/solar/gamepad-bold";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { problem } from "../../lib/report.svelte";
  import Chip from "./Chip.svelte";
  import Key from "./Key.svelte";
  import ClipsPanel from "./panels/ClipsPanel.svelte";
  import Menu from "./Menu.svelte";
  import RecordButton from "./RecordButton.svelte";
  import RecorderPanel from "./panels/RecorderPanel.svelte";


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

<div class="flex min-w-0 items-center gap-2">
  {#if current.error}
    <Chip {art} onclick={() => clipper.retry()}>Recording stopped · Try again</Chip>
  {:else}
    {#snippet recorder(close: () => void)}
      <RecorderPanel {close} />
    {/snippet}
    {#if current.game && !current.paused}
      {@const game = current.game}
      {@const picture = game.hero ?? game.cover}
      <!-- Like Medal: the game's art fills a block of the bar behind what Kadar is doing. -->
      <Menu art={false} label="Recorder" children={recorder}>
        {#snippet trigger(open: boolean)}
          <span class="group relative -my-px flex h-[60px] w-[250px] items-center overflow-hidden text-left">
            {#if picture}
              {#key picture}
                <!-- Fades out to both sides rather than into a colour, so it melts into whatever the bar is. -->
                <img
                  src={fileUrl(picture)}
                  alt=""
                  class="absolute inset-0 size-full object-cover object-[center_30%] transition-[filter] duration-150 [mask-image:linear-gradient(90deg,transparent,black_35%,black_50%,transparent)] {open
                    ? 'brightness-[0.62]'
                    : 'brightness-[0.48] group-hover:brightness-[0.58]'}"
                  draggable="false"
                  in:fade={{ duration: 300 }}
                />
              {/key}
            {/if}
            <span class="relative flex min-w-0 flex-col px-4 leading-tight text-white [text-shadow:0_1px_2px_rgb(0_0_0/0.5)]">
              <span class="text-[12.5px] font-semibold">{ready ? "Now clipping" : "Getting ready"}</span>
              <span class="truncate text-[15.5px] font-bold">{game.name}</span>
            </span>
          </span>
        {/snippet}
      </Menu>
    {:else}
      <Menu {art} label="Recorder" children={recorder}>
        {#snippet chip()}
          <Gamepad class="-ml-0.5 size-[17px] opacity-70" />
          <span class="opacity-80">{current.paused ? "Recording off" : "Waiting for a game"}</span>
        {/snippet}
      </Menu>
    {/if}

    <Menu {art} label="Clips" width={420}>
      {#snippet chip()}
        <span class="flex items-center gap-2.5 transition-opacity {ready || saved ? '' : 'opacity-50'}">
        {#if clipper.saveBound}<Key {art} keys={clipper.saveKey} />{/if}
        <span class="grid">
          <span class="col-start-1 row-start-1 transition-all duration-300 ease-snap {saved ? '-translate-y-1.5 opacity-0' : ''}">Clip {length}</span>
          <span class="col-start-1 row-start-1 transition-all duration-300 ease-snap {saved ? '' : 'translate-y-1.5 opacity-0'}">Saved</span>
        </span>
        </span>
      {/snippet}
      {#snippet children(close)}
        <ClipsPanel {close} {ready} {saving} onsave={save} />
      {/snippet}
    </Menu>
    <RecordButton {art} />
  {/if}
</div>
