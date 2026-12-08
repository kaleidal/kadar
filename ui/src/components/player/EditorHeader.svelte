<script lang="ts">
  import { title, untitled } from "../../lib/library/names";
  import type { Clip } from "../../bindings";
  import { navigation } from "../../lib/navigation.svelte";
  import type { Editor } from "../../lib/player/edit.svelte";
  import Button from "../chrome/Button.svelte";
  import WindowControls from "../titlebar/WindowControls.svelte";
  import ExportButton from "./ExportButton.svelte";

  let { clip, editor }: { clip: Clip; editor: Editor } = $props();
</script>

<header class="drag col-start-1 row-start-1 flex h-[60px] items-center gap-3 pr-[var(--sabine-controls-right,0px)] pl-[calc(var(--sabine-controls-left,0px)+12px)]">
  <div class="no-drag">
    <Button variant="ghost" onclick={() => navigation.back()}>
      <svg viewBox="0 0 12 12" class="-ml-1.5 size-3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 2.5L4 6l3.5 3.5" /></svg>
      Back
    </Button>
  </div>
  <span class="min-w-0 truncate text-[15px] font-semibold {untitled(clip) ? 'text-muted' : ''}">{title(clip)}</span>
  <div class="no-drag ml-auto flex items-center gap-2 pr-2">
    <ExportButton {clip} mix={editor.mix} />
    <Button variant="primary" disabled={!editor.dirty} onclick={() => editor.keep()}>
      {editor.dirty || !editor.edited ? "Save" : "Saved"}
    </Button>
  </div>
  <div class="flex h-full self-stretch"><WindowControls /></div>
</header>
