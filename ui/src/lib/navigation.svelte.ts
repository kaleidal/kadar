import type { Clip } from "../bindings";

export type Page = { name: "clips" } | { name: "games" } | { name: "game"; id: string } | { name: "settings" };

type Place = { page: Page; clip: Clip | null };

/** Changes the open clip has that aren't saved yet, and what to do with them. */
export type Unsaved = { has: () => boolean; save: () => void; discard: () => void };

class Navigation {
  private history = $state<Place[]>([{ page: { name: "clips" }, clip: null }]);
  private index = $state(0);

  readonly page = $derived(this.history[this.index].page);
  readonly clip = $derived(this.history[this.index].clip);
  readonly canGoBack = $derived(this.index > 0);
  readonly canGoForward = $derived(this.index < this.history.length - 1);
  editing = $state(false);
  /** Whether the open clip fills the screen. The player puts the window in and out of fullscreen to match. */
  fullscreen = $state(false);
  /** Set by the open clip's player, so leaving it can ask about unsaved edits first. */
  unsaved: Unsaved | null = null;
  /** Where the user asked to go while there were unsaved edits, until they say what to do with them. */
  pending = $state<(() => void) | null>(null);

  go(page: Page) {
    this.leave(() => this.visit({ page, clip: null }));
  }

  /** Opens settings, scrolled to a section when one is given. */
  settings(section?: string) {
    this.leave(() => {
      this.visit({ page: { name: "settings" }, clip: null });
      if (section) requestAnimationFrame(() => document.getElementById(section)?.scrollIntoView({ block: "start" }));
    });
  }

  open(clip: Clip) {
    this.leave(() => this.visit({ page: this.page, clip }));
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

  /** Moves the viewer from the open clip to another, like the previous and next arrows do. */
  step(clip: Clip, next: Clip) {
    this.leave(() => this.replace(clip, next));
  }

  /** Answers the question about unsaved edits and, unless the user stays, goes where they asked. */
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
