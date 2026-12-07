<script lang="ts">
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import Button from "../chrome/Button.svelte";
  import EmptyState from "../chrome/EmptyState.svelte";

  const span = $derived.by(() => {
    const seconds = clipper.settings?.replaySeconds ?? 60;
    if (seconds === 60) return "the last minute";
    return seconds % 60 === 0 ? `the last ${seconds / 60} minutes` : `the last ${seconds} seconds`;
  });
  const waiting = $derived(!clipper.state.game);
  const title = $derived(clipper.saveBound ? "No clips yet" : `${clipper.saveKey} is taken`);
  const detail = $derived.by(() => {
    if (!clipper.saveBound) return `Another app already uses ${clipper.saveKey}`;
    return waiting
      ? `Press ${clipper.saveKey} in a game to save ${span}`
      : `Press ${clipper.saveKey} to save ${span}`;
  });
</script>

<EmptyState {title} {detail}>
  {#snippet art()}
    <svg viewBox="0 0 320 200" class="absolute inset-0 size-full" fill="none" aria-hidden="true">
      <defs>
        <radialGradient id="clips-glow" cx="50%" cy="45%" r="55%">
          <stop offset="0%" stop-color="var(--color-fg)" stop-opacity="0.07" />
          <stop offset="100%" stop-color="var(--color-fg)" stop-opacity="0" />
        </radialGradient>
        <linearGradient id="clips-sky" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="var(--color-chip)" />
          <stop offset="100%" stop-color="var(--color-raised)" />
        </linearGradient>
        <clipPath id="clips-screen">
          <rect x="52" y="22" width="216" height="118" rx="9" />
        </clipPath>
      </defs>
      <ellipse cx="160" cy="92" rx="160" ry="100" fill="url(#clips-glow)" />

      <rect x="44" y="14" width="232" height="134" rx="15" class="fill-raised stroke-edge" stroke-width="1.5" />
      <g clip-path="url(#clips-screen)">
        <rect x="52" y="22" width="216" height="118" fill="url(#clips-sky)" />
        <circle cx="222" cy="52" r="13" class="fill-edge" />
        <path d="M52 140 L104 86 L136 112 L182 66 L268 140 Z" class="fill-edge" opacity="0.7" />
        <path d="M52 140 L92 112 L130 128 L170 102 L214 124 L268 98 L268 140 Z" class="fill-chip" />
        <circle cx="160" cy="81" r="5" class="fill-fg" opacity="0.9" />
        <path d="M160 70v-6m0 34v-6m11-11h6m-34 0h6" class="stroke-fg" stroke-width="2" stroke-linecap="round" opacity="0.55" />
      </g>

      <rect x="56" y="168" width="208" height="8" rx="4" class="fill-chip" />
      <rect x="176" y="168" width="88" height="8" rx="4" class="fill-fg motion-safe:animate-pulse" />
      <path d="M264 160v24" class="stroke-fg" stroke-width="2.5" stroke-linecap="round" />
    </svg>
    <kbd
      class="absolute right-0 bottom-[30px] grid h-12 min-w-12 place-items-center rounded-[12px] border border-edge bg-frame px-3 font-sans text-[16px] font-semibold shadow-[0_10px_30px_rgb(0_0_0/0.55),inset_0_-3px_0_0_var(--color-panel)] {clipper.saveBound
        ? 'text-fg'
        : 'text-live'}"
    >
      {clipper.saveKey}
    </kbd>
  {/snippet}
  {#if !clipper.saveBound}
    <Button variant="primary" onclick={() => navigation.settings("hotkeys")}>Choose a key</Button>
  {/if}
</EmptyState>
