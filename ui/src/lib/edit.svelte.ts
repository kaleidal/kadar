import type { Clip, Edit, Span, TrackMix } from "../bindings";
import { library } from "./library.svelte";

const SHORTEST = 0.25;
const HISTORY = 100;

type Snapshot = { segments: Span[]; volumes: number[] };

export type Mix = { segments: Span[]; tracks: TrackMix[] };

export class Editor {
  private clip: Clip;
  private duration = $state(0);
  segments = $state<Span[]>([]);
  volumes = $state<number[]>([]);
  selected = $state<number | null>(null);
  past = $state<Snapshot[]>([]);
  future = $state<Snapshot[]>([]);

  readonly starts = $derived(
    this.segments.reduce<number[]>((starts, segment, index) => {
      starts.push(index === 0 ? 0 : starts[index - 1] + this.segments[index - 1].end - this.segments[index - 1].start);
      return starts;
    }, []),
  );
  readonly mix: Mix = $derived({
    segments: this.segments.map((segment) => ({ ...segment })),
    tracks: this.volumes.flatMap((volume, index) => (volume > 0 ? [{ index, volume }] : [])),
  });
  readonly length = $derived(this.segments.reduce((total, segment) => total + segment.end - segment.start, 0));
  readonly edited = $derived(
    this.segments.length !== 1 ||
      this.segments[0].start > 0.05 ||
      this.segments[0].end < this.duration - 0.05 ||
      this.volumes.some((volume) => volume !== 1),
  );

  private grabbed: Snapshot | null = null;

  constructor(clip: Clip, duration: number) {
    this.clip = clip;
    this.duration = duration;
    const saved = clip.edit;
    this.segments = saved?.segments.length ? saved.segments.map((segment) => ({ ...segment })) : [{ start: 0, end: duration }];
    this.volumes = clip.audioTracks.map((_, index) => saved?.volumes[index] ?? 1);
  }

  resize(duration: number) {
    if (Math.abs(duration - this.duration) < 0.01) return;
    this.duration = duration;
    if (!this.clip.edit) this.segments = [{ start: 0, end: duration }];
  }

  segmentAt(time: number): number {
    let index = 0;
    while (index < this.starts.length - 1 && this.starts[index + 1] <= time) index++;
    return index;
  }

  toSource(time: number): number {
    const index = this.segmentAt(time);
    const segment = this.segments[index];
    return Math.min(segment.end, segment.start + time - this.starts[index]);
  }

  toEdited(source: number): number | null {
    const index = this.segments.findIndex((segment) => source >= segment.start - 0.001 && source < segment.end);
    return index < 0 ? null : this.starts[index] + source - this.segments[index].start;
  }

  nextStart(source: number): number | null {
    return this.segments.find((segment) => segment.start > source)?.start ?? null;
  }

  split(time: number) {
    const index = this.segmentAt(time);
    const segment = this.segments[index];
    const at = segment.start + time - this.starts[index];
    if (at - segment.start < SHORTEST || segment.end - at < SHORTEST) return;
    this.commit(() => {
      this.segments.splice(index, 1, { start: segment.start, end: at }, { start: at, end: segment.end });
      this.selected = index + 1;
    });
  }

  remove(index: number) {
    if (this.segments.length < 2) return;
    this.commit(() => {
      this.segments.splice(index, 1);
      this.selected = null;
    });
  }

  keepBefore(time: number) {
    this.cropTo(0, time);
  }

  keepAfter(time: number) {
    this.cropTo(time, this.length);
  }

  grab() {
    this.grabbed = this.snapshot();
  }

  moveEdge(index: number, edge: "start" | "end", source: number) {
    const segment = this.segments[index];
    if (edge === "start") {
      const floor = index > 0 ? this.segments[index - 1].end : 0;
      segment.start = Math.min(segment.end - SHORTEST, Math.max(floor, source));
    } else {
      const ceiling = index < this.segments.length - 1 ? this.segments[index + 1].start : this.duration;
      segment.end = Math.max(segment.start + SHORTEST, Math.min(ceiling, source));
    }
  }

  setVolume(track: number, volume: number) {
    this.volumes[track] = volume;
  }

  release() {
    if (!this.grabbed) return;
    const before = this.grabbed;
    this.grabbed = null;
    if (JSON.stringify(before) === JSON.stringify(this.snapshot())) return;
    this.remember(before);
    this.save();
  }

  undo() {
    const previous = this.past.pop();
    if (!previous) return;
    this.future.push(this.snapshot());
    this.restore(previous);
  }

  redo() {
    const next = this.future.pop();
    if (!next) return;
    this.past.push(this.snapshot());
    this.restore(next);
  }

  reset() {
    this.commit(() => {
      this.segments = [{ start: 0, end: this.duration }];
      this.volumes = this.volumes.map(() => 1);
      this.selected = null;
    });
  }

  private cropTo(from: number, to: number) {
    if (to - from < SHORTEST) return;
    const start = this.toSource(from);
    const end = this.toSource(to);
    this.commit(() => {
      this.segments = this.segments
        .map((segment) => ({ start: Math.max(segment.start, start), end: Math.min(segment.end, end) }))
        .filter((segment) => segment.end - segment.start >= 0.001);
      this.selected = null;
    });
  }

  private commit(change: () => void) {
    this.remember(this.snapshot());
    change();
    this.save();
  }

  private remember(snapshot: Snapshot) {
    this.past = [...this.past.slice(-(HISTORY - 1)), snapshot];
    this.future = [];
  }

  private restore(snapshot: Snapshot) {
    this.segments = snapshot.segments;
    this.volumes = snapshot.volumes;
    this.selected = null;
    this.save();
  }

  private snapshot(): Snapshot {
    return { segments: this.segments.map((segment) => ({ ...segment })), volumes: [...this.volumes] };
  }

  private save() {
    const edit: Edit | null = this.edited ? $state.snapshot({ segments: this.segments, volumes: this.volumes }) : null;
    this.clip = { ...this.clip, edit };
    library.edit(this.clip, edit);
  }
}
