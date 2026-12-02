<script lang="ts">
  import { fileUrl } from "@lantharos/sabine";
  import { fade } from "svelte/transition";
  import Back from "~icons/solar/alt-arrow-left-linear";
  import Forward from "~icons/solar/alt-arrow-right-linear";
  import { clipper } from "../../lib/clipper.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import Mark from "../chrome/Mark.svelte";
  import Status from "./Status.svelte";
  import WindowControls from "./WindowControls.svelte";

  const hero = $derived(clipper.state.game?.hero ?? null);
</script>

<header class="drag relative col-span-2 flex items-center overflow-hidden pr-[var(--sabine-controls-right,0px)] pl-[var(--sabine-controls-left,0px)]">
  {#if hero}
    {#key hero}
      <div class="pointer-events-none absolute inset-0" transition:fade={{ duration: 400 }}>
        <img src={fileUrl(hero)} alt="" class="size-full object-cover object-[center_35%]" draggable="false" />
        <div class="absolute inset-0 bg-[linear-gradient(90deg,color-mix(in_oklab,var(--color-scrim)_92%,transparent)_0%,color-mix(in_oklab,var(--color-scrim)_55%,transparent)_45%,color-mix(in_oklab,var(--color-scrim)_80%,transparent)_100%)]"></div>
      </div>
    {/key}
  {/if}
  <div class="relative grid h-full w-20 shrink-0 place-items-center">
    <Mark class="size-[30px]" />
  </div>
  <div class="relative flex min-w-0 flex-1 items-center gap-1">
    {#each [{ label: "Back", icon: Back, run: () => navigation.back(), enabled: navigation.canGoBack }, { label: "Forward", icon: Forward, run: () => navigation.forward(), enabled: navigation.canGoForward }] as step (step.label)}
      <button
        type="button"
        aria-label={step.label}
        class="no-drag grid size-9 place-items-center rounded-xl transition-colors disabled:opacity-35 {hero ? 'text-white enabled:hover:bg-white/10' : 'text-fg enabled:hover:bg-fg/10'}"
        disabled={!step.enabled}
        onclick={step.run}
      >
        <step.icon class="size-5" />
      </button>
    {/each}
    <div class="ml-2 min-w-0 flex-1">
      <Status art={hero !== null} />
    </div>
  </div>
  <WindowControls art={hero !== null} />
</header>
