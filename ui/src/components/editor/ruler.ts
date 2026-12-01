import { duration } from "../../lib/format";

const STEPS = [0.1, 0.25, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800];
const SPACING = 72;

export function drawRuler(
  context: CanvasRenderingContext2D,
  scale: number,
  scroll: number,
  width: number,
  height: number,
  colors: { tick: string; label: string },
) {
  const step = STEPS.find((candidate) => candidate * scale >= SPACING) ?? STEPS[STEPS.length - 1];
  const minor = step / 4;
  context.font = "500 10.5px 'Funnel Sans Variable', system-ui, sans-serif";
  context.textBaseline = "middle";
  for (let tick = Math.floor(scroll / scale / minor) * minor; tick * scale - scroll < width; tick += minor) {
    const x = Math.round(tick * scale - scroll) + 0.5;
    const major = Math.abs(tick / step - Math.round(tick / step)) < 1e-6;
    context.fillStyle = colors.tick;
    context.fillRect(x, major ? height - 9 : height - 5, 1, major ? 9 : 5);
    if (major) {
      context.fillStyle = colors.label;
      const label = step < 1 ? `${duration(tick)}.${Math.round((tick % 1) * 10)}` : duration(tick);
      context.fillText(label, x + 4, height / 2 - 2);
    }
  }
}
