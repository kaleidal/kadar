import { commands, events, type Imported, type MedalFinished, type MedalPlan, type MedalProgress } from "../../bindings";
import { library } from "./library.svelte";

type Phase = "checking" | "ready" | "running" | "done" | "failed";

function message(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

/**
 * Bringing clips over from Medal: what it would do, then how far it has got.
 * The import runs on its own in Kadar and reports back through events, so it
 * carries on, and the page picks it up again, if the page reloads meanwhile.
 */
class MedalImport {
  phase = $state<Phase>("checking");
  plan = $state<MedalPlan>();
  progress = $state<MedalProgress>();
  result = $state<Imported>();
  error = $state<string>();
  stopping = $state(false);

  constructor() {
    events.libraryMedalProgress((progress) => {
      this.progress = progress;
      if (this.phase !== "running" && progress.done < progress.total) this.phase = "running";
    });
    events.libraryMedalFinished((finished) => void this.finish(finished));
  }

  /** How far through the whole import it is, from 0 to 1. */
  readonly share = $derived(
    this.progress && this.progress.total > 0 ? Math.min(1, (this.progress.done + this.progress.part) / this.progress.total) : 0,
  );

  async check() {
    if (this.phase === "running") return;
    this.phase = "checking";
    this.error = undefined;
    try {
      const plan = await commands.libraryMedalPreflight();
      this.plan = plan;
      if (plan.running) {
        this.progress = plan.progress ?? undefined;
        this.phase = "running";
      } else {
        this.phase = "ready";
      }
    } catch (error) {
      this.error = message(error);
      this.phase = "failed";
    }
  }

  async start() {
    this.phase = "running";
    this.progress = undefined;
    this.stopping = false;
    this.error = undefined;
    try {
      await commands.libraryImportMedal();
    } catch (error) {
      this.error = message(error);
      this.phase = "failed";
    }
  }

  cancel() {
    this.stopping = true;
    void commands.libraryCancelMedalImport();
  }

  private async finish(finished: MedalFinished) {
    this.stopping = false;
    if (finished.error !== null || !finished.imported) {
      this.error = finished.error ?? "The import stopped";
      this.phase = "failed";
      return;
    }
    this.result = finished.imported;
    this.phase = "done";
    if (this.result.imported + this.result.downloaded > 0) await library.load();
  }
}

export const medal = new MedalImport();
