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
  <h2 class="font-display text-[21px] font-semibold tracking-[-0.01em]">Account</h2>
  {#if account}
    <Row label={account.name} hint={account.email}>
      <button
        type="button"
        class="rounded-full bg-ash px-3.5 py-1.5 text-[13px] font-medium transition-colors hover:bg-smoke disabled:opacity-60"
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
          class="rounded-full bg-signal px-3.5 py-1.5 text-[13px] font-semibold text-ink transition-colors hover:bg-ember disabled:opacity-60"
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
