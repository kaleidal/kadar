<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import Gamepad from "~icons/solar/gamepad-bold";
  import { dialogs } from "../../../lib/dialogs.svelte";
  import { clipper } from "../../../lib/recording/clipper.svelte";
  import Switch from "../../settings/Switch.svelte";
  import PanelHead from "./PanelHead.svelte";
  import SettingsLink from "./SettingsLink.svelte";

  let { close }: { close: () => void } = $props();

  const QUALITY = { compact: "Smaller", balanced: "Balanced", best: "Sharper" } as const;

  const current = $derived(clipper.state);
  const settings = $derived(clipper.settings);
  const ready = $derived(current.capturing && current.seen);
</script>

<PanelHead title="Record with Kadar" {close}>
  <span class="flex items-center gap-2.5 text-[12.5px] font-semibold text-muted">
    {current.paused ? "Off" : "On"}
    <Switch label="Record with Kadar" checked={!current.paused} onchange={(on) => clipper.pause(!on)} />
  </span>
</PanelHead>

<div class="mx-4 mb-2 flex flex-col items-center gap-2 rounded-[12px] bg-raised px-4 py-5 text-center">
  {#if current.paused}
    <Gamepad class="size-5 text-muted" />
    <p class="text-[14.5px] font-medium">Recording is off</p>
  {:else if current.game}
    {#if current.game.cover}
      <img src={fileUrl(current.game.cover)} alt="" class="size-10 rounded-[9px] object-cover" draggable="false" />
    {/if}
    {#if current.blind}
      <p class="text-[14.5px] font-medium">Kadar can't see {current.game.name}</p>
      <button
        type="button"
        class="text-[13px] text-muted underline-offset-2 hover:text-fg hover:underline"
        onclick={() => {
          close();
          dialogs.show("blind");
        }}>Why?</button
      >
    {:else}
      <p class="flex items-center gap-2 text-[14.5px] font-medium">
        {#if ready}<span class="size-[7px] rounded-full bg-accent"></span>{/if}
        {ready ? `Recording ${current.game.name}` : `Looking for ${current.game.name}`}
      </p>
    {/if}
  {:else}
    <Gamepad class="size-5 text-muted" />
    <p class="text-[14.5px] font-medium">Waiting for a game</p>
  {/if}
</div>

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
