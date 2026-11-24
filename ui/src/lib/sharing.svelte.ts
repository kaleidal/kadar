import { clipboard } from "@lantharos/sabine";
import { commands, events, type Clip, type Trim } from "../bindings";
import { cloud } from "./cloud.svelte";
import { navigation } from "./navigation.svelte";
import { problem, report } from "./report.svelte";

const EXPORT_SHARE = 0.35;

export type ShareState = { progress: number; upload: string | null } | { url: string };

class Sharing {
  states = $state<Record<string, ShareState>>({});

  constructor() {
    events.libraryExportProgress(({ path, progress }) => {
      const state = this.states[path];
      if (state && "progress" in state && !state.upload) this.states[path] = { progress: progress * EXPORT_SHARE, upload: null };
    });
    events.cloudUpload(({ path, sent, total }) => {
      for (const [clip, state] of Object.entries(this.states)) {
        if ("upload" in state && state.upload === path) {
          this.states[clip] = { progress: EXPORT_SHARE + (sent / total) * (1 - EXPORT_SHARE), upload: path };
        }
      }
    });
  }

  async share(clip: Clip, trim: Trim, tracks: number[]) {
    if (!cloud.loaded) await cloud.load();
    if (!cloud.account) {
      problem.message = "Sign in to share clips";
      navigation.go({ name: "settings" });
      return;
    }
    this.states[clip.path] = { progress: 0, upload: null };
    const exported = await report(() =>
      commands.libraryExport({ path: clip.path, trim, tracks: tracks.map((index) => ({ index, volume: 1 })), quality: "balanced" }),
    );
    if (!exported) return void delete this.states[clip.path];
    this.states[clip.path] = { progress: EXPORT_SHARE, upload: exported.path };
    const share = await cloud.share(exported.path, clip.path);
    if (!share) return void delete this.states[clip.path];
    await clipboard.write({ "text/plain": share.url });
    this.states[clip.path] = { url: share.url };
  }

  dismiss(clip: Clip) {
    if (this.states[clip.path] && "url" in this.states[clip.path]) delete this.states[clip.path];
  }
}

export const sharing = new Sharing();
