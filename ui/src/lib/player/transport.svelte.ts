import type { NativeVideo } from "@lantharos/sabine";
import type { Editor } from "./edit.svelte";

export const STEP = 5;
export const FRAME = 1 / 30;
export const END = 0.03;

type Hold = { from: number; until: number; since: number };

export class Transport {
  video = $state<NativeVideo | null>(null);
  time = $state(0);
  private running = $state(false);
  private hold = $state<Hold | null>(null);
  readonly playing = $derived(this.running || this.hold !== null);

  private editor: Editor;
  private frame = 0;
  private looping = false;

  constructor(editor: Editor) {
    this.editor = editor;
  }

  attach(video: NativeVideo) {
    this.video = video;
    video.currentTime = this.editor.segments[0].start;
    video.addEventListener("playing", () => {
      this.running = true;
      this.loop();
    });
    video.addEventListener("pause", () => (this.running = false));
  }

  destroy() {
    cancelAnimationFrame(this.frame);
    this.video?.destroy();
  }

  toggle() {
    const video = this.video;
    if (!video) return;
    if (this.hold) this.hold = null;
    else if (!video.paused) video.pause();
    else {
      if (this.time >= this.editor.length - END) this.seek(0, true);
      if (this.editor.pieceAt(this.time) === null) this.playInto(this.editor.segmentAt(this.time), this.time);
      else video.play();
    }
  }

  seek(to: number, precise: boolean) {
    const editor = this.editor;
    this.time = Math.min(editor.length, Math.max(0, to));
    const video = this.video;
    if (!video) return;
    const place = (source: number) => (precise ? (video.currentTime = source) : video.fastSeek(source));
    if (editor.pieceAt(this.time) === null) {
      const next = editor.segmentAt(this.time);
      place(next > 0 ? editor.segments[next - 1].end - FRAME : editor.segments[next].start);
      if (this.playing) this.holdUntil(next, this.time);
    } else {
      place(editor.toSource(this.time));
      if (this.hold) {
        this.hold = null;
        video.play();
      }
    }
  }

  private loop() {
    if (this.looping) return;
    this.looping = true;
    this.frame = requestAnimationFrame(() => this.tick());
  }

  private tick() {
    const video = this.video;
    if (!video || (!this.running && !this.hold)) {
      this.looping = false;
      return;
    }
    if (this.hold) this.followHold(video, this.hold);
    else this.followVideo(video);
    this.frame = requestAnimationFrame(() => this.tick());
  }

  private followHold(video: NativeVideo, hold: Hold) {
    this.time = Math.min(hold.until, hold.from + (performance.now() - hold.since) / 1000);
    if (this.time < hold.until) return;
    const segment = this.editor.segments[this.editor.segmentAt(hold.until)];
    this.hold = null;
    video.currentTime = segment.start;
    this.time = segment.at;
    video.play();
  }

  private followVideo(video: NativeVideo) {
    const segments = this.editor.segments;
    const source = video.currentTime;
    const current = segments.find((segment) => source >= segment.start - 0.001 && source < segment.end - END);
    if (current) {
      this.time = current.at + source - current.start;
      return;
    }
    const next = segments.findIndex((segment) => segment.start > source - 0.0005);
    if (next < 0) this.playInto(0, 0);
    else this.playInto(next, next > 0 ? segments[next - 1].at + segments[next - 1].end - segments[next - 1].start : this.time);
  }

  private playInto(index: number, from: number) {
    const video = this.video!;
    const target = this.editor.segments[index];
    if (target.at - from > END) {
      this.holdUntil(index, from);
      return;
    }
    video.currentTime = target.start;
    this.time = target.at;
    if (video.paused) video.play();
  }

  private holdUntil(index: number, from: number) {
    this.video!.pause();
    this.hold = { from, until: this.editor.segments[index].at, since: performance.now() };
    this.time = from;
    this.loop();
  }
}
