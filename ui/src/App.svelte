<script lang="ts">
  import { appWindow } from "@lantharos/sabine";
  import { fade } from "svelte/transition";
  import Rail from "./components/rail/Rail.svelte";
  import Titlebar from "./components/titlebar/Titlebar.svelte";
  import AccountDialog from "./components/account/AccountDialog.svelte";
  import PlanDialog from "./components/account/PlanDialog.svelte";
  import BackupDialog from "./components/settings/BackupDialog.svelte";
  import MedalDialog from "./components/settings/MedalDialog.svelte";
  import UnsavedDialog from "./components/player/UnsavedDialog.svelte";
  import UpdateDialog from "./components/updates/UpdateDialog.svelte";
  import BlindDialog from "./components/games/BlindDialog.svelte";
  import Toast from "./components/chrome/Toast.svelte";
  import ClipsPage from "./components/pages/ClipsPage.svelte";
  import GamePage from "./components/pages/GamePage.svelte";
  import GamesPage from "./components/pages/GamesPage.svelte";
  import SettingsPage from "./components/pages/SettingsPage.svelte";
  import Player from "./components/player/Player.svelte";
  import { appearance } from "./lib/appearance.svelte";
  import { clipper } from "./lib/recording/clipper.svelte";
  import { cloud } from "./lib/cloud.svelte";
  import { dialogs } from "./lib/dialogs.svelte";
  import { backups } from "./lib/library/backup.svelte";
  import { library } from "./lib/library/library.svelte";
  import { navigation } from "./lib/navigation.svelte";
  import { updates } from "./lib/updates.svelte";
  import type { Clip } from "./bindings";

  let root = $state<HTMLElement>();
  let shown = $state<{ clip: Clip; view: number } | null>(null);

  $effect.pre(() => {
    if (navigation.clip) shown = { clip: navigation.clip, view: navigation.view };
  });

  const signedIn = $derived(cloud.account?.email);
  $effect(() => {
    void signedIn;
    if (cloud.loaded) void library.sync();
  });

  appWindow.revealWhen(Promise.all([library.load(), clipper.load(), appearance.ready]));
  void cloud.load();
  backups.watch();
  void updates.watch();
</script>

<div bind:this={root} class="relative grid h-full grid-cols-[72px_minmax(0,1fr)] grid-rows-[60px_minmax(0,1fr)] overflow-hidden bg-frame">
  <Titlebar />
  <Rail />
  <main class="relative mr-2 mb-2 min-h-0 overflow-hidden rounded-[16px] bg-panel">
    {#if navigation.page.name === "clips"}
      <ClipsPage />
    {:else if navigation.page.name === "games"}
      <GamesPage />
    {:else if navigation.page.name === "game"}
      <GamePage id={navigation.page.id} />
    {:else}
      <SettingsPage />
    {/if}
  </main>
  {#if navigation.clip && shown && root}
    <div
      class="absolute z-40 flex overflow-hidden {navigation.editing || navigation.fullscreen ? 'inset-0' : 'top-[60px] right-2 bottom-2 left-[72px] rounded-[16px]'}"
      transition:fade={{ duration: 160 }}
    >
      {#key shown.view}
        <Player clip={shown.clip} {root} />
      {/key}
    </div>
  {/if}
  {#if dialogs.open === "account"}<AccountDialog />{/if}
  {#if dialogs.open === "plan"}<PlanDialog />{/if}
  {#if dialogs.open === "medal"}<MedalDialog />{/if}
  {#if dialogs.open === "backup"}<BackupDialog />{/if}
  {#if dialogs.open === "update"}<UpdateDialog />{/if}
  {#if dialogs.open === "blind"}<BlindDialog />{/if}
  {#if navigation.pending}<UnsavedDialog />{/if}
  <Toast />
</div>
