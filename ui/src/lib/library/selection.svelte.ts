import { SvelteSet } from "svelte/reactivity";
import type { Clip } from "../../bindings";
import { library } from "./library.svelte";

class Selection {
  readonly paths = new SvelteSet<string>();
  readonly clips = $derived(library.clips.filter((clip) => this.paths.has(clip.path)));
  readonly active = $derived(this.clips.length > 0);

  has(clip: Clip) {
    return this.paths.has(clip.path);
  }

  toggle(clip: Clip) {
    if (this.paths.has(clip.path)) this.paths.delete(clip.path);
    else this.paths.add(clip.path);
  }

  clear() {
    this.paths.clear();
  }

  async remove() {
    const clips = this.clips;
    this.clear();
    for (const clip of clips) await library.remove(clip);
  }
}

export const selection = new Selection();
