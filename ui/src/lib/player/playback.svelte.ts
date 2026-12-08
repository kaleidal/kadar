const KEY = "kadar.playback";

class Playback {
  volume = $state(1);
  muted = $state(false);

  constructor() {
    const saved: { volume: number; muted: boolean } | null = JSON.parse(localStorage.getItem(KEY) ?? "null");
    if (!saved) return;
    this.volume = saved.volume;
    this.muted = saved.muted;
  }

  save() {
    localStorage.setItem(KEY, JSON.stringify({ volume: this.volume, muted: this.muted }));
  }
}

export const playback = new Playback();
