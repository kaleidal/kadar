<script lang="ts" generics="T extends string | number">
  let {
    value,
    options,
    label,
    onchange,
  }: { value: T; options: { value: T; label: string }[]; label: string; onchange: (value: T) => void } = $props();
</script>

<div class="flex rounded-full bg-coal p-[3px]" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <button
      type="button"
      role="radio"
      aria-checked={option.value === value}
      class="rounded-full px-3.5 py-1.5 text-[13px] font-medium transition-colors duration-200 {option.value === value
        ? 'bg-smoke text-bone'
        : 'text-dust hover:text-bone'}"
      onclick={() => onchange(option.value)}
    >
      {option.label}
    </button>
  {/each}
</div>
