import type { Clip, Edit, Span, TrackMix } from "../../bindings";
import { library } from "../library/library.svelte";

export const SHORTEST = 0.25;
const HISTORY = 100;

/** A kept part of the source, `start` to `end`, placed `at` seconds into the edited clip. */
export type Piece = { start: number; end: number; at: number };

type Snapshot = { segments: Piece[]; volumes: number[] };

export type Mix = { segments: Span[]; tracks: TrackMix[] };

/** An audio track the editor shows, `track` being its place in the file. */
export type AudioLane = { track: number; name: string };

/**
 * The tracks to show, play and export together: each source on its own, or
 * the file's mix of them when it holds no sources. Copies never show.
 */
export function audioLanes(clip: Clip): AudioLane[] {
  const sources = clip.audioTracks.some((track) => track.kind === "source");
  const shown = clip.audioTracks.flatMap((track, index) =>
    track.kind === "source" || (!sources && track.kind === "mix") ? [{ track: index, name: track.name }] : [],
  );
  return shown.map((lane, index) => ({ ...lane, name: lane.name || `Track ${index + 1}` }));
}

/** How loud each track plays before any edit: shown tracks in full, the rest silent. */
export function defaultVolumes(clip: Clip): number[] {
  const shown = new Set(audioLanes(clip).map((lane) => lane.track));
  return clip.audioTracks.map((_, index) => (shown.has(index) ? 1 : 0));
}

/** A saved volume, unless the track is one that doesn't show. */
function savedVolume(defaults: number[], volumes: number[] | undefined, index: number): number {
  return defaults[index] === 0 ? 0 : (volumes?.[index] ?? defaults[index]);
}

/** Gives spans their place in the edited clip. Spans saved without one follow the one before. */
export function placed(spans: Span[]): Piece[] {
  let next = 0;
  return spans.map((span) => {
    const at = Math.max(next, span.at ?? next);
    next = at + span.end - span.start;
    return { start: span.start, end: span.end, at };
  });
}

/** How long a saved edit runs, gaps included. */
export function editedLength(clip: Clip): number {
  if (!clip.edit?.segments.length) return clip.duration;
  const last = placed(clip.edit.segments).at(-1)!;
  return last.at + last.end - last.start;
}

const span = (piece: Piece) => piece.end - piece.start;

/**
 * Edits a clip without touching it until saved. Pieces keep their place when
 * trimmed, so trimming one leaves room before or after it rather than pulling
 * the rest along, and pieces can be slid along the edit between their
 * neighbours. Time between pieces holds the last frame, in silence.
 */
export class Editor {
  private clip: Clip;
  duration = $state(0);
  segments = $state<Piece[]>([]);
  volumes = $state<number[]>([]);
  selected = $state<number | null>(null);
  past = $state<Snapshot[]>([]);
  future = $state<Snapshot[]>([]);
  /** The edit as last saved. */
  private saved = $state<Snapshot>({ segments: [], volumes: [] });

  readonly mix: Mix = $derived({
    segments: this.segments.map((segment) => ({ ...segment })),
    tracks: this.volumes.flatMap((volume, index) => (volume > 0 ? [{ index, volume }] : [])),
  });
  readonly length = $derived(this.segments.length ? this.segments.at(-1)!.at + span(this.segments.at(-1)!) : 0);
  readonly edited = $derived(
    this.segments.length !== 1 ||
      this.segments[0].start > 0.05 ||
      this.segments[0].at > 0.05 ||
      this.segments[0].end < this.duration - 0.05 ||
      this.volumes.some((volume, index) => volume !== this.defaults[index]),
  );
  /** Whether there are changes since the edit was last saved. */
  readonly dirty = $derived(JSON.stringify({ segments: this.segments, volumes: this.volumes }) !== JSON.stringify(this.saved));

  private grabbed: Snapshot | null = null;
  readonly defaults: number[];

  constructor(clip: Clip, duration: number) {
    this.clip = clip;
    this.duration = duration;
    this.defaults = defaultVolumes(clip);
    const saved = clip.edit;
    this.segments = saved?.segments.length ? placed(saved.segments) : [{ start: 0, end: duration, at: 0 }];
    this.volumes = this.defaults.map((_, index) => savedVolume(this.defaults, saved?.volumes, index));
    this.saved = this.snapshot();
  }

  resize(duration: number) {
    if (Math.abs(duration - this.duration) < 0.01) return;
    this.duration = duration;
    if (this.clip.edit || this.dirty) return;
    this.segments = [{ start: 0, end: duration, at: 0 }];
    this.saved = this.snapshot();
  }

  /** The piece playing at `time` in the edited clip, or null between pieces. */
  pieceAt(time: number): number | null {
    const index = this.segments.findIndex((segment) => time >= segment.at - 0.0005 && time < segment.at + span(segment));
    return index < 0 ? null : index;
  }

  /** The piece at `time`, or the next one after it, or the last. */
  segmentAt(time: number): number {
    const index = this.segments.findIndex((segment) => time < segment.at + span(segment));
    return index < 0 ? this.segments.length - 1 : index;
  }

  /** Where `time` in the edited clip falls in the source. Between pieces, that's where the next one starts. */
  toSource(time: number): number {
    const segment = this.segments[this.segmentAt(time)];
    return Math.min(segment.end, segment.start + Math.max(0, time - segment.at));
  }

  toEdited(source: number): number | null {
    const segment = this.segments.find((segment) => source >= segment.start - 0.001 && source < segment.end);
    return segment ? segment.at + source - segment.start : null;
  }

  nextStart(source: number): number | null {
    return this.segments.find((segment) => segment.start > source)?.start ?? null;
  }

  split(time: number) {
    const index = this.pieceAt(time);
    if (index === null) return;
    const segment = this.segments[index];
    const cut = segment.start + time - segment.at;
    if (cut - segment.start < SHORTEST || segment.end - cut < SHORTEST) return;
    this.commit(() => {
      this.segments.splice(index, 1, { ...segment, end: cut }, { start: cut, end: segment.end, at: segment.at + cut - segment.start });
      this.selected = index + 1;
    });
  }

  /** Takes a piece out and closes the room it leaves. */
  remove(index: number) {
    if (this.segments.length < 2) return;
    this.commit(() => {
      const gone = span(this.segments[index]);
      this.segments = this.segments.flatMap((segment, other) =>
        other === index ? [] : other > index ? [{ ...segment, at: segment.at - gone }] : [segment],
      );
      this.selected = null;
    });
  }

  keepBefore(time: number) {
    this.cropTo(0, time, false);
  }

  keepAfter(time: number) {
    this.cropTo(time, this.length, true);
  }

  grab() {
    this.grabbed = this.snapshot();
  }

  /** Moves one end of a piece to `source`, leaving the rest of the piece where it is. */
  moveEdge(index: number, edge: "start" | "end", source: number) {
    const segment = this.segments[index];
    const previous = this.segments[index - 1];
    const next = this.segments[index + 1];
    if (edge === "start") {
      const room = segment.at - (previous ? previous.at + span(previous) : 0);
      const floor = Math.max(previous?.end ?? 0, segment.start - room);
      const start = Math.min(segment.end - SHORTEST, Math.max(floor, source));
      segment.at += start - segment.start;
      segment.start = start;
    } else {
      const room = next ? next.at - (segment.at + span(segment)) : Infinity;
      const ceiling = Math.min(next?.start ?? this.duration, segment.end + room);
      segment.end = Math.max(segment.start + SHORTEST, Math.min(ceiling, source));
    }
  }

  /** Slides a piece along the edit, as far as its neighbours allow. */
  moveSegment(index: number, at: number) {
    const segment = this.segments[index];
    const previous = this.segments[index - 1];
    const next = this.segments[index + 1];
    const floor = previous ? previous.at + span(previous) : 0;
    const ceiling = next ? next.at - span(segment) : Infinity;
    segment.at = Math.min(ceiling, Math.max(floor, at));
  }

  /**
   * Keeps `start` to `end` of the source, leaving out whatever the edit cut
   * from the middle of it, for the quick edit's range. Measured from the edit
   * as it was when grabbed, so dragging back and forth loses nothing, and
   * moved so the edit still begins where it did.
   */
  trimTo(start: number, end: number) {
    const before = (this.grabbed ?? this.snapshot()).segments;
    const pieces: Piece[] = [];
    before.forEach((segment, index) => {
      // The range can reach past the edit's first and last pieces.
      const from = Math.max(index === 0 ? Math.min(segment.start, start) : segment.start, start);
      const to = Math.min(index === before.length - 1 ? Math.max(segment.end, end) : segment.end, end);
      if (to - from >= 0.05) pieces.push({ start: from, end: to, at: segment.at + from - segment.start });
    });
    if (pieces.length === 0) return;
    const shift = before[0].at - pieces[0].at;
    this.segments = pieces.map((piece) => ({ ...piece, at: piece.at + shift }));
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
      this.segments = [{ start: 0, end: this.duration, at: 0 }];
      this.volumes = [...this.defaults];
      this.selected = null;
    });
  }

  /** Saves the edit to the clip. */
  keep() {
    if (!this.dirty) return;
    const edit: Edit | null = this.edited ? $state.snapshot({ segments: this.segments, volumes: this.volumes }) : null;
    this.clip = { ...this.clip, edit };
    library.edit(this.clip, edit);
    this.saved = this.snapshot();
  }

  /** Puts the clip back the way it was last saved. */
  discard() {
    this.restore(this.saved);
    this.past = [];
    this.future = [];
  }

  private cropTo(from: number, to: number, toFront: boolean) {
    if (to - from < SHORTEST) return;
    this.commit(() => {
      this.segments = this.segments
        .map((segment) => {
          const start = segment.start + Math.max(0, from - segment.at);
          const end = segment.end - Math.max(0, segment.at + span(segment) - to);
          return { start, end, at: Math.max(segment.at, from) - (toFront ? from : 0) };
        })
        .filter((segment) => segment.end - segment.start >= 0.001);
      this.selected = null;
    });
  }

  private commit(change: () => void) {
    this.remember(this.snapshot());
    change();
  }

  private remember(snapshot: Snapshot) {
    this.past = [...this.past.slice(-(HISTORY - 1)), snapshot];
    this.future = [];
  }

  private restore(snapshot: Snapshot) {
    this.segments = snapshot.segments.map((segment) => ({ ...segment }));
    this.volumes = [...snapshot.volumes];
    this.selected = null;
  }

  private snapshot(): Snapshot {
    return { segments: this.segments.map((segment) => ({ ...segment })), volumes: [...this.volumes] };
  }
}

/** The mix a clip's saved edit describes, for sharing or exporting without opening it. */
export function savedMix(clip: Clip): Mix {
  const segments = clip.edit?.segments.length ? placed(clip.edit.segments) : [{ start: 0, end: clip.duration, at: 0 }];
  return {
    segments,
    tracks: defaultVolumes(clip).flatMap((_, index, defaults) => {
      const volume = savedVolume(defaults, clip.edit?.volumes, index);
      return volume > 0 ? [{ index, volume }] : [];
    }),
  };
}
