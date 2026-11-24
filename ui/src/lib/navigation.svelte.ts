import type { Clip } from "../bindings";

export type Page = { name: "clips" } | { name: "games" } | { name: "game"; id: string } | { name: "settings" };

class Navigation {
  page = $state<Page>({ name: "clips" });
  clip = $state<Clip | null>(null);

  go(page: Page) {
    this.clip = null;
    this.page = page;
  }

  open(clip: Clip) {
    this.clip = clip;
  }

  back() {
    this.clip = null;
  }

  close(clip: Clip) {
    if (this.clip?.path === clip.path) this.clip = null;
  }

  replace(clip: Clip, next: Clip) {
    if (this.clip?.path === clip.path) this.clip = next;
  }

  refresh(clips: Clip[]) {
    if (this.clip) this.clip = clips.find((clip) => clip.path === this.clip?.path) ?? null;
  }
}

export const navigation = new Navigation();
