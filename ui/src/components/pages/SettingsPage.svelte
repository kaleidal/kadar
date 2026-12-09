<script lang="ts">
  import { CLIP_LENGTHS } from "../../lib/recording/lengths";
  import { files } from "@lantharos/sabine";
  import Folder from "~icons/solar/folder-bold";
  import Keyboard from "~icons/solar/keyboard-bold";
  import General from "~icons/solar/settings-minimalistic-bold";
  import User from "~icons/solar/user-circle-bold";
  import Camera from "~icons/solar/videocamera-record-bold";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { commands, type Hotkey, type Storage } from "../../bindings";
  import { clock, day, size } from "../../lib/format";
  import { same } from "../../lib/recording/hotkey";
  import { library } from "../../lib/library/library.svelte";
  import { backups } from "../../lib/library/backup.svelte";
  import { medal } from "../../lib/library/medal.svelte";
  import { windows } from "../../lib/platform";
  import Avatar from "../account/Avatar.svelte";
  import Button from "../chrome/Button.svelte";
  import HotkeyField from "../settings/HotkeyField.svelte";
  import Row from "../settings/Row.svelte";
  import Section from "../settings/Section.svelte";
  import Segmented from "../settings/Segmented.svelte";
  import Switch from "../settings/Switch.svelte";
  import StorageOverview from "../settings/StorageOverview.svelte";
  import UpdateRow from "../updates/UpdateRow.svelte";

  const settings = $derived(clipper.settings);
  const account = $derived(cloud.account);

  function hint(wanted: Hotkey | undefined, registered: Hotkey | undefined, bound: boolean | undefined) {
    const shortcut = clipper.shortcut;
    if (!wanted || !registered || !shortcut) return undefined;
    if (!same(wanted, registered)) return "Takes effect the next time Kadar starts";
    if (!bound) return "Another app already uses this key";
    return shortcut.desktopManaged ? "Your desktop can override this key" : undefined;
  }

  const medalHint = $derived(
    medal.phase === "running"
      ? `Importing · ${Math.round(medal.share * 100)}%`
      : "Bring over your clips from Medal",
  );

  function importMedal() {
    if (medal.phase !== "running") void medal.check();
    dialogs.show("medal");
  }

  async function chooseFolder() {
    const clipsFolder = await files.chooseFolder({ title: "Choose where Kadar saves clips", from: library.folder });
    if (!clipsFolder || clipsFolder === library.folder) return;
    await clipper.configure({ clipsFolder });
    await library.load();
  }

  const GIGABYTE = 1_000_000_000;
  let storage = $state<Storage | null>(null);

  const backupHint = $derived.by(() => {
    if (!backups.allowed) return "Keep every clip safe with Kadar Plus";
    if (backups.current) return `Backing up ${Math.min(backups.done + 1, backups.total)} of ${backups.total}`;
    if (backups.mode === "off") return "Off";
    const what = backups.mode === "every" ? "Every clip" : "Named clips";
    return backups.last ? `${what} · last backup ${day(backups.last).replace(/^(Today|Yesterday)/, (word) => word.toLowerCase())}, ${clock(backups.last)}` : what;
  });

  $effect(() => {
    void library.local;
    commands
      .libraryStorage()
      .then((measured) => (storage = measured))
      .catch(() => {});
  });

  const shortcutHint = $derived(hint(settings?.saveShortcut, clipper.shortcut?.registered, clipper.shortcut?.bound));
  const recordHint = $derived(hint(settings?.recordShortcut, clipper.shortcut?.record, clipper.shortcut?.recordBound));
  const markHint = $derived(hint(settings?.markShortcut, clipper.shortcut?.mark, clipper.shortcut?.markBound));
</script>

<div class="scrollbar-thin h-full overflow-y-auto px-8 pt-7 pb-16">
  {#if settings}
    <div class="mx-auto flex max-w-[760px] flex-col gap-8">
      <Section id="recording" title="Recording" icon={Camera}>
        <Row label="Clip length">
          <Segmented
            label="Clip length"
            value={settings.replaySeconds}
            options={CLIP_LENGTHS}
            onchange={(replaySeconds) => clipper.configure({ replaySeconds })}
          />
        </Row>
        <Row label="Frame rate">
          <Segmented
            label="Frame rate"
            value={settings.framerate}
            options={[
              { value: 30, label: "30 fps" },
              { value: 60, label: "60 fps" },
              { value: 120, label: "120 fps" },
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
        <Row label="Microphone">
          <Switch label="Microphone" checked={settings.microphone} onchange={(microphone) => clipper.configure({ microphone })} />
        </Row>
        <Row label="Show notices in game">
          <Switch label="Show notices in game" checked={settings.overlay} onchange={(overlay) => clipper.configure({ overlay })} />
        </Row>
      </Section>

      <Section id="hotkeys" title="Hotkeys" icon={Keyboard}>
        <Row label="Save clip" hint={shortcutHint}>
          <HotkeyField label="Save clip" value={settings.saveShortcut} onchange={(saveShortcut) => clipper.configure({ saveShortcut })} />
        </Row>
        <Row label="Start or stop recording" hint={recordHint}>
          <HotkeyField label="Start or stop recording" value={settings.recordShortcut} onchange={(recordShortcut) => clipper.configure({ recordShortcut })} />
        </Row>
        <Row label="Mark a moment while recording" hint={markHint}>
          <HotkeyField label="Mark a moment" value={settings.markShortcut} onchange={(markShortcut) => clipper.configure({ markShortcut })} />
        </Row>
      </Section>

      <Section id="storage" title="Storage" icon={Folder}>
        <StorageOverview {storage} {account} limit={settings.storageLimit ? settings.storageLimit * GIGABYTE : null} />
        {#if account}
          <Row label="Back up to the cloud" hint={backupHint}>
            {#if backups.allowed}
              <Button onclick={() => dialogs.show("backup")}>Manage…</Button>
            {:else}
              <Button variant="primary" onclick={() => dialogs.show("plan")}>Upgrade…</Button>
            {/if}
          </Row>
        {/if}
        <Row label="Clips folder" hint={library.folder}>
          <Button onclick={chooseFolder}>Choose…</Button>
        </Row>
        <Row label="Storage limit" hint="Oldest untouched clips go to the trash">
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
        {#if windows}
          <Row label="Import from Medal" hint={medalHint}>
            <Button onclick={importMedal}>{medal.phase === "running" ? "Show progress" : "Import…"}</Button>
          </Row>
        {/if}
      </Section>

      <Section id="general" title="General" icon={General}>
        <Row label="Start with your computer">
          <Switch label="Start with your computer" checked={settings.startAtLogin} onchange={(startAtLogin) => clipper.configure({ startAtLogin })} />
        </Row>
        <UpdateRow />
      </Section>

      <Section id="account" title="Account" icon={User}>
        {#if account}
          <div class="flex items-center gap-3.5 px-5 py-3.5">
            <Avatar {account} class="size-10 text-[14px]" />
            <div class="min-w-0 flex-1">
              <p class="truncate text-[14px]">{account.name}</p>
              <p class="truncate text-[12.5px] text-muted">
                {account.plan === "paid" ? "Kadar Plus" : "Free plan"} · {size(account.used)} of {size(account.limits.storage)} used
              </p>
            </div>
            <Button onclick={() => dialogs.show("account")}>Manage</Button>
          </div>
        {:else}
          <Row label="Not signed in">
            <Button variant="primary" onclick={() => dialogs.show("account")}>Sign in…</Button>
          </Row>
        {/if}
      </Section>
    </div>
  {/if}
</div>
