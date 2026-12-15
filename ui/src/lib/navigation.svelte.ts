import type { Clip } from "../bindings";

export type Page = { name: "clips" } | { name: "games" } | { name: "game"; id: string } | { name: "settings" };

type Place = { page: Page; clip: Clip | null; view: number };

let views = 0;

export type Unsaved = { has: () => boolean; save: () => void; discard: () => void };

class Navigation {
  private history = $state<Place[]>([{ page: { name: "clips" }, clip: null, view: views }]);
  private index = $state(0);

  readonly page = $derived(this.history[this.index].page);
  readonly clip = $derived(this.history[this.index].clip);
  readonly view = $derived(this.history[this.index].view);
  readonly canGoBack = $derived(this.index > 0);
  readonly canGoForward = $derived(this.index < this.history.length - 1);
  editing = $state(false);
  fullscreen = $state(false);
  unsaved: Unsaved | null = null;
  pending = $state<(() => void) | null>(null);

  go(page: Page) {
    this.leave(() => this.visit({ page, clip: null, view: ++views }));
  }

  settings(section?: string) {
    this.leave(() => {
      this.visit({ page: { name: "settings" }, clip: null, view: ++views });
      if (section) requestAnimationFrame(() => document.getElementById(section)?.scrollIntoView({ block: "start" }));
    });
  }

  open(clip: Clip) {
    this.leave(() => this.visit({ page: this.page, clip, view: ++views }));
  }

  back() {
    if (this.fullscreen) return void (this.fullscreen = false);
    if (this.editing) return this.leave(() => (this.editing = false));
    if (this.canGoBack) this.leave(() => (this.index -= 1));
  }

  forward() {
    if (!this.canGoForward) return;
    this.leave(() => {
      this.editing = false;
      this.fullscreen = false;
      this.index += 1;
    });
  }

  step(clip: Clip, next: Clip) {
    this.leave(() => this.reopen(clip, next));
  }

  settle(choice: "save" | "discard" | "stay") {
    const go = this.pending;
    this.pending = null;
    if (!go || choice === "stay") return;
    if (choice === "save") this.unsaved?.save();
    else this.unsaved?.discard();
    go();
  }

  close(clip: Clip) {
    this.history = this.history.map((place) => (place.clip?.path === clip.path ? { ...place, clip: null } : place));
  }

  replace(clip: Clip, next: Clip) {
    this.history = this.history.map((place) => (place.clip?.path === clip.path ? { ...place, clip: next } : place));
  }

  reopen(clip: Clip, next: Clip) {
    this.history = this.history.map((place) => (place.clip?.path === clip.path ? { ...place, clip: next, view: ++views } : place));
  }

  refresh(clips: Clip[]) {
    const current = new Map(clips.map((clip) => [clip.path, clip]));
    this.history = this.history.map((place) => (place.clip ? { ...place, clip: current.get(place.clip.path) ?? null } : place));
  }

  private leave(go: () => void) {
    if (this.clip && this.unsaved?.has()) this.pending = go;
    else go();
  }

  private visit(place: Place) {
    this.editing = false;
    this.fullscreen = false;
    this.history = [...this.history.slice(0, this.index + 1), place];
    this.index = this.history.length - 1;
  }
}

export const navigation = new Navigation();
