export const landing = `
.home { padding-top: 64px; }
.home h2 { margin: 0; font-size: clamp(30px, 4.4vw, 52px); font-weight: 600; line-height: 1.05; letter-spacing: -0.035em; }

.hero h1 { font-size: clamp(48px, 8.4vw, 104px); line-height: 1; letter-spacing: -0.05em; }
.hero h1 span { color: var(--muted); }
.key {
  display: inline-grid; place-items: center; vertical-align: 0.06em;
  height: 1.02em; padding: 0 0.26em; margin-left: 0.04em;
  border: 0; border-radius: 0.2em; cursor: pointer;
  font: inherit; font-size: 0.8em; letter-spacing: -0.03em; color: var(--fg);
  background: #191919;
  box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.07), 0 0.09em 0 #2b2b2b, 0 0.16em 0.3em rgb(0 0 0 / 0.6);
  transition: background 160ms ease;
}
.key:hover { background: #202020; }
.key.down { animation: press 280ms cubic-bezier(0.2, 0.9, 0.1, 1); }
@keyframes press {
  30% { transform: translateY(0.07em); box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.07), 0 0.02em 0 #2b2b2b, 0 0.04em 0.1em rgb(0 0 0 / 0.6); }
}
.lede { margin: 28px 0 0; max-width: 440px; color: var(--muted); font-size: 18px; line-height: 1.45; }
.get { display: flex; align-items: center; gap: 16px; margin-top: 32px; }
.get .pill { height: 46px; padding: 0 22px; font-size: 15px; }
.get span { color: var(--muted); font-size: 14px; }

.buffer { --label: 64px; --gap: 14px; position: relative; display: grid; gap: 8px; margin-top: 88px; }
.ruler {
  display: flex; justify-content: space-between; margin: 0 0 4px calc(var(--label) + var(--gap));
  color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums;
}
.ruler span:last-child { color: var(--live); font-weight: 500; }
.lane { display: grid; grid-template-columns: var(--label) 1fr; gap: var(--gap); align-items: center; }
.lane > span { color: var(--muted); font-size: 13px; }
.track { position: relative; height: 46px; overflow: hidden; mask-image: linear-gradient(to right, transparent, #000 10%); }
.strip { display: flex; width: 200%; height: 100%; animation: roll 26s linear infinite; will-change: transform; }
.strip svg { display: block; width: 50%; height: 100%; fill: #5c5c5c; transition: fill 300ms ease; }
.lane:first-of-type .strip svg { fill: #9a9a9a; }
@keyframes roll { to { transform: translateX(-50%); } }

.now { position: absolute; right: 0; top: 26px; bottom: -6px; width: 2px; background: var(--live); border-radius: 2px; }
.now::before { content: ""; position: absolute; top: -4px; left: -3px; width: 8px; height: 8px; border-radius: 50%; background: var(--live); animation: beat 1.6s ease-in-out infinite; }
@keyframes beat { 50% { opacity: 0.35; } }

.buffer::after {
  content: ""; position: absolute; left: calc(var(--label) + var(--gap) - 8px); right: -8px; top: 22px; bottom: -10px;
  border-radius: 14px; background: rgb(255 255 255 / 0.06); box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.12);
  opacity: 0; pointer-events: none;
}
.buffer.saving::after { animation: grab 2600ms ease forwards; }
.buffer.saving .strip svg { fill: var(--fg); }
@keyframes grab { 0% { opacity: 0; } 8% { opacity: 1; background: rgb(255 255 255 / 0.14); } 25%, 80% { opacity: 1; } 100% { opacity: 0; } }

.saved {
  position: absolute; right: 0; bottom: calc(100% + 16px);
  display: flex; align-items: center; gap: 12px; padding: 10px 18px 10px 10px;
  border-radius: 16px; background: var(--raised); box-shadow: 0 18px 50px rgb(0 0 0 / 0.6);
  opacity: 0; transform: translateY(10px) scale(0.97); transition: opacity 220ms ease, transform 320ms cubic-bezier(0.2, 0.9, 0.1, 1);
  pointer-events: none;
}
.buffer.saving .saved { opacity: 1; transform: none; }
.saved .check { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: var(--fg); color: #0a0a0a; }
.saved .check svg { width: 18px; height: 18px; }
.saved b { display: block; font-size: 14px; font-weight: 600; }
.saved small { display: block; color: var(--muted); font-size: 12.5px; }

.lines { display: grid; gap: 44px; margin-top: 184px; }
.lines p {
  margin: 0; max-width: 940px; color: #5f5f5f;
  font-size: clamp(26px, 3.6vw, 44px); font-weight: 500; line-height: 1.12; letter-spacing: -0.03em;
  animation: lift linear both; animation-timeline: view(); animation-range: entry 0% cover 35%;
}
.lines b { color: var(--fg); font-weight: 600; }
@keyframes lift { from { opacity: 0.2; transform: translateY(24px); } }

.plans { margin-top: 200px; }
.tiers { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 48px; max-width: 880px; margin-top: 56px; }
.plan h3 { margin: 0; color: var(--muted); font-size: 16px; font-weight: 500; }
.price { margin: 6px 0 0; font-size: 56px; font-weight: 600; letter-spacing: -0.04em; line-height: 1.1; }
.price span { margin-left: 10px; color: var(--muted); font-size: 15px; font-weight: 400; letter-spacing: 0; }
.plan ul { display: grid; gap: 12px; margin: 28px 0 0; padding: 0; list-style: none; font-size: 16px; }

.again { display: grid; justify-items: center; gap: 36px; margin-top: 220px; padding-bottom: 120px; text-align: center; }
.again h2 { max-width: 640px; }
.again .pill { height: 48px; padding: 0 24px; font-size: 15px; }

@media (max-width: 720px) {
  .home { padding: 40px 20px 0; }
  .buffer { --label: 0px; --gap: 0px; margin-top: 120px; }
  .lane { grid-template-columns: 1fr; }
  .lane > span { display: none; }
  .lines { margin-top: 120px; gap: 32px; }
  .plans, .again { margin-top: 140px; }
  .tiers { grid-template-columns: 1fr; gap: 40px; }
}

@media (prefers-reduced-motion: reduce) {
  .strip, .now::before, .lines p { animation: none; }
}
`;
