import { untrack } from "svelte";
import type { Backup, Clip } from "../../bindings";
import { cloud } from "../cloud.svelte";
import { savedMix } from "../player/edit.svelte";
import { navigation } from "../navigation.svelte";
import { liveUpload, sharing } from "../player/sharing.svelte";
import { clipper } from "../recording/clipper.svelte";
import { library } from "./library.svelte";
import { untitled } from "./names";

const FRESH = 10 * 60_000;
const LAST = "kadar.lastBackup";

function wanted(clip: Clip, mode: Backup) {
  return mode === "every" || (mode === "named" && !untitled(clip));
}

class Backups {
  readonly allowed = $derived(cloud.account?.limits.backup ?? false);
  readonly mode = $derived<Backup>(this.allowed ? (clipper.settings?.backup ?? "off") : "off");
  readonly covered = $derived(library.local.filter((clip) => !clip.recording && wanted(clip, this.mode)));
  readonly missing = $derived(this.covered.filter((clip) => !liveUpload(clip)));
  readonly offloading = $derived(this.mode !== "off" && (clipper.settings?.offload ?? false));
  readonly offloadable = $derived(
    this.offloading ? this.covered.filter((clip) => clip.upload?.expiresAt === null && clip.path !== navigation.clip?.path) : [],
  );

  queue = $state<Clip[]>([]);
  current = $state<Clip | null>(null);
  done = $state(0);
  total = $state(0);
  last = $state<number | null>(Number(localStorage.getItem(LAST)) || null);
  readonly progress = $derived.by(() => {
    const state = this.current && sharing.states[this.current.path];
    return state && "progress" in state ? state.progress : 0;
  });

  private seen = new Map<string, { name: string; recording: boolean }>();
  private ready = false;
  private freeing = false;

  watch() {
    $effect.root(() => {
      $effect(() => this.check(library.local, this.mode));
      $effect(() => void this.free(this.offloadable));
    });
  }

  now() {
    this.missing.forEach((clip) => this.add(clip));
  }

  stop() {
    this.total -= this.queue.length;
    this.queue = [];
  }

  private check(clips: Clip[], mode: Backup) {
    if (!library.folder) return;
    const first = !this.ready;
    this.ready = true;
    for (const clip of clips) {
      const key = `${clip.recordedAt}:${clip.size}`;
      const before = this.seen.get(key);
      this.seen.set(key, { name: clip.name, recording: clip.recording });
      if (first || clip.recording || liveUpload(clip) || !wanted(clip, mode)) continue;
      const saved = (!before || before.recording) && Date.now() - clip.recordedAt < FRESH;
      const renamed = before !== undefined && before.name !== clip.name;
      if (saved || (mode === "named" && renamed)) untrack(() => this.add(clip));
    }
  }

  private async free(clips: Clip[]) {
    if (this.freeing || clips.length === 0) return;
    this.freeing = true;
    await library.offload(clips);
    this.freeing = false;
  }

  private add(clip: Clip) {
    if (this.current?.path === clip.path || this.queue.some((waiting) => waiting.path === clip.path)) return;
    this.queue.push(clip);
    this.total += 1;
    void this.send();
  }

  private async send() {
    if (this.current) return;
    while (this.queue.length > 0) {
      const waiting = this.queue.shift()!;
      const clip = library.local.find((other) => other.recordedAt === waiting.recordedAt && other.size === waiting.size) ?? waiting;
      this.current = clip;
      if (!liveUpload(clip) && !clip.recording && (await sharing.share(clip, savedMix(clip), { quiet: true }))) {
        this.last = Date.now();
        localStorage.setItem(LAST, String(this.last));
      }
      this.done += 1;
    }
    this.current = null;
    this.done = 0;
    this.total = 0;
  }
}

export const backups = new Backups();
