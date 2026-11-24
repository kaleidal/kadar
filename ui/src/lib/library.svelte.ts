import { commands, events, type Clip, type Trim } from "../bindings";

class Library {
  clips = $state<Clip[]>([]);
  folder = $state("");
  recording = $state(false);
  open = $state<Clip | null>(null);
  error = $state<string | null>(null);

  constructor() {
    events.recorderState(({ running }) => (this.recording = running));
    events.recorderSaved((clip) => this.insert(clip));
    window.addEventListener("focus", () => this.load());
  }

  async load() {
    const [library, recorder] = await Promise.all([commands.libraryList(), commands.recorderState()]);
    this.folder = library.folder;
    this.clips = library.clips;
    this.recording = recorder.running;
    if (this.open) this.open = this.clips.find((clip) => clip.path === this.open?.path) ?? null;
  }

  async save() {
    await this.attempt(() => commands.recorderSave());
  }

  async start() {
    await this.attempt(() => commands.recorderStart());
  }

  async rename(clip: Clip, name: string) {
    await this.attempt(async () => {
      const renamed = await commands.libraryRename({ path: clip.path, name });
      this.replace(clip, renamed);
    });
  }

  async remove(clip: Clip) {
    await this.attempt(async () => {
      await commands.libraryRemove({ path: clip.path });
      this.clips = this.clips.filter((other) => other.path !== clip.path);
      if (this.open?.path === clip.path) this.open = null;
    });
  }

  async trim(clip: Clip, trim: Trim | null) {
    await this.attempt(async () => {
      await commands.librarySetTrim({ path: clip.path, trim });
      this.replace(clip, { ...clip, trim });
    });
  }

  private insert(clip: Clip) {
    if (this.clips.some((other) => other.path === clip.path)) return;
    this.clips = [clip, ...this.clips];
  }

  private replace(clip: Clip, next: Clip) {
    this.clips = this.clips.map((other) => (other.path === clip.path ? next : other));
    if (this.open?.path === clip.path) this.open = next;
  }

  private async attempt(action: () => Promise<unknown>) {
    try {
      this.error = null;
      await action();
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
    }
  }
}

export const library = new Library();
