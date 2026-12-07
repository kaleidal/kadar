<script lang="ts">
  let {
    value,
    label,
    width = "w-16",
    onchange,
    ondone,
  }: { value: number; label: string; width?: string; onchange: (value: number) => void; ondone: () => void } = $props();

  let bar = $state<HTMLElement>();
  let dragging = $state(false);

  function set(event: PointerEvent) {
    const box = bar!.getBoundingClientRect();
    onchange(Math.round(Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) * 100) / 100);
  }

  function key(event: KeyboardEvent) {
    const step = event.key === "ArrowRight" ? 0.05 : event.key === "ArrowLeft" ? -0.05 : 0;
    if (!step) return;
    event.preventDefault();
    event.stopPropagation();
    onchange(Math.round(Math.min(1, Math.max(0, value + step)) * 100) / 100);
    ondone();
  }
</script>

<div
  bind:this={bar}
  class="group relative h-5 {width} touch-none"
  role="slider"
  tabindex="0"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={Math.round(value * 100)}
  onpointerdown={(event) => {
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    dragging = true;
    set(event);
  }}
  onpointermove={(event) => dragging && set(event)}
  onpointerup={() => {
    dragging = false;
    ondone();
  }}
  onkeydown={key}
>
  <div class="absolute inset-x-0 top-1/2 h-1 -translate-y-1/2 rounded-full bg-edge"></div>
  <div class="absolute top-1/2 left-0 h-1 -translate-y-1/2 rounded-full bg-fg/70" style:width="{value * 100}%"></div>
  <div
    class="absolute top-1/2 size-2.5 -translate-1/2 rounded-full bg-fg transition-transform duration-150 ease-snap group-hover:scale-125 {dragging
      ? 'scale-125'
      : ''}"
    style:left="{value * 100}%"
  ></div>
</div>
