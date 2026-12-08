<script lang="ts">
  import Clips from "~icons/solar/clapperboard-play-bold";
  import Games from "~icons/solar/gamepad-bold";
  import Settings from "~icons/solar/settings-bold";
  import { navigation, type Page } from "../../lib/navigation.svelte";
  import UpdateButton from "../updates/UpdateButton.svelte";
  import AccountButton from "./AccountButton.svelte";
  import RailButton from "./RailButton.svelte";

  const current = $derived(navigation.clip ? "clips" : navigation.page.name === "game" ? "games" : navigation.page.name);
  const go = (page: Page) => navigation.go(page);
</script>

<nav aria-label="Main" class="flex flex-col items-center gap-2 pt-1.5 pb-3">
  <RailButton label="Clips" active={current === "clips"} onclick={() => go({ name: "clips" })}>
    <Clips class="size-[22px]" />
  </RailButton>
  <RailButton label="Games" active={current === "games"} onclick={() => go({ name: "games" })}>
    <Games class="size-[22px]" />
  </RailButton>
  <div class="mt-auto flex flex-col items-center gap-2">
    <UpdateButton />
    <AccountButton />
    <RailButton label="Settings" active={current === "settings"} onclick={() => go({ name: "settings" })}>
      <Settings class="size-[22px]" />
    </RailButton>
  </div>
</nav>
