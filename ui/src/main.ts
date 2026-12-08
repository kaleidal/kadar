import { mount } from "svelte";
import "./app.css";
import { appearance } from "./lib/appearance.svelte";
import { windows } from "./lib/platform";
import type { Notice } from "./components/overlay/Overlay.svelte";

if (windows) document.documentElement.dataset.platform = "windows";

const target = document.querySelector("#app")!;
const overlay = location.hash.match(/^#overlay\/(clipping|saved|recording|recorded)\/([^/]*)\/([^/]*)\/(.*)$/);

if (overlay) {
  const [{ default: Overlay }, { label }] = await Promise.all([import("./components/overlay/Overlay.svelte"), import("./lib/recording/hotkey")]);
  await appearance.ready;
  mount(Overlay, {
    target,
    props: {
      notice: overlay[1] as Notice,
      game: decodeURIComponent(overlay[2]),
      saveKey: label(JSON.parse(decodeURIComponent(overlay[3]))),
      recordKey: label(JSON.parse(decodeURIComponent(overlay[4]))),
    },
  });
} else {
  const { default: App } = await import("./App.svelte");
  mount(App, { target });
}
