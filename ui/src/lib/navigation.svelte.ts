import type { Clip } from "../bindings";

export type Page = { name: "clips" } | { name: "games" } | { name: "game"; id: string } | { name: "settings" };

type Place = { page: Page; clip: Clip | null };

class Navigation {
  private history = $state<Place[]>([{ page: { name: "clips" }, clip: null }]);
  private index = $state(0);

  readonly page = $derived(this.history[this.index].page);
  readonly clip = $derived(this.history[this.index].clip);
  readonly canGoBack = $derived(this.index > 0);
  readonly canGoForward = $derived(this.index < this.history.length - 1);

  go(page: Page) {
    this.visit({ page, clip: null });
  }

  open(clip: Clip) {
    this.visit({ page: this.page, clip });
  }

  back() {
    if (this.canGoBack) this.index -= 1;
  }

  forward() {
    if (this.canGoForward) this.index += 1;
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

  private visit(place: Place) {
    this.history = [...this.history.slice(0, this.index + 1), place];
    this.index = this.history.length - 1;
  }
}

export const navigation = new Navigation();
