/**
 * Calls back when the pointer goes down outside the element or Escape is
 * pressed, for controls that stay open or armed until the user moves on.
 * Leaving with the mouse doesn't count: arming often changes the layout,
 * which can move the control out from under the pointer. Pass null while
 * the control is at rest, so Escape still reaches everything else.
 */
export function outside(node: HTMLElement, leave: (() => void) | null) {
  let current = leave;
  const pointer = (event: PointerEvent) => {
    if (current && !node.contains(event.target as Node)) current();
  };
  const key = (event: KeyboardEvent) => {
    if (!current || event.key !== "Escape") return;
    event.stopPropagation();
    current();
  };
  window.addEventListener("pointerdown", pointer, true);
  window.addEventListener("keydown", key, true);
  return {
    update(next: (() => void) | null) {
      current = next;
    },
    destroy() {
      window.removeEventListener("pointerdown", pointer, true);
      window.removeEventListener("keydown", key, true);
    },
  };
}
