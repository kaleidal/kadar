<script lang="ts">
  import Back from "~icons/solar/alt-arrow-left-linear";
  import Forward from "~icons/solar/alt-arrow-right-linear";
  import { navigation } from "../../lib/navigation.svelte";
  import Mark from "../chrome/Mark.svelte";
  import Status from "./Status.svelte";
  import Uploads from "./Uploads.svelte";
  import WindowControls from "./WindowControls.svelte";
</script>

<header class="drag relative col-span-2 flex items-center overflow-hidden pr-[var(--sabine-controls-right,0px)] pl-[var(--sabine-controls-left,0px)]">
  <div class="relative grid h-full w-[72px] shrink-0 place-items-center">
    <Mark class="size-7" />
  </div>
  <div class="relative flex min-w-0 flex-1 items-center gap-1.5">
    {#each [{ label: "Back", icon: Back, run: () => navigation.back(), enabled: navigation.canGoBack }, { label: "Forward", icon: Forward, run: () => navigation.forward(), enabled: navigation.canGoForward }] as step (step.label)}
      <button
        type="button"
        aria-label={step.label}
        class="no-drag grid size-9 place-items-center rounded-[10px] transition-colors disabled:opacity-35 text-fg enabled:hover:bg-fg/10"
        disabled={!step.enabled}
        onclick={step.run}
      >
        <step.icon class="size-[18px]" />
      </button>
    {/each}
    <div class="ml-3 min-w-0 flex-1">
      <Status />
    </div>
  </div>
  <Uploads />
  <WindowControls />
</header>
