const face = (weight: number, file: string) =>
  `@font-face { font-family: "Open Runde"; font-weight: ${weight}; font-display: swap; src: url("/fonts/OpenRunde-${file}.woff2") format("woff2"); }`;

export const styles = `
${face(400, "Regular")}
${face(500, "Medium")}
${face(600, "Semibold")}
:root {
  --page: #050505;
  --raised: #141414;
  --chip: #1f1f1f;
  --edge: rgb(255 255 255 / 0.08);
  --fg: #f2f2f2;
  --muted: #8f8f8f;
  color-scheme: dark;
}
* { box-sizing: border-box; }
html { background: var(--page); }
html, body { margin: 0; color: var(--fg); }
body {
  min-height: 100dvh;
  font: 400 15px/1.5 "Open Runde", system-ui, sans-serif;
  -webkit-font-smoothing: antialiased;
  display: flex;
  flex-direction: column;
  overflow-x: hidden;
}
a { color: inherit; text-decoration: none; }
button { font: inherit; color: inherit; }

/* The clip's own colours, blurred, glowing behind the page. */
.ambient {
  position: fixed; inset: -20vh -20vw auto; height: 90vh; z-index: -1;
  background: center / cover no-repeat;
  filter: blur(90px) saturate(1.4);
  opacity: 0.45;
  mask-image: linear-gradient(to bottom, #000 30%, transparent);
  pointer-events: none;
}

header {
  display: flex; align-items: center; justify-content: space-between;
  width: min(1180px, 100%); margin: 0 auto; padding: 18px 20px;
}
.brand { display: flex; align-items: center; gap: 10px; font-weight: 600; font-size: 16px; letter-spacing: -0.01em; }
.mark { display: block; width: 26px; height: 26px; }
.pill {
  display: inline-flex; align-items: center; gap: 8px;
  height: 36px; padding: 0 16px; border-radius: 999px; border: 0; cursor: pointer;
  background: rgb(255 255 255 / 0.08); color: var(--fg);
  font-weight: 500; font-size: 14px; white-space: nowrap;
  transition: background 160ms ease, transform 160ms ease;
  backdrop-filter: blur(12px);
}
.pill:hover { background: rgb(255 255 255 / 0.14); }
.pill:active { transform: scale(0.97); }
.pill.solid { background: var(--fg); color: #0a0a0a; }
.pill.solid:hover { background: #fff; }
.pill svg { width: 16px; height: 16px; }

main { width: min(1180px, 100%); margin: 0 auto; padding: 8px 20px 64px; }
.stage {
  position: relative;
  background: #000;
  border-radius: 20px;
  overflow: hidden;
  max-height: 76dvh;
  margin: 0 auto;
  box-shadow: 0 0 0 1px var(--edge), 0 30px 80px -20px rgb(0 0 0 / 0.8);
}
.stage video { display: block; width: 100%; height: 100%; object-fit: contain; accent-color: var(--fg); }

/* The player's own controls, put in by script; without it the browser's show. */
.stage .big {
  position: absolute; inset: 0; margin: auto; width: 76px; height: 76px; border: 0; border-radius: 50%; cursor: pointer;
  display: grid; place-items: center; color: #0a0a0a; background: rgb(242 242 242 / 0.92);
  box-shadow: 0 12px 40px rgb(0 0 0 / 0.45); transition: transform 180ms ease, opacity 180ms ease;
}
.stage .big:hover { transform: scale(1.06); }
.stage .big svg { width: 30px; height: 30px; margin-left: 4px; }
.stage.playing .big { opacity: 0; transform: scale(0.9); pointer-events: none; }
.bar {
  position: absolute; left: 0; right: 0; bottom: 0; padding: 36px 14px 12px;
  display: flex; align-items: center; gap: 12px; color: #fff; font-size: 13px; font-variant-numeric: tabular-nums;
  background: linear-gradient(to top, rgb(0 0 0 / 0.7), transparent);
  transition: opacity 220ms ease;
}
.stage.playing.idle .bar { opacity: 0; }
.stage.playing.idle { cursor: none; }
.bar button { display: grid; place-items: center; width: 34px; height: 34px; border: 0; border-radius: 10px; background: none; cursor: pointer; color: #fff; }
.bar button:hover { background: rgb(255 255 255 / 0.14); }
.bar svg { width: 20px; height: 20px; }
.scrub { position: relative; flex: 1; height: 18px; cursor: pointer; display: flex; align-items: center; }
.scrub .track { position: relative; width: 100%; height: 4px; border-radius: 4px; background: rgb(255 255 255 / 0.25); overflow: hidden; transition: height 140ms ease; }
.scrub:hover .track { height: 6px; }
.scrub .fill { position: absolute; inset: 0 auto 0 0; width: 0; background: #fff; border-radius: inherit; }
.time { min-width: 86px; text-align: right; color: rgb(255 255 255 / 0.85); }

.details { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 18px 24px; margin-top: 22px; }
.heading { min-width: 0; flex: 1 1 420px; }
h1 {
  margin: 0;
  font: 600 clamp(22px, 3vw, 30px)/1.15 "Open Runde", system-ui, sans-serif;
  letter-spacing: -0.02em;
  overflow-wrap: anywhere;
}
.about { margin: 12px 0 0; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; color: var(--muted); font-size: 14px; }
.who { display: inline-flex; align-items: center; gap: 8px; color: var(--fg); font-weight: 500; }
.avatar {
  display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%;
  background: var(--chip); color: var(--fg); font-size: 12px; font-weight: 600; text-transform: uppercase;
}
.tag { padding: 3px 10px; border-radius: 999px; background: rgb(255 255 255 / 0.08); color: var(--fg); font-weight: 500; font-size: 13px; }
.actions { display: flex; gap: 8px; }
.expiry { margin: 28px 0 0; color: var(--muted); font-size: 13px; }

footer { margin-top: auto; padding: 28px 20px 32px; text-align: center; color: var(--muted); font-size: 13px; }
footer a { color: var(--fg); font-weight: 500; }

.message { margin: auto; padding: 32px 20px 96px; text-align: center; max-width: 460px; }
.message .mark { width: 44px; height: 44px; margin: 0 auto 22px; }
.message h1 { margin: 0; }
.message p { margin: 10px 0 0; color: var(--muted); }

.embed { margin: 0; height: 100dvh; background: #000; }
.embed video { width: 100%; height: 100%; object-fit: contain; display: block; }

@media (max-width: 640px) {
  main { padding: 0 0 48px; }
  .stage { border-radius: 0; box-shadow: none; }
  .stage .big { width: 54px; height: 54px; }
  .stage .big svg { width: 22px; height: 22px; }
  .bar { padding: 24px 6px 4px; gap: 4px; }
  .time { min-width: 0; }
  .details, .expiry { padding: 0 16px; }
  .actions { width: 100%; }
  .actions .pill { flex: 1; justify-content: center; }
}
`;

/* The home page, on top of everything above. */
export const landing = `
.home { width: min(720px, 100%); padding: 96px 20px 120px; }
.home h1 { font-size: clamp(40px, 7vw, 64px); line-height: 1.04; letter-spacing: -0.04em; }
.home h1 span { color: var(--muted); }
.lede { margin: 22px 0 0; max-width: 520px; color: var(--muted); font-size: 17px; }
.get { display: flex; align-items: center; gap: 16px; margin-top: 30px; }
.get .pill { height: 44px; padding: 0 20px; font-size: 15px; }
.get span { color: var(--muted); font-size: 13.5px; }

.does { margin: 88px 0 0; border-top: 1px solid var(--edge); }
.does div { display: grid; grid-template-columns: 120px 1fr; gap: 16px; padding: 14px 0; border-bottom: 1px solid var(--edge); }
.does dt { color: var(--muted); font-size: 14px; }
.does dd { margin: 0; font-size: 15px; }

.plans { width: 100%; margin-top: 64px; border-collapse: collapse; font-size: 15px; font-variant-numeric: tabular-nums; }
.plans th { padding: 0 0 12px; text-align: left; color: var(--muted); font-size: 13px; font-weight: 500; }
.plans td { padding: 14px 0; border-top: 1px solid var(--edge); }
.plans td:first-child { color: var(--muted); font-size: 14px; }
.plans th:not(:first-child), .plans td:not(:first-child) { width: 25%; }
.plans td:last-child { font-weight: 600; }

@media (max-width: 640px) {
  .home { padding: 48px 20px 80px; }
  .does div { grid-template-columns: 1fr; gap: 2px; }
}
`;
