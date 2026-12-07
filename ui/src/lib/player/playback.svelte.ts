const KEY = "kadar.playback";

/** How loud clips play in the viewer, kept between clips and launches. */
class Playback {
  volume = $state(1);
  muted = $state(false);

  constructor() {
    try {
      const saved = JSON.parse(localStorage.getItem(KEY) ?? "null");
      if (typeof saved?.volume === "number") this.volume = Math.min(1, Math.max(0, saved.volume));
      if (typeof saved?.muted === "boolean") this.muted = saved.muted;
    } catch {
      // A damaged setting just starts over at full volume.
    }
  }

  save() {
    localStorage.setItem(KEY, JSON.stringify({ volume: this.volume, muted: this.muted }));
  }
}

export const playback = new Playback();
