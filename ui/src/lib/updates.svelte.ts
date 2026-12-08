import { updates as sabine, type UpdateState } from "@lantharos/sabine";
import { commands } from "../bindings";
import { report } from "./report.svelte";

class Updates {
  state = $state<UpdateState | null>(null);
  version = $state<string | null>(null);

  readonly enabled = $derived(this.state !== null && this.state.status !== "disabled");
  readonly ready = $derived(this.state?.status === "downloaded" ? this.state.update : null);
  readonly busy = $derived(this.state?.status === "checking" || this.state?.status === "downloading");

  async watch() {
    sabine.onChange((state) => (this.state = state));
    [this.state, this.version] = await Promise.all([sabine.state(), commands.appVersion()]);
  }

  async check() {
    await report(async () => {
      const found = await sabine.check();
      if (found && !this.ready) await sabine.download();
    });
  }

  async install() {
    await report(() => sabine.install());
  }
}

export const updates = new Updates();
