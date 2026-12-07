import { commands, events, type Clip, type Edit } from "../../bindings";
import { navigation } from "../navigation.svelte";
import { report } from "../report.svelte";

class Library {
  clips = $state<Clip[]>([]);
  folder = $state("");

  constructor() {
    events.clipperSaved((clip) => this.insert(clip));
    events.libraryPruned((paths) => this.forget(paths));
    window.addEventListener("focus", () => this.load());
  }

  async load() {
    const library = await commands.libraryList();
    this.folder = library.folder;
    this.clips = library.clips;
    navigation.refresh(this.clips);
  }

  async rename(clip: Clip, name: string) {
    await report(async () => this.replace(clip, await commands.libraryRename({ path: clip.path, name })));
  }

  async remove(clip: Clip) {
    await report(async () => {
      await commands.libraryRemove({ path: clip.path });
      this.clips = this.clips.filter((other) => other.path !== clip.path);
      navigation.close(clip);
    });
  }

  async edit(clip: Clip, edit: Edit | null) {
    await report(async () => {
      await commands.librarySetEdit({ path: clip.path, edit });
      this.replace(clip, { ...clip, edit });
    });
  }

  private forget(paths: string[]) {
    const removed = new Set(paths);
    for (const clip of this.clips) if (removed.has(clip.path)) navigation.close(clip);
    this.clips = this.clips.filter((clip) => !removed.has(clip.path));
  }

  private insert(clip: Clip) {
    if (this.clips.some((other) => other.path === clip.path)) return;
    this.clips = [clip, ...this.clips];
  }

  private replace(clip: Clip, next: Clip) {
    this.clips = this.clips.map((other) => (other.path === clip.path ? next : other));
    navigation.replace(clip, next);
  }
}

export const library = new Library();
