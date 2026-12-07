<script lang="ts">
  import Check from "~icons/solar/check-circle-bold";
  import Crown from "~icons/solar/crown-minimalistic-bold";
  import Link from "~icons/solar/link-round-bold";
  import { clipboard, shell } from "@lantharos/sabine";
  import { onDestroy } from "svelte";
  import { fade, fly } from "svelte/transition";
  import type { Clip } from "../../bindings";
  import { outside } from "../../lib/actions/outside";
  import { cloud } from "../../lib/cloud.svelte";
  import { dialogs } from "../../lib/dialogs.svelte";
  import type { Mix } from "../../lib/player/edit.svelte";
  import { lifetimes, liveUpload, sharing, type LifetimeChoice } from "../../lib/player/sharing.svelte";
  import Button from "../chrome/Button.svelte";

  let { clip, mix }: { clip: Clip; mix: Mix } = $props();

  const current = $derived(sharing.states[clip.path]);
  const upload = $derived(liveUpload(clip));
  const choices = $derived(cloud.account ? lifetimes(cloud.account) : []);
  const picked = $derived(cloud.account ? sharing.lifetimeFor(cloud.account) : null);
  let recent = $state<string | null>(null);
  /** The link just made or just copied, which the button offers to open. */
  const copied = $derived(current && "url" in current ? current.url : recent);
  let choosing = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => {
    clearTimeout(timer);
    sharing.dismiss(clip);
  });

  async function copy() {
    if (!upload) return;
    await clipboard.write({ "text/plain": upload.url });
    recent = upload.url;
    clearTimeout(timer);
    timer = setTimeout(() => (recent = null), 2500);
  }

  function pick(choice: LifetimeChoice) {
    choosing = false;
    if (choice.plus) return dialogs.show("plan");
    sharing.remember(choice.value);
    void sharing.share(clip, mix, { days: choice.value });
  }
</script>

{#if current && "progress" in current}
  <div class="flex h-9 items-center gap-2.5 rounded-[10px] bg-chip px-3" in:fade={{ duration: 150 }}>
    <span class="text-[12.5px] text-muted">Sharing</span>
    <div
      class="h-[5px] w-24 overflow-hidden rounded-full bg-edge"
      role="progressbar"
      aria-label="Sharing"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(current.progress * 100)}
    >
      <div class="h-full rounded-full bg-accent transition-[width] duration-150 ease-linear" style:width="{current.progress * 100}%"></div>
    </div>
  </div>
{:else if copied}
  <span class="flex" in:fade={{ duration: 150 }}>
    <Button external onclick={() => shell.openLink(copied)}>
      <Check class="size-[16px] text-accent" />
      Link copied
    </Button>
  </span>
{:else if upload}
  <!-- Already in the cloud: hand out the same link instead of uploading again. -->
  <Button variant="primary" onclick={copy}>
    <Link class="size-[16px]" />
    Copy link
  </Button>
{:else}
  <div class="relative" use:outside={choosing ? () => (choosing = false) : null}>
    {#if choosing}
      <div
        class="absolute right-0 bottom-full z-30 mb-2 w-52 overflow-hidden rounded-[14px] border border-edge/70 bg-frame p-1.5 shadow-[0_18px_48px_rgb(0_0_0/0.5)]"
        role="menu"
        aria-label="How long the link lasts"
        transition:fly={{ y: 6, duration: 140 }}
      >
        <p class="px-2.5 pt-1.5 pb-2 text-[11.5px] font-medium tracking-wide text-muted uppercase">Link lasts</p>
        {#each choices as choice (choice.value)}
          <button
            type="button"
            role="menuitem"
            class="flex h-9 w-full items-center gap-2 rounded-[10px] px-2.5 text-left text-[13.5px] transition-colors hover:bg-fg/8 {choice.plus
              ? 'text-muted'
              : 'text-fg'}"
            onclick={() => pick(choice)}
          >
            {choice.label}
            {#if choice.plus}
              <span class="ml-auto flex items-center gap-1 rounded-full bg-fg/8 px-2 py-0.5 text-[11px] font-medium text-fg">
                <Crown class="size-3" />Plus
              </span>
            {:else if choice.value === picked}
              <Check class="ml-auto size-[15px] text-accent" />
            {/if}
          </button>
        {/each}
      </div>
    {/if}
    <!-- Asks how long the link should last first, the way Export… asks for a quality. -->
    <Button variant="primary" onclick={() => (choosing = !choosing)}>
      <Link class="size-[16px]" />
      Share…
    </Button>
  </div>
{/if}
