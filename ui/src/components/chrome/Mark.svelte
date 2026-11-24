<script lang="ts">
  let { class: className = "" }: { class?: string } = $props();
</script>

<svg viewBox="0 0 512 512" class={className} aria-hidden="true">
  <g fill="none" stroke="var(--color-signal)" stroke-width="52" stroke-linecap="round" stroke-linejoin="round">
    <path d="M92 212v-62a40 40 0 0 1 40-40h62" />
    <path d="M318 110h62a40 40 0 0 1 40 40v62" />
    <path d="M420 300v62a40 40 0 0 1-40 40h-62" />
    <path d="M194 402h-62a40 40 0 0 1-40-40v-62" />
  </g>
  <circle cx="256" cy="256" r="46" fill="var(--color-bone)" />
</svg>
