<script lang="ts">
  let {
    value = $bindable(),
    placeholder,
    type = "text",
    autocomplete,
  }: { value: string; placeholder: string; type?: "text" | "email" | "password"; autocomplete?: AutoFill } = $props();
</script>

<input
  bind:value
  {type}
  {placeholder}
  {autocomplete}
  aria-label={placeholder}
  spellcheck="false"
  class="h-10 w-full rounded-[10px] border border-edge/70 bg-panel px-3.5 text-[14px] transition-colors outline-none select-text placeholder:text-muted focus:border-fg/35"
/>
