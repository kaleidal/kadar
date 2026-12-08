import type { Clip } from "../../bindings";
import { cloud } from "../cloud.svelte";
import { savedMix } from "../player/edit.svelte";
import { sharing } from "../player/sharing.svelte";
import { clipper } from "../recording/clipper.svelte";
import { library } from "./library.svelte";

const FRESH = 10 * 60_000;
const DATED = /^\d{4}-\d{2}-\d{2} \d{2}-\d{2}-\d{2}( \(\d+\))?$/;

function named(clip: Clip) {
  return !DATED.test(clip.name);
}

class Backups {
  private seen = new Map<string, { name: string; recording: boolean }>();
  private ready = false;
  private queue: Clip[] = [];
  private sending = false;

  watch() {
    $effect.root(() => {
      $effect(() => this.check(library.clips, cloud.account ? (clipper.settings?.backup ?? "off") : "off"));
    });
  }

  private check(clips: Clip[], mode: string) {
    if (!library.folder) return;
    const first = !this.ready;
    this.ready = true;
    for (const clip of clips) {
      const key = `${clip.recordedAt}:${clip.size}`;
      const before = this.seen.get(key);
      this.seen.set(key, { name: clip.name, recording: clip.recording });
      if (first || mode === "off" || clip.recording || clip.upload) continue;
      const saved = (!before || before.recording) && Date.now() - clip.recordedAt < FRESH;
      const renamed = before !== undefined && before.name !== clip.name;
      if ((mode === "every" && saved) || (mode === "named" && named(clip) && (saved || renamed))) this.add(clip);
    }
  }

  private add(clip: Clip) {
    if (this.queue.some((waiting) => waiting.path === clip.path)) return;
    this.queue.push(clip);
    void this.send();
  }

  private async send() {
    if (this.sending) return;
    this.sending = true;
    while (this.queue.length > 0) {
      const waiting = this.queue.shift()!;
      const clip = library.clips.find((other) => other.recordedAt === waiting.recordedAt && other.size === waiting.size) ?? waiting;
      if (clip.upload || clip.recording) continue;
      await sharing.share(clip, savedMix(clip), { quiet: true });
    }
    this.sending = false;
  }
}

export const backups = new Backups();
