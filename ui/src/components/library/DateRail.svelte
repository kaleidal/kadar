<script lang="ts">
  import { fade } from "svelte/transition";

  /**
   * A timeline down the side of a scrolling list of dated sections, in place of
   * its scrollbar, like Google Photos: years and months where they fall, the
   * month under the pointer, and click or drag to jump there.
   */
  let { scroller, version }: { scroller: HTMLElement | undefined; version: unknown } = $props();

  type Mark = { top: number; at: number; label: string };

  /** Space above the first mark and below the last, so labels don't touch the edges. */
  const PAD = 18;
  const MONTH = new Intl.DateTimeFormat(undefined, { month: "short", year: "numeric" });

  let rail = $state<HTMLElement>();
  let height = $state(0);
  let marks = $state<Mark[]>([]);
  let scrollTop = $state(0);
  let range = $state(0);
  let hover = $state<number | null>(null);
  let dragging = $state(false);
  let scrolling = $state(false);
  let idle: ReturnType<typeof setTimeout> | undefined;

  const span = $derived(Math.max(1, height - PAD * 2));

  function measure() {
    if (!scroller) return;
    const box = scroller.getBoundingClientRect();
    const padding = parseFloat(getComputedStyle(scroller).paddingTop) || 0;
    range = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
    scrollTop = scroller.scrollTop;
    marks = [...scroller.querySelectorAll<HTMLElement>("section[data-at]")].map((section) => {
      const at = Number(section.dataset.at);
      const label = section.dataset.label === "This week" ? "This week" : MONTH.format(at);
      return { top: section.getBoundingClientRect().top - box.top + scroller!.scrollTop - padding, at, label };
    });
  }

  $effect(() => {
    if (!scroller) return;
    void version;
    const target = scroller;
    const sized = new ResizeObserver(measure);
    sized.observe(target);
    if (target.firstElementChild) sized.observe(target.firstElementChild);
    const scrolled = () => {
      scrollTop = target.scrollTop;
      scrolling = true;
      clearTimeout(idle);
      idle = setTimeout(() => (scrolling = false), 900);
    };
    target.addEventListener("scroll", scrolled, { passive: true });
    requestAnimationFrame(measure);
    return () => {
      sized.disconnect();
      target.removeEventListener("scroll", scrolled);
    };
  });

  /** Where on the rail a scroll position sits. */
  const place = (top: number) => PAD + (range > 0 ? Math.min(1, Math.max(0, top / range)) : 0) * span;
  /** The scroll position a point on the rail stands for. */
  const scrollFor = (y: number) => Math.min(1, Math.max(0, (y - PAD) / span)) * range;
  /** The section showing at a scroll position. */
  function markAt(top: number) {
    let found = marks[0];
    for (const mark of marks) if (mark.top <= top + 48) found = mark;
    return found;
  }

  // A label for the first section of each year, and a dot for every other
  // section, leaving out any that would crowd one already placed.
  const ticks = $derived.by(() => {
    const years: { y: number; year: number }[] = [];
    const dots: number[] = [];
    let year: number | undefined;
    for (const mark of marks) {
      const y = place(mark.top);
      const markYear = new Date(mark.at).getFullYear();
      if (markYear !== year) {
        year = markYear;
        if (!years.length || y - years[years.length - 1].y >= 20) years.push({ y, year: markYear });
        continue;
      }
      const crowded = years.some((label) => Math.abs(label.y - y) < 12) || (dots.length > 0 && y - dots[dots.length - 1] < 7);
      if (!crowded) dots.push(y);
    }
    return { years, dots };
  });

  const current = $derived(marks.length ? markAt(scrollTop) : undefined);
  // The rail grows while the pointer is on it, so it's easier to aim along.
  const open = $derived(hover !== null || dragging);
  const hovered = $derived(hover !== null && marks.length ? markAt(scrollFor(hover)) : undefined);

  function pointer(event: PointerEvent) {
    const y = event.clientY - rail!.getBoundingClientRect().top;
    hover = y;
    if (dragging) scroller?.scrollTo({ top: scrollFor(y) });
  }

  function down(event: PointerEvent) {
    if (event.button !== 0) return;
    rail!.setPointerCapture(event.pointerId);
    dragging = true;
    pointer(event);
  }
</script>

{#if range > 0 && marks.length > 0}
  <div
    bind:this={rail}
    bind:clientHeight={height}
    class="absolute inset-y-0 right-0 z-10 w-[72px] cursor-ns-resize touch-none select-none"
    role="scrollbar"
    aria-controls={scroller?.id}
    aria-orientation="vertical"
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round((scrollTop / range) * 100)}
    aria-label="Jump to a date"
    tabindex="-1"
    onpointerdown={down}
    onpointermove={pointer}
    onpointerup={() => (dragging = false)}
    onpointercancel={() => (dragging = false)}
    onpointerleave={() => !dragging && (hover = null)}
    onwheel={(event) => scroller?.scrollBy({ top: event.deltaY })}
  >
    {#each ticks.years as label (label.year)}
      <span
        class="absolute right-3 flex -translate-y-1/2 items-center gap-1.5 font-semibold tabular-nums transition-all duration-150 ease-snap {open
          ? 'text-[13.5px] text-fg'
          : 'text-[11.5px] text-fg/75'}"
        style:top="{label.y}px"
      >
        {label.year}
        <span class="rounded-full bg-fg/60 transition-all duration-150 {open ? 'size-[5px]' : 'size-[3px]'}"></span>
      </span>
    {/each}
    {#each ticks.dots as y, index (index)}
      <span
        class="absolute -translate-y-1/2 rounded-full transition-all duration-150 {open ? 'right-3 size-[5px] bg-fg/45' : 'right-3 size-[3px] bg-fg/30'}"
        style:top="{y}px"
      ></span>
    {/each}

    <!-- Where the list is now: a sliver always, and the month while it moves. -->
    <span
      class="absolute right-0 h-5 w-[3px] -translate-y-1/2 rounded-l-full bg-accent transition-opacity duration-200 {scrolling || dragging
        ? 'opacity-0'
        : 'opacity-100'}"
      style:top="{place(scrollTop)}px"
    ></span>
    {#if current && (scrolling || dragging)}
      <span
        class="pointer-events-none absolute right-0 flex -translate-y-1/2 items-center gap-2 rounded-l-full border border-r-0 border-edge/70 bg-raised py-1.5 pr-2.5 pl-3.5 text-[13.5px] font-semibold whitespace-nowrap shadow-[0_8px_24px_rgb(0_0_0/0.45)]"
        style:top="{place(scrollTop)}px"
        transition:fade={{ duration: 120 }}
      >
        {current.label}
        <span class="size-1.5 rounded-full bg-accent"></span>
      </span>
    {/if}

    {#if hovered && hover !== null && !dragging}
      <span
        class="pointer-events-none absolute right-3 -translate-y-1/2 rounded-full border border-edge/70 bg-raised px-3 py-1.5 text-[13.5px] font-semibold whitespace-nowrap shadow-[0_8px_24px_rgb(0_0_0/0.45)]"
        style:top="{Math.min(Math.max(hover, PAD), height - PAD)}px"
      >
        {hovered.label}
      </span>
    {/if}
  </div>
{/if}
