<script lang="ts">
  import { appWindow } from "@lantharos/sabine";
  import Titlebar from "./components/chrome/Titlebar.svelte";
  import Toast from "./components/chrome/Toast.svelte";
  import Library from "./components/library/Library.svelte";
  import Player from "./components/player/Player.svelte";
  import { library } from "./lib/library.svelte";

  let root = $state<HTMLElement>();

  appWindow.revealWhen(library.load());
</script>

<div bind:this={root} class="relative flex h-full flex-col overflow-hidden bg-ink">
  <Titlebar />
  <main class="relative min-h-0 flex-1">
    {#if library.open && root}
      <Player clip={library.open} {root} />
    {:else}
      <Library />
    {/if}
  </main>
  <Toast />
</div>
