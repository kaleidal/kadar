import { events as system, system as desktop, type SystemAppearance } from "@lantharos/sabine";
import { commands, events, type Luft } from "../bindings";

const kebab = (name: string) => name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);

class Appearance {
  square = $state(false);
  private revision = $state(0);
  readonly ready = this.start();

  private async start() {
    const luft = await commands.appearanceLuft();
    if (!luft) return;
    this.follow(luft);
    events.appearanceLuft((next) => this.follow(next));
    system.appearanceChanged((current) => this.scheme(current));
    this.scheme(await desktop.appearance());
  }

  color(name: string) {
    void this.revision;
    return getComputedStyle(document.documentElement).getPropertyValue(`--color-${name}`).trim();
  }

  private follow(luft: Luft) {
    const root = document.documentElement;
    for (const scheme of ["light", "dark"] as const) {
      for (const [role, color] of Object.entries(luft[scheme])) root.style.setProperty(`--kestrel-${scheme}-${kebab(role)}`, color);
    }
    root.dataset.luft = "";
    root.toggleAttribute("data-black", luft.pureBlack);
    root.dataset.corners = luft.square ? "square" : "rounded";
    this.square = luft.square;
    this.revision += 1;
  }

  private scheme({ colorScheme }: SystemAppearance) {
    document.documentElement.dataset.scheme = colorScheme;
    this.revision += 1;
  }
}

export const appearance = new Appearance();
