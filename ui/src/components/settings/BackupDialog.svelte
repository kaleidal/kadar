<script lang="ts">
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { clock, day } from "../../lib/format";
  import { backups } from "../../lib/library/backup.svelte";
  import { library } from "../../lib/library/library.svelte";
  import { title } from "../../lib/library/names";
  import { liveUpload } from "../../lib/player/sharing.svelte";
  import { clipper } from "../../lib/recording/clipper.svelte";
  import CloudUsage from "../account/CloudUsage.svelte";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";
  import Segmented from "./Segmented.svelte";
  import Switch from "./Switch.svelte";

  const MODES = {
    off: "Only clips you share go online",
    named: "Clips go online once you name them",
    every: "Every clip you save goes online",
  };

  const account = $derived(cloud.account);
  const running = $derived(backups.current !== null);
  const online = $derived(library.clips.filter((clip) => liveUpload(clip)).length);
  const missing = $derived(backups.missing.length);
  const overall = $derived(backups.total > 0 ? (backups.done + backups.progress) / backups.total : 0);

  const clips = (count: number) => (count === 1 ? "1 clip" : `${count.toLocaleString()} clips`);
  const close = () => dialogs.close();
</script>

{#if account}
  <Modal title="Cloud backup" width={440} onclose={close} {footer}>
    <Segmented
      label="What to back up"
      value={backups.mode}
      options={[
        { value: "off", label: "Off" },
        { value: "named", label: "Named clips" },
        { value: "every", label: "Every clip" },
      ]}
      onchange={(backup) => clipper.configure({ backup })}
    />
    <p class="mt-2.5 text-[13px] text-muted">{MODES[backups.mode]}</p>

    {#if backups.mode !== "off"}
      <div class="mt-5 flex items-center gap-6">
        <div class="min-w-0 flex-1">
          <p class="text-[14px] font-medium">Free up space</p>
          <p class="mt-0.5 text-[13px] text-muted">Remove backed-up clips from this PC</p>
        </div>
        <Switch label="Free up space" checked={clipper.settings?.offload ?? false} onchange={(offload) => clipper.configure({ offload })} />
      </div>
    {/if}

    <div class="mt-5 flex flex-col gap-1">
      <div class="rounded-[12px] bg-panel px-4 py-3.5">
        {#if running}
          <div class="flex items-baseline text-[13.5px]">
            <span class="font-medium">Backing up {Math.min(backups.done + 1, backups.total)} of {backups.total}</span>
            <span class="ml-auto text-muted tabular-nums">{Math.round(overall * 100)}%</span>
          </div>
          <div class="mt-2.5 h-1.5 overflow-hidden rounded-full bg-chip">
            <div class="h-full rounded-full bg-accent transition-[width] duration-200" style:width="{overall * 100}%"></div>
          </div>
          <p class="mt-2.5 truncate text-[12.5px] text-muted">{backups.current && title(backups.current)}</p>
        {:else}
          <dl class="grid grid-cols-2 gap-4">
            <div>
              <dt class="text-[12.5px] text-muted">In the cloud</dt>
              <dd class="mt-0.5 text-[15px] font-medium">{clips(online)}</dd>
            </div>
            <div>
              <dt class="text-[12.5px] text-muted">Last backup</dt>
              <dd class="mt-0.5 text-[15px] font-medium">{backups.last ? `${day(backups.last)}, ${clock(backups.last)}` : "Never"}</dd>
            </div>
          </dl>
          {#if missing > 0}
            <p class="mt-3 text-[12.5px] text-muted">{clips(missing)} not backed up yet</p>
          {/if}
        {/if}
      </div>
      <div class="rounded-[12px] bg-panel px-4 py-3.5">
        <CloudUsage {account} />
      </div>
    </div>
  </Modal>
{/if}

{#snippet footer()}
  <Button variant="ghost" onclick={close}>Done</Button>
  {#if running}
    {#if backups.queue.length > 0}<Button onclick={() => backups.stop()}>Stop</Button>{/if}
  {:else if missing > 0}
    <Button variant="primary" onclick={() => backups.now()}>Back up {clips(missing)}</Button>
  {/if}
{/snippet}
