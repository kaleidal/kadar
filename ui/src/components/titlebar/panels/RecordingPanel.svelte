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
  <p class="px-4 pb-3 text-[13px] text-muted">
    {recording ? "Press again to stop" : clipper.state.game ? "Record for as long as you like" : "Open a game to record for as long as you like"}
  </p>
  <div class="mx-4 mb-4 flex h-12 items-center justify-center rounded-[10px] bg-panel">
    <HotkeyField label="Start or stop recording" value={settings.recordShortcut} onchange={(recordShortcut) => clipper.configure({ recordShortcut })} />
  </div>
{/if}

<SettingsLink label="Storage limit and settings" section="storage" {close} />
