import { app } from "@lantharos/sabine";
import { commands, events, type ClipperState, type Settings } from "../bindings";
import { report } from "./report.svelte";

class Clipper {
  state = $state<ClipperState>({ capturing: false, recording: null, paused: false, game: null, error: null });
  settings = $state<Settings | null>(null);

  constructor() {
    events.clipperState((state) => (this.state = state));
  }

  async load() {
    const [state, settings] = await Promise.all([commands.clipperState(), commands.settingsGet()]);
    this.state = state;
    this.settings = settings;
  }

  async save() {
    return report(() => commands.clipperSave());
  }

  async record(recording: boolean) {
    await report(async () => {
      this.state = await (recording ? commands.clipperStartRecording() : commands.clipperStopRecording());
    });
  }

  async pause(paused: boolean) {
    await report(async () => (this.state = await commands.clipperSetPaused({ paused })));
  }

  async retry() {
    await report(async () => (this.state = await commands.clipperRetry()));
  }

  async configure(change: Partial<Settings>) {
    if (!this.settings) return;
    const next = { ...this.settings, ...change };
    const previous = this.settings;
    this.settings = next;
    await report(async () => {
      if (next.startAtLogin !== previous.startAtLogin) await app.setAutostart(next.startAtLogin);
      this.settings = await commands.settingsSet(next);
    });
  }
}

export const clipper = new Clipper();
