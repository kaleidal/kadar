import type { Clip, GameInfo } from "../../bindings";

export type GameEntry = { game: GameInfo; clips: Clip[] };

export function gamesFrom(clips: Clip[], playing: GameInfo | null): GameEntry[] {
  const byId = new Map<string, GameEntry>();
  if (playing) byId.set(playing.id, { game: playing, clips: [] });
  for (const clip of clips) {
    if (!clip.game) continue;
    const entry = byId.get(clip.game.id) ?? { game: clip.game, clips: [] };
    entry.clips.push(clip);
    byId.set(clip.game.id, entry);
  }
  return [...byId.values()];
}
