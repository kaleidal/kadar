import { mount } from "svelte";
import "./app.css";

const target = document.querySelector("#app")!;
const overlay = location.hash.match(/^#overlay\/(recording|saved)\/(.*)$/);

if (overlay) {
  const { default: Overlay } = await import("./components/overlay/Overlay.svelte");
  mount(Overlay, { target, props: { notice: overlay[1] as "recording" | "saved", game: decodeURIComponent(overlay[2]) } });
} else {
  const { default: App } = await import("./App.svelte");
  mount(App, { target });
}
