import { commands, events, type Clip, type ExportQuality, type Trim } from "../bindings";
import { report } from "./report.svelte";

export type ExportState = { progress: number } | { folder: string };

class Exports {
  states = $state<Record<string, ExportState>>({});

  constructor() {
    events.libraryExportProgress(({ path, progress }) => {
      if (this.states[path] && "progress" in this.states[path]) this.states[path] = { progress };
    });
  }

  async start(clip: Clip, trim: Trim, tracks: number[], quality: ExportQuality) {
    this.states[clip.path] = { progress: 0 };
    const exported = await report(() =>
      commands.libraryExport({
        path: clip.path,
        trim,
        tracks: tracks.map((index) => ({ index, volume: 1 })),
        quality,
      }),
    );
    if (exported) this.states[clip.path] = { folder: exported.folder };
    else delete this.states[clip.path];
  }

  async cancel(clip: Clip) {
    await report(() => commands.libraryCancelExport({ path: clip.path }));
  }

  dismiss(clip: Clip) {
    if (this.states[clip.path] && "folder" in this.states[clip.path]) delete this.states[clip.path];
  }
}

export const exports = new Exports();
