<script lang="ts">
  import { shell } from "@lantharos/sabine";
  import { clipper } from "../../lib/clipper.svelte";
  import { library } from "../../lib/library.svelte";
  import AccountSection from "../account/AccountSection.svelte";
  import Row from "../settings/Row.svelte";
  import Segmented from "../settings/Segmented.svelte";
  import Switch from "../settings/Switch.svelte";
  import PageHeader from "./PageHeader.svelte";

  const settings = $derived(clipper.settings);
</script>

<div class="scrollbar-thin h-full overflow-y-auto pr-8 pb-10 pl-4">
  <PageHeader title="Settings" />
  {#if settings}
    <div class="mt-5 max-w-[720px]">
      <Row label="Record" hint="Nothing is written to disk until you press F8">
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
      <Row label="Microphone" hint="Recorded on its own track, so you can mute it later">
        <Switch label="Microphone" checked={settings.microphone} onchange={(microphone) => clipper.configure({ microphone })} />
      </Row>
      <Row label="Start with your computer">
        <Switch label="Start with your computer" checked={settings.startAtLogin} onchange={(startAtLogin) => clipper.configure({ startAtLogin })} />
      </Row>
      <Row label="Save clip">
        <kbd class="rounded-lg bg-coal px-3 py-1.5 font-sans text-[13px] font-medium shadow-[inset_0_-2px_0_0_var(--color-ink)]">F8</kbd>
      </Row>
      <Row label="Clips folder" hint={library.folder}>
        <button
          type="button"
          class="rounded-full bg-ash px-3.5 py-1.5 text-[13px] font-medium transition-colors hover:bg-smoke"
          onclick={() => shell.showFolder(library.folder)}
        >
          Open
        </button>
      </Row>
    </div>
    <AccountSection />
  {/if}
</div>
