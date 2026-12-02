<script lang="ts">
  import { shell } from "@lantharos/sabine";
  import { clipper } from "../../lib/clipper.svelte";
  import { same } from "../../lib/hotkey";
  import { library } from "../../lib/library.svelte";
  import AccountSection from "../account/AccountSection.svelte";
  import HotkeyField from "../settings/HotkeyField.svelte";
  import Row from "../settings/Row.svelte";
  import Segmented from "../settings/Segmented.svelte";
  import Switch from "../settings/Switch.svelte";
  import PageHeader from "./PageHeader.svelte";

  const settings = $derived(clipper.settings);
  const shortcutHint = $derived.by(() => {
    const shortcut = clipper.shortcut;
    if (!settings || !shortcut) return undefined;
    if (!same(settings.saveShortcut, shortcut.registered)) return "Takes effect the next time Kadar starts";
    if (!shortcut.bound) return "Another app already uses this key";
    return shortcut.desktopManaged ? "Your desktop's shortcut settings can override it" : undefined;
  });
</script>

<div class="scrollbar-thin h-full overflow-y-auto px-8 pt-7 pb-10">
  <PageHeader title="Settings" />
  {#if settings}
    <div class="mt-5 max-w-[720px]">
      <Row label="Record" hint="Nothing is written to disk until you press {clipper.saveKey}">
        <Segmented
          label="Record"
          value={settings.capture}
          options={[
            { value: "games", label: "While playing" },
            { value: "always", label: "Always" },
          ]}
          onchange={(capture) => clipper.configure({ capture })}
        />
      </Row>
      <Row label="Clip length">
        <Segmented
          label="Clip length"
          value={settings.replaySeconds}
          options={[
            { value: 30, label: "30s" },
            { value: 60, label: "1 min" },
            { value: 120, label: "2 min" },
            { value: 300, label: "5 min" },
          ]}
          onchange={(replaySeconds) => clipper.configure({ replaySeconds })}
        />
      </Row>
      <Row label="Frame rate">
        <Segmented
          label="Frame rate"
          value={settings.framerate}
          options={[
            { value: 30, label: "30" },
            { value: 60, label: "60" },
            { value: 120, label: "120" },
          ]}
          onchange={(framerate) => clipper.configure({ framerate })}
        />
      </Row>
      <Row label="Quality">
        <Segmented
          label="Quality"
          value={settings.quality}
          options={[
            { value: "compact", label: "Smaller" },
            { value: "balanced", label: "Balanced" },
            { value: "best", label: "Sharper" },
          ]}
          onchange={(quality) => clipper.configure({ quality })}
        />
      </Row>
      <Row label="Microphone" hint="Recorded on its own track, so you can mute it later">
        <Switch label="Microphone" checked={settings.microphone} onchange={(microphone) => clipper.configure({ microphone })} />
      </Row>
      <Row label="Start with your computer">
        <Switch label="Start with your computer" checked={settings.startAtLogin} onchange={(startAtLogin) => clipper.configure({ startAtLogin })} />
      </Row>
      <Row label="Save clip" hint={shortcutHint}>
        <HotkeyField label="Save clip" value={settings.saveShortcut} onchange={(saveShortcut) => clipper.configure({ saveShortcut })} />
      </Row>
      <Row label="Storage limit" hint="The oldest clips you haven't trimmed or renamed go to the trash">
        <Segmented
          label="Storage limit"
          value={settings.storageLimit ?? 0}
          options={[
            { value: 0, label: "Off" },
            { value: 10, label: "10 GB" },
            { value: 25, label: "25 GB" },
            { value: 50, label: "50 GB" },
            { value: 100, label: "100 GB" },
          ]}
          onchange={(limit) => clipper.configure({ storageLimit: limit || null })}
        />
      </Row>
      <Row label="Clips folder" hint={library.folder}>
        <button
          type="button"
          class="rounded-full bg-chip px-3.5 py-1.5 text-[13px] font-medium transition-colors hover:bg-edge"
          onclick={() => shell.showFolder(library.folder)}
        >
          Open
        </button>
      </Row>
    </div>
    <AccountSection />
  {/if}
</div>
