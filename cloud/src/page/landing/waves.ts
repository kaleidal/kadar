const BARS = 160;
const STEP = 6;
const BAR = 3;
export const HEIGHT = 40;
export const WIDTH = BARS * STEP;

type Shape = (at: number, noise: number) => number;

function random(seed: number) {
  return () => {
    seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
    return seed / 2_147_483_648;
  };
}

const bursts =
  (every: number, length: number, base: number): Shape =>
  (at, noise) => {
    const phase = (at % every) / length;
    const loud = phase < 1 ? Math.sin(phase * Math.PI) : 0;
    return base + (1 - base) * loud * (0.55 + 0.45 * noise);
  };

const speech =
  (talks: [number, number][]): Shape =>
  (at, noise) =>
    talks.some(([from, to]) => at >= from && at < to) ? 0.25 + 0.75 * noise : 0.04;

export const lanes: { name: string; shape: Shape; seed: number }[] = [
  { name: "Game", shape: bursts(37, 22, 0.22), seed: 7 },
  { name: "Voice", shape: speech([[8, 30], [46, 58], [71, 104], [128, 150]]), seed: 19 },
  { name: "Mic", shape: speech([[30, 44], [104, 122]]), seed: 41 },
];

export function wave(shape: Shape, seed: number) {
  const noise = random(seed);
  let path = "";
  for (let at = 0; at < BARS; at++) {
    const height = Math.max(2, Math.round(shape(at, noise()) * HEIGHT));
    path += `M${at * STEP} ${(HEIGHT - height) / 2}h${BAR}v${height}h-${BAR}z`;
  }
  return path;
}
