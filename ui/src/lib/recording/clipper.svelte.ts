import { app } from "@lantharos/sabine";
import { commands, events, type ClipperState, type SaveShortcut, type Settings, type Window } from "../../bindings";
import { label } from "./hotkey";
import { dialogs } from "../dialogs.svelte";
import { report } from "../report.svelte";

class Clipper {
  state = $state<ClipperState>({ capturing: false, seen: false, recording: null, marks: 0, paused: false, game: null, chosen: false, blind: null, error: null });
  settings = $state<Settings | null>(null);
  shortcut = $state<SaveShortcut | null>(null);
  saveKey = $derived(this.shortcut ? label(this.shortcut.registered) : "");
  saveBound = $derived(this.shortcut?.bound ?? true);
  recordKey = $derived(this.shortcut ? label(this.shortcut.record) : "F9");
  recordBound = $derived(this.shortcut?.recordBound ?? true);
  markKey = $derived(this.shortcut ? label(this.shortcut.mark) : "F7");
  markBound = $derived(this.shortcut?.markBound ?? true);

  constructor() {
    events.clipperState((state) => {
      if (state.blind && !this.state.blind && !dialogs.open) dialogs.show("blind");
      if (!state.blind && dialogs.open === "blind") dialogs.close();
      this.state = state;
    });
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

  async pause(paused: boolean) {
    await report(async () => (this.state = await commands.clipperSetPaused({ paused })));
  }

  async mark() {
    await report(async () => (this.state = await commands.clipperMark()));
  }

  async windows() {
    return (await report(() => commands.clipperWindows())) ?? [];
  }

  async choose(window: Window | null) {
    await report(async () => (this.state = await commands.clipperChoose({ window })));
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
