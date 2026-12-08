type Leave = ((event: Event) => void) | null;

export function outside(node: HTMLElement, leave: Leave) {
  let current = leave;
  const pointer = (event: PointerEvent) => {
    if (current && !node.contains(event.target as Node)) current(event);
  };
  const key = (event: KeyboardEvent) => {
    if (!current || event.key !== "Escape") return;
    event.stopPropagation();
    current(event);
  };
  window.addEventListener("pointerdown", pointer, true);
  window.addEventListener("keydown", key, true);
  return {
    update(next: Leave) {
      current = next;
    },
    destroy() {
      window.removeEventListener("pointerdown", pointer, true);
      window.removeEventListener("keydown", key, true);
    },
  };
}
