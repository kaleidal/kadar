<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import AddCircle from "~icons/solar/add-circle-bold";
  import Gamepad from "~icons/solar/gamepad-bold";
  import WindowFrame from "~icons/solar/window-frame-bold";
  import { dialogs } from "../../../lib/dialogs.svelte";
  import { clipper } from "../../../lib/recording/clipper.svelte";
  import Switch from "../../settings/Switch.svelte";
  import PanelHead from "./PanelHead.svelte";
  import SettingsLink from "./SettingsLink.svelte";
  import WindowPicker from "./WindowPicker.svelte";

  let { close }: { close: () => void } = $props();

  const QUALITY = { compact: "Smaller", balanced: "Balanced", best: "Sharper" } as const;

  const current = $derived(clipper.state);
  const settings = $derived(clipper.settings);
  const ready = $derived(current.capturing && current.seen);
  let picking = $state(false);
</script>

{#if picking}
  <WindowPicker back={() => (picking = false)} {close} />
{:else}
  <PanelHead title="Record with Kadar" {close}>
    <span class="flex items-center gap-2.5 text-[12.5px] font-semibold text-muted">
      {current.paused ? "Off" : "On"}
      <Switch label="Record with Kadar" checked={!current.paused} onchange={(on) => clipper.pause(!on)} />
    </span>
  </PanelHead>

  {#if current.paused}
    <div class="mx-4 mb-2 flex flex-col items-center gap-2 rounded-[12px] bg-raised px-4 py-5 text-center">
      <Gamepad class="size-5 text-muted" />
      <p class="text-[14.5px] font-medium">Recording is off</p>
    </div>
  {:else if current.game}
    {@const game = current.game}
    <div class="mx-4 mb-2 grid grid-cols-[minmax(0,1fr)_96px] gap-2">
      <div class="relative flex min-h-[92px] flex-col items-center justify-center gap-2 overflow-hidden rounded-[12px] bg-raised px-3 py-4 text-center">
        {#if game.cover}
          <img src={fileUrl(game.cover)} alt="" class="size-10 rounded-[9px] object-cover" draggable="false" />
        {:else if current.chosen}
          <WindowFrame class="size-5 text-muted" />
        {/if}
        {#if current.blind}
          <p class="text-[14.5px] font-medium">Kadar can't see {game.name}</p>
          <button
            type="button"
            class="text-[13px] text-muted underline-offset-2 hover:text-fg hover:underline"
            onclick={() => {
              close();
              dialogs.show("blind");
            }}>Why?</button
          >
        {:else}
          <p class="flex max-w-full items-center gap-2 text-[14.5px] font-medium">
            {#if ready}<span class="size-[7px] shrink-0 rounded-full bg-accent"></span>{/if}
            <span class="truncate">{ready ? `Recording ${game.name}` : `Looking for ${game.name}`}</span>
          </p>
        {/if}
        {#if current.chosen}
          <button
            type="button"
            aria-label="Go back to finding games"
            title="Go back to finding games"
            class="absolute top-2 right-2 grid size-6 place-items-center rounded-full text-muted transition-colors hover:bg-fg/8 hover:text-fg"
            onclick={() => clipper.choose(null)}
          >
            <svg viewBox="0 0 12 12" class="size-2.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M2.5 2.5l7 7m0-7l-7 7" /></svg>
          </button>
        {/if}
      </div>
      <button
        type="button"
        class="flex flex-col items-center justify-center gap-1.5 rounded-[12px] bg-raised text-[13px] font-medium text-muted transition-colors hover:bg-edge hover:text-fg"
        onclick={() => (picking = true)}
      >
        <AddCircle class="size-5" />
        Pick window
      </button>
    </div>
  {:else}
    <button
      type="button"
      class="mx-4 mb-2 flex w-[calc(100%-2rem)] flex-col items-center gap-1.5 rounded-[12px] bg-raised px-4 py-5 text-center transition-colors hover:bg-edge"
      onclick={() => (picking = true)}
    >
      <Gamepad class="size-5 text-muted" />
      <span class="text-[14.5px] font-medium">Start your game</span>
      <span class="text-[13px] text-muted">Or pick its window here</span>
    </button>
  {/if}

  {#if settings}
    <div class="flex h-12 items-center justify-between px-4 text-[14px]">
      <span class="font-medium">Quality</span>
      <span class="text-muted">{QUALITY[settings.quality]} · {settings.framerate} fps</span>
    </div>
    <div class="flex h-12 items-center justify-between px-4 text-[14px]">
      <span class="font-medium">Microphone</span>
      <Switch label="Microphone" checked={settings.microphone} onchange={(microphone) => clipper.configure({ microphone })} />
    </div>
  {/if}

  <SettingsLink label="Recorder settings" section="recording" {close} />
{/if}
