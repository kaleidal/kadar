import { fileUrl } from "@lantharos/sabine";
import { commands, type Clip, type Filmstrip, type Waveforms } from "../../bindings";
import { report } from "../report.svelte";

export class Preview {
  filmstrip = $state<(Filmstrip & { sprite: HTMLImageElement }) | null>(null);
  waveforms = $state<Waveforms | null>(null);

  constructor(clip: Clip) {
    void report(async () => {
      const filmstrip = await commands.libraryFilmstrip({ path: clip.path });
      const sprite = new Image();
      sprite.src = `${fileUrl(filmstrip.image)}?${clip.recordedAt}`;
      await sprite.decode();
      this.filmstrip = { ...filmstrip, sprite };
    });
    void report(async () => (this.waveforms = await commands.libraryWaveforms({ path: clip.path })));
  }
}
