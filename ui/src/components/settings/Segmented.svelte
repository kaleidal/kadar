<script lang="ts" generics="T extends string | number">
  let {
    value,
    options,
    label,
    disabled = false,
    onchange,
  }: { value: T; options: { value: T; label: string }[]; label: string; disabled?: boolean; onchange: (value: T) => void } = $props();
</script>

<div class="flex rounded-[10px] bg-panel p-[3px] {disabled ? 'pointer-events-none opacity-45' : ''}" role="radiogroup" aria-label={label} aria-disabled={disabled}>
  {#each options as option (option.value)}
    <button
      type="button"
      role="radio"
      aria-checked={option.value === value}
      {disabled}
      class="rounded-[8px] px-3.5 py-1.5 text-[13.5px] font-medium transition-colors duration-200 {option.value === value
        ? 'bg-edge text-fg'
        : 'text-muted hover:text-fg'}"
      onclick={() => onchange(option.value)}
    >
      {option.label}
    </button>
  {/each}
</div>
