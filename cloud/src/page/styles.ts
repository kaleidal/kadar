export const styles = `
:root {
  --ink: #0e0d0c;
  --coal: #171513;
  --bone: #f2ede6;
  --dust: #958d84;
  --signal: #ff5a1f;
  color-scheme: dark;
}
* { box-sizing: border-box; }
html, body { margin: 0; background: var(--ink); color: var(--bone); }
body {
  min-height: 100dvh;
  font: 400 15px/1.5 "Funnel Sans", system-ui, sans-serif;
  -webkit-font-smoothing: antialiased;
  display: flex;
  flex-direction: column;
}
a { color: inherit; }
.mark { display: block; width: 30px; height: 30px; margin: 22px 0 0 22px; }
main { width: min(1180px, 100%); margin: 0 auto; padding: 28px 16px 56px; }
.stage {
  background: var(--coal);
  border-radius: 14px;
  overflow: hidden;
  max-height: 78dvh;
  margin: 0 auto;
}
.stage video { display: block; width: 100%; height: 100%; object-fit: contain; accent-color: var(--signal); }
h1 {
  margin: 22px 0 0;
  font: 600 clamp(22px, 3vw, 30px)/1.15 "Funnel Display", system-ui, sans-serif;
  letter-spacing: -0.015em;
  overflow-wrap: anywhere;
}
.about { margin: 6px 0 0; color: var(--dust); display: flex; flex-wrap: wrap; gap: 0 10px; }
.about .game { color: var(--bone); font-weight: 500; }
.about span + span::before { content: "·"; margin-right: 10px; color: var(--dust); }
.message { margin: auto; padding: 32px 16px 64px; text-align: center; max-width: 460px; }
.message h1 { margin: 0; }
.message p { margin: 8px 0 0; color: var(--dust); }
.embed { margin: 0; height: 100dvh; background: #000; }
.embed video { width: 100%; height: 100%; object-fit: contain; display: block; }
`;
