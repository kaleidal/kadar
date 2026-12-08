<script lang="ts">
  import User from "~icons/solar/user-circle-bold";
  import { cloud } from "../../lib/cloud.svelte";
  import { appearance } from "../../lib/appearance.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { size } from "../../lib/format";
  import Avatar from "../account/Avatar.svelte";
  import RailButton from "./RailButton.svelte";

  const CIRCLE = "M22 2a20 20 0 1 1 0 40a20 20 0 1 1 0-40";
  const SQUARE = "M22 2H42V42H2V2Z";

  const account = $derived(cloud.account);
  const share = $derived(account ? Math.min(1, account.used / account.limits.storage) : 0);
  const label = $derived(account ? `${account.name} · ${size(account.used)} of ${size(account.limits.storage)}` : "Sign in…");
</script>

<RailButton {label} active={dialogs.open === "account"} onclick={() => dialogs.show("account")}>
  {#if account}
    {@const outline = appearance.square ? SQUARE : CIRCLE}
    <svg viewBox="0 0 44 44" class="absolute inset-0" aria-hidden="true">
      <path d={outline} fill="none" class="stroke-chip" stroke-width="2.5" />
      <path
        d={outline}
        pathLength="100"
        fill="none"
        class="transition-[stroke-dasharray] duration-500 ease-snap {share > 0.9 ? 'stroke-danger' : 'stroke-accent'}"
        stroke-width="2.5"
        stroke-linecap={appearance.square ? "butt" : "round"}
        stroke-dasharray="{share * 100} 100"
      />
    </svg>
    <Avatar {account} class="size-[30px] text-[12px]" />
  {:else}
    <User class="size-[22px]" />
  {/if}
</RailButton>
