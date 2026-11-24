<script lang="ts">
  import { Clapperboard, Gamepad2, Settings2 } from "@lucide/svelte";
  import { navigation, type Page } from "../../lib/navigation.svelte";
  import Mark from "./Mark.svelte";
  import RailButton from "./RailButton.svelte";

  const current = $derived(navigation.page.name === "game" ? "games" : navigation.page.name);
  const go = (page: Page) => navigation.go(page);
</script>

<nav class="flex w-[68px] shrink-0 flex-col items-center gap-1.5 pb-4">
  <div class="grid h-[38px] place-items-center">
    <Mark class="size-[20px]" />
  </div>
  <div class="mt-3 flex flex-col gap-1.5">
    <RailButton label="Clips" active={current === "clips"} onclick={() => go({ name: "clips" })}>
      <Clapperboard class="size-[20px]" strokeWidth={1.7} />
    </RailButton>
    <RailButton label="Games" active={current === "games"} onclick={() => go({ name: "games" })}>
      <Gamepad2 class="size-[20px]" strokeWidth={1.7} />
    </RailButton>
  </div>
  <div class="mt-auto">
    <RailButton label="Settings" active={current === "settings"} onclick={() => go({ name: "settings" })}>
      <Settings2 class="size-[20px]" strokeWidth={1.7} />
    </RailButton>
  </div>
</nav>
