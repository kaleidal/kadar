<script lang="ts">
  import Status from "./Status.svelte";
  import WindowControls from "./WindowControls.svelte";
</script>

<header class="drag flex h-[38px] shrink-0 items-center pl-[var(--sabine-controls-left,0px)]">
  <div class="ml-auto flex items-center gap-3">
    <Status />
    <WindowControls />
  </div>
</header>
