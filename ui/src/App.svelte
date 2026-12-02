<script lang="ts">
  import { appWindow } from "@lantharos/sabine";
  import Rail from "./components/rail/Rail.svelte";
  import Titlebar from "./components/titlebar/Titlebar.svelte";
  import Toast from "./components/chrome/Toast.svelte";
  import ClipsPage from "./components/pages/ClipsPage.svelte";
  import GamePage from "./components/pages/GamePage.svelte";
  import GamesPage from "./components/pages/GamesPage.svelte";
  import SettingsPage from "./components/pages/SettingsPage.svelte";
  import Player from "./components/player/Player.svelte";
  import { appearance } from "./lib/appearance.svelte";
  import { clipper } from "./lib/clipper.svelte";
  import { cloud } from "./lib/cloud.svelte";
  import { library } from "./lib/library.svelte";
  import { navigation } from "./lib/navigation.svelte";

  let root = $state<HTMLElement>();

  appWindow.revealWhen(Promise.all([library.load(), clipper.load(), appearance.ready]));
  void cloud.load();
</script>

<div bind:this={root} class="relative grid h-full grid-cols-[80px_minmax(0,1fr)] grid-rows-[68px_minmax(0,1fr)] overflow-hidden bg-frame">
  <Titlebar />
  <Rail />
  <main class="relative mr-3 mb-3 min-h-0 overflow-hidden rounded-[22px] bg-panel">
    {#if navigation.clip && root}
      {#key navigation.clip.path}
        <Player clip={navigation.clip} {root} />
      {/key}
    {:else if navigation.page.name === "clips"}
      <ClipsPage />
    {:else if navigation.page.name === "games"}
      <GamesPage />
    {:else if navigation.page.name === "game"}
      <GamePage id={navigation.page.id} />
    {:else}
      <SettingsPage />
    {/if}
  </main>
  <Toast />
</div>
