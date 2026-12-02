<script lang="ts">
  import { onMount } from "svelte";
  import { cloud } from "../../lib/cloud.svelte";
  import Row from "../settings/Row.svelte";
  import Quota from "./Quota.svelte";
  import SignIn from "./SignIn.svelte";

  const account = $derived(cloud.account);

  onMount(() => {
    cloud.load();
    const refresh = () => cloud.account && cloud.load();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  });
</script>

<section class="mt-8 max-w-[720px]">
  <h2 class="text-[21px] font-bold tracking-[-0.01em]">Account</h2>
  {#if account}
    <Row label={account.name} hint={account.email}>
      <button
        type="button"
        class="rounded-full bg-chip px-3.5 py-1.5 text-[13px] font-medium transition-colors hover:bg-edge disabled:opacity-60"
        disabled={cloud.busy}
        onclick={() => cloud.signOut()}
      >
        Sign out
      </button>
    </Row>
    <Row
      label={account.plan === "paid" ? "Plus" : "Free"}
      hint={account.limits.days ? `Links last ${account.limits.days} days` : "Links never expire"}
    >
      {#if account.plan === "free"}
        <button
          type="button"
          class="rounded-full bg-accent px-3.5 py-1.5 text-[13px] font-semibold text-on-accent transition-colors hover:bg-accent/85 disabled:opacity-60"
          disabled={cloud.busy}
          onclick={() => cloud.upgrade()}
        >
          Upgrade
        </button>
      {/if}
    </Row>
    <Row label="Storage">
      <Quota used={account.used} limit={account.limits.storage} />
    </Row>
  {:else if cloud.loaded && !cloud.reachable}
    <Row label="Share clips" hint="Kadar can't reach its servers right now" />
  {:else if cloud.loaded}
    <Row label="Share clips" hint="Sign in to get a link for any clip" />
    <SignIn />
  {/if}
</section>
