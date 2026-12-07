/**
 * Moves an element to the end of the page body, outside the app's root. The
 * native video shows through a hole cut in that root, so only content outside
 * it, like fullscreen controls, can draw over the video.
 */
export function portal(node: HTMLElement) {
  document.body.appendChild(node);
  return {
    destroy() {
      node.remove();
    },
  };
}
