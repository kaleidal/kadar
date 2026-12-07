<script lang="ts">
  import User from "~icons/solar/user-circle-bold";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import { size } from "../../lib/format";
  import Avatar from "../account/Avatar.svelte";

  const RADIUS = 20;
  const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

  const account = $derived(cloud.account);
  const share = $derived(account ? Math.min(1, account.used / account.limits.storage) : 0);
  const label = $derived(account ? `${account.name} · ${size(account.used)} of ${size(account.limits.storage)}` : "Sign in…");
</script>

<button
  type="button"
  aria-label={account ? "Account" : "Sign in"}
  class="group relative grid size-[46px] place-items-center rounded-xl transition-colors duration-200 {dialogs.open === 'account'
    ? 'bg-chip text-fg'
    : 'text-muted hover:bg-raised hover:text-fg'}"
  onclick={() => dialogs.show("account")}
>
  {#if account}
    <svg viewBox="0 0 44 44" class="absolute inset-0 -rotate-90" aria-hidden="true">
      <circle cx="22" cy="22" r={RADIUS} fill="none" class="stroke-chip" stroke-width="2.5" />
      <circle
        cx="22"
        cy="22"
        r={RADIUS}
        fill="none"
        class="transition-[stroke-dasharray] duration-500 ease-snap {share > 0.9 ? 'stroke-live' : 'stroke-accent'}"
        stroke-width="2.5"
        stroke-linecap="round"
        stroke-dasharray="{share * CIRCUMFERENCE} {CIRCUMFERENCE}"
      />
    </svg>
    <Avatar {account} class="size-[30px] text-[12px]" />
  {:else}
    <User class="size-[22px]" />
  {/if}
  <span
    class="pointer-events-none absolute left-[calc(100%+10px)] z-20 -translate-x-1 rounded-lg bg-edge px-2.5 py-1.5 text-[13px] font-medium whitespace-nowrap text-fg opacity-0 shadow-xl shadow-black/40 transition-all duration-200 ease-snap group-hover:translate-x-0 group-hover:opacity-100"
  >
    {label}
  </span>
</button>
