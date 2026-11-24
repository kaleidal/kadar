<script lang="ts">
  import { tick } from "svelte";

  let { name, onrename }: { name: string; onrename: (name: string) => void } = $props();

  let editing = $state(false);
  let draft = $state("");
  let input = $state<HTMLInputElement>();

  async function edit() {
    draft = name;
    editing = true;
    await tick();
    input?.select();
  }

  function commit() {
    if (!editing) return;
    editing = false;
    const next = draft.trim();
    if (next && next !== name) onrename(next);
  }
</script>

{#if editing}
  <input
    bind:this={input}
    bind:value={draft}
    class="min-w-0 flex-1 rounded-lg bg-ash px-2 py-0.5 font-display text-[21px] font-semibold tracking-[-0.01em] outline-none select-text"
    spellcheck="false"
    onblur={commit}
    onkeydown={(event) => {
      if (event.key === "Enter") commit();
      if (event.key === "Escape") editing = false;
      event.stopPropagation();
    }}
  />
{:else}
  <button
    type="button"
    class="min-w-0 truncate rounded-lg px-2 py-0.5 text-left font-display text-[21px] font-semibold tracking-[-0.01em] transition-colors hover:bg-ash"
    aria-label="Rename"
    onclick={edit}
  >
    {name}
  </button>
{/if}
