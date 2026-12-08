import type { Clip } from "../../bindings";

const DATED = /^\d{4}-\d{2}-\d{2} \d{2}-\d{2}-\d{2}( \(\d+\))?$/;

export const untitled = (clip: Clip) => DATED.test(clip.name);

export const title = (clip: Clip) => (untitled(clip) ? "Untitled" : clip.name);
