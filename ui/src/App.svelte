<script lang="ts">
  import { appWindow } from "@lantharos/sabine";
  import Rail from "./components/chrome/Rail.svelte";
  import Titlebar from "./components/chrome/Titlebar.svelte";
  import Toast from "./components/chrome/Toast.svelte";
  import ClipsPage from "./components/pages/ClipsPage.svelte";
  import GamePage from "./components/pages/GamePage.svelte";
  import GamesPage from "./components/pages/GamesPage.svelte";
  import SettingsPage from "./components/pages/SettingsPage.svelte";
  import Player from "./components/player/Player.svelte";
  import { clipper } from "./lib/clipper.svelte";
  import { library } from "./lib/library.svelte";
  import { navigation } from "./lib/navigation.svelte";

  let root = $state<HTMLElement>();

  appWindow.revealWhen(Promise.all([library.load(), clipper.load()]));
</script>

<div bind:this={root} class="relative flex h-full overflow-hidden bg-ink">
  <Rail />
  <div class="flex min-w-0 flex-1 flex-col">
    <Titlebar />
    <main class="relative min-h-0 flex-1">
      {#if navigation.clip && root}
        <Player clip={navigation.clip} {root} />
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
  </div>
  <Toast />
</div>
