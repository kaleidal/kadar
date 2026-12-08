<script lang="ts">
  import User from "~icons/solar/user-circle-bold";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { size } from "../../lib/format";
  import Avatar from "../account/Avatar.svelte";
  import RailButton from "./RailButton.svelte";

  const RADIUS = 20;
  const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

  const account = $derived(cloud.account);
  const share = $derived(account ? Math.min(1, account.used / account.limits.storage) : 0);
  const label = $derived(account ? `${account.name} · ${size(account.used)} of ${size(account.limits.storage)}` : "Sign in…");
</script>

<RailButton {label} active={dialogs.open === "account"} onclick={() => dialogs.show("account")}>
  {#if account}
    <svg viewBox="0 0 44 44" class="absolute inset-0 -rotate-90" aria-hidden="true">
      <circle cx="22" cy="22" r={RADIUS} fill="none" class="stroke-chip" stroke-width="2.5" />
      <circle
        cx="22"
        cy="22"
        r={RADIUS}
        fill="none"
        class="transition-[stroke-dasharray] duration-500 ease-snap {share > 0.9 ? 'stroke-danger' : 'stroke-accent'}"
        stroke-width="2.5"
        stroke-linecap="round"
        stroke-dasharray="{share * CIRCUMFERENCE} {CIRCUMFERENCE}"
      />
    </svg>
    <Avatar {account} class="size-[30px] text-[12px]" />
  {:else}
    <User class="size-[22px]" />
  {/if}
</RailButton>
