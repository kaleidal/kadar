<script lang="ts">
  import Clips from "~icons/solar/clapperboard-play-bold";
  import Games from "~icons/solar/gamepad-bold";
  import Settings from "~icons/solar/settings-bold";
  import { cloud } from "../../lib/cloud.svelte";
  import { navigation, type Page } from "../../lib/navigation.svelte";
  import RailButton from "./RailButton.svelte";
  import StorageRing from "./StorageRing.svelte";

  const current = $derived(navigation.clip ? "clips" : navigation.page.name === "game" ? "games" : navigation.page.name);
  const go = (page: Page) => navigation.go(page);
</script>

<nav aria-label="Main" class="flex flex-col items-center gap-2.5 pt-3 pb-4">
  <RailButton label="Clips" active={current === "clips"} onclick={() => go({ name: "clips" })}>
    <Clips class="size-6" />
  </RailButton>
  <RailButton label="Games" active={current === "games"} onclick={() => go({ name: "games" })}>
    <Games class="size-6" />
  </RailButton>
  <div class="mt-auto flex flex-col items-center gap-2.5">
    {#if cloud.account}
      <StorageRing used={cloud.account.used} limit={cloud.account.limits.storage} onclick={() => go({ name: "settings" })} />
    {/if}
    <RailButton label="Settings" active={current === "settings"} onclick={() => go({ name: "settings" })}>
      <Settings class="size-6" />
    </RailButton>
  </div>
</nav>
