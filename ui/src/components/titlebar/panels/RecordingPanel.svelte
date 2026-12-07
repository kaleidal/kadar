<script lang="ts">
  import { clipper } from "../../../lib/recording/clipper.svelte";
  import HotkeyField from "../../settings/HotkeyField.svelte";
  import PanelHead from "./PanelHead.svelte";
  import SettingsLink from "./SettingsLink.svelte";

  let { close }: { close: () => void } = $props();

  const settings = $derived(clipper.settings);
  const recording = $derived(clipper.state.recording !== null);
</script>

<PanelHead title="Recording" section="hotkeys" {close} />

{#if settings}
  <p class="flex items-center gap-2 px-4 pb-3 text-[13px] text-muted">
    <svg viewBox="0 0 16 16" class="size-4 shrink-0" fill="currentColor"><path d="M8 1.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13Zm.75 9.75h-1.5V7h1.5v4.25ZM8 5.9a.9.9 0 1 1 0-1.8.9.9 0 0 1 0 1.8Z" /></svg>
    {#if recording}
      Recording now. Press the hotkey again to stop.
    {:else if clipper.state.game}
      Begin and end a recording of any length.
    {:else}
      Open a game, then begin and end a recording of any length.
    {/if}
  </p>
  <div class="mx-4 mb-4 flex h-12 items-center justify-center rounded-[10px] bg-panel">
    <HotkeyField label="Start or stop recording" value={settings.recordShortcut} onchange={(recordShortcut) => clipper.configure({ recordShortcut })} />
  </div>
{/if}

<SettingsLink label="Storage limit and settings" section="storage" {close} />
