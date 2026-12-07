import { clipboard } from "@lantharos/sabine";
import { commands, events, type Account, type Clip } from "../../bindings";
import type { Mix } from "./edit.svelte";
import { cloud } from "../cloud.svelte";
import { dialogs } from "../dialogs.svelte";
import { library } from "../library/library.svelte";
import { problem, report } from "../report.svelte";

const EXPORT_SHARE = 0.35;

export type ShareState = { progress: number; upload: string | null } | { url: string };

/** How long a link lasts: days, or null for forever. */
export type Lifetime = number | null;
export type LifetimeChoice = { value: Lifetime; label: string; plus: boolean };

const REMEMBERED = "kadar.linkLifetime";

/** What links can last. Free plans top out at their limit; forever comes with Plus. */
export function lifetimes(account: Account): LifetimeChoice[] {
  const most = account.limits.days;
  const days = most === null ? [1, 7, 30] : [1, 7, most];
  return [
    ...days.map((value) => ({ value, label: value === 1 ? "1 day" : `${value} days`, plus: false })),
    { value: null, label: "Forever", plus: most !== null },
  ];
}

/** A link's life in words, from when it runs out. */
export function expiresIn(expiresAt: number | null, now = Date.now()) {
  if (expiresAt === null) return "Never expires";
  const days = Math.ceil((expiresAt - now) / 86_400_000);
  if (days <= 0) return "Expired";
  return days === 1 ? "Expires tomorrow" : `Expires in ${days} days`;
}

/** The live link of a clip that was shared, if it hasn't run out. */
export function liveUpload(clip: Clip) {
  const upload = clip.upload;
  return upload && (upload.expiresAt === null || upload.expiresAt > Date.now()) ? upload : null;
}

function remembered(): Lifetime {
  const saved = localStorage.getItem(REMEMBERED);
  if (saved === "forever") return null;
  const days = Number(saved);
  return Number.isInteger(days) && days > 0 ? days : null;
}

class Sharing {
  states = $state<Record<string, ShareState>>({});
  /** The lifetime picked last, which new links get unless told otherwise. */
  lifetime = $state<Lifetime>(remembered());

  /** The remembered lifetime, cut down to what the account's plan allows. */
  lifetimeFor(account: Account): Lifetime {
    const choices = lifetimes(account).filter((choice) => !choice.plus);
    return choices.some((choice) => choice.value === this.lifetime) ? this.lifetime : choices.at(-1)!.value;
  }

  remember(lifetime: Lifetime) {
    this.lifetime = lifetime;
    localStorage.setItem(REMEMBERED, lifetime === null ? "forever" : String(lifetime));
  }

  constructor() {
    events.libraryExportProgress(({ path, progress }) => {
      const state = this.states[path];
      if (state && "progress" in state && !state.upload) this.states[path] = { progress: progress * EXPORT_SHARE, upload: null };
    });
    events.cloudUpload(({ path, sent, total }) => {
      for (const [clip, state] of Object.entries(this.states)) {
        if ("upload" in state && state.upload === path) {
          this.states[clip] = { progress: EXPORT_SHARE + (sent / total) * (1 - EXPORT_SHARE), upload: path };
        }
      }
    });
  }

  /**
   * Uploads the clip as `mix` describes it. A `quiet` upload is a backup: it
   * skips clips while signed out instead of asking, and copies no link. Links
   * last `days`, or the remembered lifetime; backups last as long as the plan lets.
   */
  async share(clip: Clip, mix: Mix, { quiet = false, days }: { quiet?: boolean; days?: Lifetime } = {}): Promise<boolean> {
    if (!cloud.loaded) await cloud.load();
    if (!cloud.account) {
      if (quiet) return false;
      problem.message = "Sign in to share clips";
      dialogs.show("account");
      return false;
    }
    if (this.states[clip.path] && "progress" in this.states[clip.path]) return false;
    this.states[clip.path] = { progress: 0, upload: null };
    const exported = await report(() =>
      commands.libraryExport({ path: clip.path, ...mix, quality: "balanced", upload: true }),
    );
    if (!exported) return this.drop(clip);
    this.states[clip.path] = { progress: EXPORT_SHARE, upload: exported.path };
    const lifetime = days === undefined ? (quiet ? null : this.lifetimeFor(cloud.account)) : days;
    const share = await cloud.share(exported.path, clip.path, lifetime);
    if (!share) return this.drop(clip);
    if (quiet) delete this.states[clip.path];
    else {
      await clipboard.write({ "text/plain": share.url });
      this.states[clip.path] = { url: share.url };
    }
    void library.load();
    return true;
  }

  private drop(clip: Clip) {
    delete this.states[clip.path];
    return false;
  }

  dismiss(clip: Clip) {
    if (this.states[clip.path] && "url" in this.states[clip.path]) delete this.states[clip.path];
  }
}

export const sharing = new Sharing();
