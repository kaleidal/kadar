import { app } from "@lantharos/sabine";
import { commands, events, type ClipperState, type SaveShortcut, type Settings } from "../bindings";
import { label } from "./hotkey";
import { report } from "./report.svelte";

class Clipper {
  state = $state<ClipperState>({ capturing: false, seen: false, recording: null, paused: false, game: null, error: null });
  settings = $state<Settings | null>(null);
  shortcut = $state<SaveShortcut | null>(null);
  saveKey = $derived(this.shortcut ? label(this.shortcut.registered) : "");
  saveBound = $derived(this.shortcut?.bound ?? true);

  constructor() {
    events.clipperState((state) => (this.state = state));
    events.desktopShortcut((shortcut) => (this.shortcut = shortcut));
  }

  async load() {
    const [state, settings, shortcut] = await Promise.all([
      commands.clipperState(),
      commands.settingsGet(),
      commands.settingsSaveShortcut(),
    ]);
    this.state = state;
    this.settings = settings;
    this.shortcut = shortcut;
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
