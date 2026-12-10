<script lang="ts" module>
  export type Notice = "clipping" | "saved" | "recording" | "recorded" | "blind";
</script>

<script lang="ts">
  import Check from "~icons/solar/check-circle-bold";
  import Danger from "~icons/solar/danger-triangle-bold";
  import { onMount } from "svelte";
  import Mark from "../chrome/Mark.svelte";

  const MAPPING = 240;
  const VISIBLE = 2800;

  let { notice, game, saveKey, recordKey }: { notice: Notice; game: string; saveKey: string; recordKey: string } = $props();

  let phase = $state<"hidden" | "in" | "out">("hidden");

  onMount(() => {
    const timers: ReturnType<typeof setTimeout>[] = [];
    const enter = () => {
      timers.push(setTimeout(() => (phase = "in"), MAPPING));
      timers.push(setTimeout(() => (phase = "out"), MAPPING + VISIBLE));
    };
    if (document.visibilityState === "visible") enter();
    else document.addEventListener("visibilitychange", enter, { once: true });
    return () => {
      document.removeEventListener("visibilitychange", enter);
      timers.forEach(clearTimeout);
    };
  });
</script>

<div class="notice" data-phase={phase}>
  <span class="layer edge"></span>
  <span class="layer glow"></span>
  <div class="layer panel">
    <span class="icon">
      {#if notice === "clipping"}
        <Mark class="size-7" />
      {:else if notice === "blind"}
        <span class="grid size-7 place-items-center bg-edge text-fg">
          <Danger class="size-[16px]" />
        </span>
      {:else if notice === "recording"}
        <span class="grid size-7 place-items-center bg-edge">
          <span class="size-2.5 animate-pulse rounded-full bg-accent"></span>
        </span>
      {:else}
        <span class="grid size-7 place-items-center bg-accent text-on-accent">
          <Check class="size-[16px]" />
        </span>
      {/if}
    </span>
    <span class="text">
      {#if notice === "clipping"}
        <span class="title flex items-center gap-1.5">
          Press <kbd>{saveKey}</kbd> to clip
        </span>
      {:else if notice === "recording"}
        <span class="title flex items-center gap-1.5">
          Press <kbd>{recordKey}</kbd> to stop
        </span>
      {:else if notice === "blind"}
        <span class="title">Kadar can't clip this game</span>
      {:else}
        <span class="title">{notice === "saved" ? "Clip saved" : "Recording saved"}</span>
      {/if}
      {#if notice === "blind"}
        <span class="detail">Open Kadar to see why</span>
      {:else if game}
        <span class="detail">{game}</span>
      {/if}
    </span>
  </div>
</div>

<style>
  /* The overlay window is shaped to this box; see overlay.rs. */
  .notice {
    --ease: cubic-bezier(0.16, 1, 0.3, 1);
    position: relative;
    margin-top: 28px;
    width: 340px;
    height: 64px;
  }

  .layer {
    position: absolute;
    inset: 0;
    clip-path: inset(0 100% 0 0);
    transition: clip-path 420ms var(--ease);
  }

  .edge {
    width: 5px;
    background: var(--color-accent);
    clip-path: none;
    transform: translateX(-100%);
    transition: transform 240ms var(--ease);
  }

  .glow {
    background: color-mix(in oklab, var(--color-accent) 38%, transparent);
  }

  .panel {
    left: 5px;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 20px 0 16px;
    background: color-mix(in oklab, var(--color-panel) 94%, transparent);
    box-shadow: 0 14px 40px rgb(0 0 0 / 0.45);
  }

  .icon,
  .text {
    opacity: 0;
    transition:
      opacity 260ms ease,
      transform 420ms var(--ease);
  }

  .icon {
    transform: scale(0.6);
  }

  .text {
    display: flex;
    flex-direction: column;
    transform: translateX(-10px);
  }

  .title {
    font-size: 15px;
    font-weight: 600;
    color: var(--color-fg);
  }

  .detail {
    font-size: 12.5px;
    color: var(--color-muted);
  }

  kbd {
    background: var(--color-edge);
    padding: 0 6px;
    font: 600 13px var(--font-sans);
    box-shadow: inset 0 -2px 0 0 var(--color-panel);
  }

  [data-phase="in"] .edge {
    transform: none;
  }

  [data-phase="in"] .glow {
    clip-path: inset(0 0 0 0);
    transition-delay: 90ms;
  }

  [data-phase="in"] .panel {
    clip-path: inset(0 0 0 0);
    transition-delay: 170ms;
  }

  [data-phase="in"] .icon {
    opacity: 1;
    transform: none;
    transition-delay: 330ms;
  }

  [data-phase="in"] .text {
    opacity: 1;
    transform: none;
    transition-delay: 390ms;
  }

  [data-phase="out"] .text,
  [data-phase="out"] .icon {
    transition-duration: 160ms;
  }

  [data-phase="out"] .panel {
    transition-delay: 90ms;
  }

  [data-phase="out"] .glow {
    transition-delay: 170ms;
  }

  [data-phase="out"] .edge {
    transition-delay: 380ms;
  }
</style>
