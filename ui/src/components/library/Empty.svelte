<script lang="ts">
  import { clipper } from "../../lib/recording/clipper.svelte";
  import { navigation } from "../../lib/navigation.svelte";
  import Button from "../chrome/Button.svelte";
  import EmptyState from "../chrome/EmptyState.svelte";

  const BARS = 42;
  const HEIGHT = 36;
  const LOUDNESS = [
    (at: number) => 0.3 + 0.7 * Math.abs(Math.sin(at * 0.45) * Math.cos(at * 0.13)),
    (at: number) => (at % 17 < 9 ? 0.35 + 0.6 * Math.abs(Math.sin(at * 1.7)) : 0.06),
    (at: number) => (at > 22 && at < 31 ? 0.3 + 0.6 * Math.abs(Math.sin(at * 2.3)) : 0.06),
  ];
  const LANES = LOUDNESS.map((loud) =>
    Array.from({ length: BARS }, (_, at) => {
      const height = Math.max(2, Math.round(loud(at) * HEIGHT));
      return `M${at * 6} ${(HEIGHT - height) / 2}h3v${height}h-3z`;
    }).join(""),
  );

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
      {#each LANES as lane, row (row)}
        <path d={lane} transform="translate(16 {30 + row * 50})" class={row === 0 ? "fill-muted" : "fill-edge"} />
      {/each}
      <path d="M276 22v156" class="stroke-live" stroke-width="2" stroke-linecap="round" />
      <circle cx="276" cy="20" r="4" class="fill-live motion-safe:animate-pulse" />
    </svg>
    <kbd
      class="absolute right-[-8px] bottom-[-6px] grid h-12 min-w-12 place-items-center rounded-[12px] border border-edge bg-frame px-3 font-sans text-[16px] font-semibold shadow-[0_10px_30px_rgb(0_0_0/0.55),inset_0_-3px_0_0_var(--color-panel)] {clipper.saveBound
        ? 'text-fg'
        : 'text-danger'}"
    >
      {clipper.saveKey}
    </kbd>
  {/snippet}
  {#if !clipper.saveBound}
    <Button variant="primary" onclick={() => navigation.settings("hotkeys")}>Choose a key</Button>
  {/if}
</EmptyState>
