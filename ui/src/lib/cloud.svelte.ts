import { shell } from "@lantharos/sabine";
import { commands, events, type Account } from "../bindings";
import { problem, report } from "./report.svelte";

class Cloud {
  account = $state<Account | null>(null);
  loaded = $state(false);
  reachable = $state(true);
  busy = $state(false);
  awaitingDiscord = $state(false);

  constructor() {
    events.cloudDiscord((result) => {
      this.awaitingDiscord = false;
      if (result.outcome === "signedIn") this.account = result.account;
      else problem.message = result.message;
    });
  }

  async load() {
    try {
      this.account = await commands.cloudAccount();
      this.reachable = true;
    } catch {
      this.reachable = false;
    }
    this.loaded = true;
  }

  async signIn(email: string, password: string) {
    await this.run(async () => (this.account = await commands.cloudSignIn({ email, password })));
  }

  async signUp(name: string, email: string, password: string) {
    await this.run(async () => (this.account = await commands.cloudSignUp({ name, email, password })));
  }

  async discord() {
    await report(async () => {
      const { url } = await commands.cloudDiscord();
      this.awaitingDiscord = true;
      await shell.openLink(url);
    });
  }

  async signOut() {
    await this.run(async () => {
      await commands.cloudSignOut();
      this.account = null;
    });
  }

  async deleteAccount() {
    await this.run(async () => {
      await commands.cloudDeleteAccount();
      this.account = null;
    });
  }

  async upgrade() {
    await this.run(async () => shell.openLink((await commands.cloudUpgrade()).url));
  }

  async share(path: string, clip?: string, days: number | null = null) {
    const share = await report(() => commands.cloudShare({ path, clip, days }));
    if (share) await this.load();
    return share;
  }

  private async run(action: () => Promise<unknown>) {
    this.busy = true;
    await report(action);
    this.busy = false;
  }
}

export const cloud = new Cloud();
