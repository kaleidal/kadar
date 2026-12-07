import type { Span } from "../../bindings";
import type { Preview } from "../../lib/player/preview.svelte";

export type View = {
  segments: Span[];
  starts: number[];
  scale: number;
  scroll: number;
  width: number;
  radius: number;
};

const GAP = 2;

export function prepare(canvas: HTMLCanvasElement, width: number, height: number): CanvasRenderingContext2D {
  const ratio = devicePixelRatio;
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  const context = canvas.getContext("2d")!;
  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  context.clearRect(0, 0, width, height);
  return context;
}

function visible(view: View, index: number): { left: number; right: number } | null {
  const segment = view.segments[index];
  const left = view.starts[index] * view.scale - view.scroll;
  const right = left + (segment.end - segment.start) * view.scale - GAP;
  if (right < 0 || left > view.width) return null;
  return { left, right };
}

export function drawFilmstrip(
  context: CanvasRenderingContext2D,
  view: View,
  height: number,
  filmstrip: NonNullable<Preview["filmstrip"]>,
  background: string,
) {
  const tile = (filmstrip.frameWidth / filmstrip.frameHeight) * height;
  view.segments.forEach((segment, index) => {
    const bounds = visible(view, index);
    if (!bounds) return;
    context.save();
    context.beginPath();
    context.roundRect(bounds.left, 0, bounds.right - bounds.left, height, view.radius);
    context.clip();
    context.fillStyle = background;
    context.fillRect(bounds.left, 0, bounds.right - bounds.left, height);
    const first = Math.max(bounds.left, bounds.left + Math.floor((0 - bounds.left) / tile) * tile);
    for (let x = first; x < Math.min(bounds.right, view.width); x += tile) {
      const source = segment.start + (x - bounds.left) / view.scale;
      const frame = Math.min(filmstrip.frames - 1, Math.round(source / filmstrip.every));
      context.drawImage(
        filmstrip.sprite,
        frame * filmstrip.frameWidth,
        0,
        filmstrip.frameWidth,
        filmstrip.frameHeight,
        x,
        0,
        tile,
        height,
      );
    }
    context.restore();
  });
}

export function drawWaveform(
  context: CanvasRenderingContext2D,
  view: View,
  height: number,
  peaks: number[] | undefined,
  perSecond: number,
  colors: { background: string; wave: string },
) {
  view.segments.forEach((segment, index) => {
    const bounds = visible(view, index);
    if (!bounds) return;
    context.save();
    context.beginPath();
    context.roundRect(bounds.left, 0, bounds.right - bounds.left, height, view.radius);
    context.clip();
    context.fillStyle = colors.background;
    context.fillRect(bounds.left, 0, bounds.right - bounds.left, height);
    if (peaks) {
      context.fillStyle = colors.wave;
      const middle = height / 2;
      for (let x = Math.max(0, Math.floor(bounds.left)); x < Math.min(bounds.right, view.width); x += 2) {
        const from = segment.start + (x - bounds.left) / view.scale;
        const to = from + 2 / view.scale;
        let peak = 0;
        for (let bucket = Math.floor(from * perSecond); bucket <= Math.min(peaks.length - 1, Math.floor(to * perSecond)); bucket++) {
          peak = Math.max(peak, peaks[bucket]);
        }
        const half = Math.max(0.5, (peak / 255) * (middle - 3));
        context.fillRect(x, middle - half, 1.5, half * 2);
      }
    }
    context.restore();
  });
}
