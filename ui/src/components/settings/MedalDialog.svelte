<script lang="ts">
  import Download from "~icons/solar/cloud-download-bold";
  import Done from "~icons/solar/check-circle-bold";
  import Problem from "~icons/solar/danger-circle-bold";
  import Skipped from "~icons/solar/history-bold";
  import Monitor from "~icons/solar/monitor-bold";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { medal } from "../../lib/library/medal.svelte";
  import Button from "../chrome/Button.svelte";
  import Modal from "../chrome/Modal.svelte";

  const plan = $derived(medal.plan);
  const result = $derived(medal.result);
  const progress = $derived(medal.progress);
  const wanted = $derived(plan ? plan.copy + plan.download : 0);

  const title = $derived(
    medal.phase === "running" ? "Importing from Medal" : medal.phase === "done" ? (result?.cancelled ? "Import stopped" : "Import finished") : "Import from Medal",
  );

  function clips(count: number) {
    return count === 1 ? "1 clip" : `${count.toLocaleString()} clips`;
  }

  function runtime(seconds: number) {
    const minutes = Math.round(seconds / 60);
    if (minutes < 1) return "under a minute of video";
    if (minutes < 60) return `about ${minutes} min of video`;
    const hours = Math.floor(minutes / 60);
    const rest = minutes % 60;
    return `about ${hours} hr${rest ? ` ${rest} min` : ""} of video`;
  }

  // The one line of explanation, under the title, only while there's something to decide.
  const detail = $derived(
    medal.phase === "ready" && wanted > 0 ? "Keeps names, games and dates. Stop anytime and pick up later." : undefined,
  );

  const close = () => dialogs.close();
</script>

{#snippet line(Icon: typeof Monitor, heading: string, detail: string, tone = "text-muted")}
  <div class="flex items-start gap-3.5 px-4 py-3.5">
    <span class="mt-0.5 grid size-9 shrink-0 place-items-center rounded-[10px] bg-chip {tone}">
      <Icon class="size-[18px]" />
    </span>
    <div class="min-w-0">
      <p class="text-[14px] font-medium">{heading}</p>
      <p class="mt-0.5 text-[12.5px] text-muted">{detail}</p>
    </div>
  </div>
{/snippet}

<Modal {title} {detail} width={460} onclose={close} {footer}>
  {#if medal.phase === "checking"}
    <div class="flex items-center gap-3 py-6 text-[13.5px] text-muted">
      <span class="size-4 animate-spin rounded-full border-2 border-edge border-t-fg"></span>
      Reading Medal's library…
    </div>
  {:else if medal.phase === "failed"}
    <div class="flex items-start gap-3 rounded-[12px] bg-panel px-4 py-3.5 text-[13.5px]">
      <Problem class="mt-px size-[18px] shrink-0 text-danger" />
      <p>{medal.error}</p>
    </div>
  {:else if medal.phase === "ready" && plan}
    {#if wanted === 0}
      <p class="text-[13.5px] text-muted">
        {plan.already > 0 ? `All ${clips(plan.already)} from Medal are already in Kadar.` : "Medal has no clips to bring over."}
      </p>
    {:else}
      <div class="divide-y divide-edge/60 overflow-hidden rounded-[14px] border border-edge/60 bg-panel">
        {#if plan.copy > 0}
          {@render line(Monitor, `Copy ${clips(plan.copy)}`, "Already on this computer")}
        {/if}
        {#if plan.download > 0}
          {@render line(Download, `Download ${clips(plan.download)}`, `From medal.tv · ${runtime(plan.downloadSeconds)}`)}
        {/if}
        {#if plan.already > 0}
          {@render line(Skipped, `Skip ${clips(plan.already)}`, "Already in Kadar")}
        {/if}
      </div>
    {/if}
  {:else if medal.phase === "running"}
    <div class="py-1">
      <div class="flex items-baseline text-[13.5px]">
        <span class="font-medium">
          {#if progress && progress.total > 0}
            {Math.min(progress.done + 1, progress.total)} of {progress.total}
          {:else}
            Getting started…
          {/if}
        </span>
        <span class="ml-auto text-muted tabular-nums">{Math.round(medal.share * 100)}%</span>
      </div>
      <div class="mt-2.5 h-2 overflow-hidden rounded-full bg-chip">
        <div class="h-full rounded-full bg-accent transition-[width] duration-200" style:width="{medal.share * 100}%"></div>
      </div>
      <p class="mt-2.5 truncate text-[12.5px] text-muted">
        {medal.stopping ? "Stopping after this clip…" : progress?.name || " "}
      </p>
    </div>
  {:else if medal.phase === "done" && result}
    {@const brought = result.imported + result.downloaded}
    <div class="divide-y divide-edge/60 overflow-hidden rounded-[14px] border border-edge/60 bg-panel">
      {@render line(
        Done,
        brought > 0 ? `Brought over ${clips(brought)}` : "No new clips",
        [result.imported > 0 && `${result.imported} copied`, result.downloaded > 0 && `${result.downloaded} downloaded`, result.already > 0 && `${result.already} already here`]
          .filter(Boolean)
          .join(" · ") || "Everything was already in Kadar",
        "text-fg",
      )}
      {#if result.refused + result.failed > 0}
        {@render line(
          Problem,
          `${clips(result.refused + result.failed)} couldn't be brought over`,
          result.failed > 0 ? "medal.tv didn't answer for some. Import again to retry them." : "medal.tv wouldn't hand them over. They may have been deleted there.",
        )}
      {/if}
    </div>
  {/if}
</Modal>

{#snippet footer()}
  {#if medal.phase === "ready" && plan && wanted > 0}
    <Button onclick={close}>Cancel</Button>
    <Button variant="primary" onclick={() => medal.start()}>Import {clips(wanted)}</Button>
  {:else if medal.phase === "running"}
    <Button onclick={close}>Hide</Button>
    <Button variant="danger" disabled={medal.stopping} onclick={() => medal.cancel()}>Stop</Button>
  {:else if medal.phase === "failed"}
    <Button onclick={close}>Close</Button>
    <Button variant="primary" onclick={() => medal.check()}>Try again</Button>
  {:else if medal.phase !== "checking"}
    <Button variant="primary" onclick={close}>Done</Button>
  {/if}
{/snippet}
