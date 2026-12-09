import { commands, events, type Clip, type Edit } from "../../bindings";
import { navigation } from "../navigation.svelte";
import { report } from "../report.svelte";

class Library {
  local = $state<Clip[]>([]);
  remote = $state<Clip[]>([]);
  folder = $state("");
  readonly clips = $derived(merge(this.local, this.remote));

  constructor() {
    events.clipperSaved((clip) => this.insert(clip));
    events.libraryPruned((paths) => this.forget(paths));
    window.addEventListener("focus", () => {
      void this.load();
      void this.sync();
    });
  }

  async load() {
    const library = await commands.libraryList();
    this.folder = library.folder;
    this.local = library.clips;
    navigation.refresh(this.clips);
  }

  async sync() {
    this.remote = await commands.cloudClips().catch(() => this.remote);
    navigation.refresh(this.clips);
  }

  async rename(clip: Clip, name: string) {
    await report(async () =>
      this.replace(clip, clip.cloud ? await commands.cloudRename({ id: clip.upload!.id, title: name }) : await commands.libraryRename({ path: clip.path, name })),
    );
  }

  async remove(clip: Clip) {
    await report(async () => {
      if (clip.cloud) await commands.cloudRemove({ id: clip.upload!.id });
      else await commands.libraryRemove({ path: clip.path });
      navigation.close(clip);
      this.local = this.local.filter((other) => other.path !== clip.path);
      this.remote = this.remote.filter((other) => other.path !== clip.path);
    });
  }

  async offload(clips: Clip[]) {
    const gone = new Set<string>();
    for (const clip of clips) if ((await report(() => commands.libraryOffload({ path: clip.path }))) !== undefined) gone.add(clip.path);
    if (gone.size === 0) return;
    this.local = this.local.filter((clip) => !gone.has(clip.path));
    await this.sync();
  }

  async keep(clip: Clip) {
    await report(async () => {
      const kept = await commands.cloudKeep({ id: clip.upload!.id });
      navigation.replace(clip, kept);
      this.insert(kept);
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
    for (const clip of this.local) if (removed.has(clip.path)) navigation.close(clip);
    this.local = this.local.filter((clip) => !removed.has(clip.path));
  }

  private insert(clip: Clip) {
    if (this.local.some((other) => other.path === clip.path)) return;
    this.local = [clip, ...this.local];
  }

  private replace(clip: Clip, next: Clip) {
    const swap = (clips: Clip[]) => clips.map((other) => (other.path === clip.path ? next : other));
    if (clip.cloud) this.remote = swap(this.remote);
    else this.local = swap(this.local);
    navigation.replace(clip, next);
  }
}

function merge(local: Clip[], remote: Clip[]) {
  const uploads = new Set(local.flatMap((clip) => (clip.upload ? [clip.upload.id] : [])));
  const recorded = new Set(local.map((clip) => Math.floor(clip.recordedAt)));
  const elsewhere = new Map<number, Clip>();
  for (const clip of remote) {
    if (uploads.has(clip.upload!.id) || recorded.has(clip.recordedAt) || elsewhere.has(clip.recordedAt)) continue;
    elsewhere.set(clip.recordedAt, clip);
  }
  if (elsewhere.size === 0) return local;
  return [...local, ...elsewhere.values()].sort((first, second) => second.recordedAt - first.recordedAt);
}

export const library = new Library();
