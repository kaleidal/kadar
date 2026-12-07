<script lang="ts">
  import { clipper } from "../../../lib/recording/clipper.svelte";
  import HotkeyField from "../../settings/HotkeyField.svelte";
  import Segmented from "../../settings/Segmented.svelte";
  import PanelHead from "./PanelHead.svelte";

  let { close, ready, saving, onsave }: { close: () => void; ready: boolean; saving: boolean; onsave: () => void } = $props();

  const settings = $derived(clipper.settings);
</script>

<PanelHead title="Clips" section="hotkeys" {close} />

{#if settings}
  <p class="px-4 pb-3 text-[13px] text-muted">Kadar keeps the last moments of your game ready. Nothing is saved until you clip.</p>
  <div class="flex items-center justify-between gap-3 px-4 pb-4">
    <HotkeyField label="Save clip" value={settings.saveShortcut} onchange={(saveShortcut) => clipper.configure({ saveShortcut })} />
    <Segmented
      label="Clip length"
      value={settings.replaySeconds}
      options={[
        { value: 30, label: "30s" },
        { value: 60, label: "1m" },
        { value: 120, label: "2m" },
        { value: 300, label: "5m" },
      ]}
      onchange={(replaySeconds) => clipper.configure({ replaySeconds })}
    />
  </div>
  {#if ready}
    <button
      type="button"
      class="flex h-12 w-full items-center justify-center border-t border-edge/50 text-[13.5px] font-medium transition-colors enabled:hover:bg-fg/5 disabled:text-muted"
      disabled={saving}
      onclick={() => {
        onsave();
        close();
      }}
    >
      Save a clip now
    </button>
  {/if}
{/if}
