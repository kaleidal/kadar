<script lang="ts">
  import type { Account } from "../../bindings";

  let { account, class: classes = "" }: { account: Account; class?: string } = $props();

  let broken = $state(false);

  const initials = $derived(
    account.name
      .split(/\s+/)
      .filter(Boolean)
      .slice(0, 2)
      .map((word) => word[0]?.toUpperCase())
      .join("") || "?",
  );

  $effect(() => {
    void account.image;
    broken = false;
  });
</script>

{#if account.image && !broken}
  <img src={account.image} alt="" class="rounded-full object-cover {classes}" draggable="false" onerror={() => (broken = true)} />
{:else}
  <span class="grid place-items-center rounded-full bg-edge font-semibold text-fg {classes}">{initials}</span>
{/if}
