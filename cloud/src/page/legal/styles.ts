export const legal = `
.legal { width: min(720px, 100%); padding-top: 56px; }
.legal h1 { font-size: clamp(34px, 5vw, 48px); line-height: 1.05; letter-spacing: -0.035em; }
.legal .updated { margin: 14px 0 0; color: var(--muted); font-size: 14px; }
.legal .intro { margin: 36px 0 0; font-size: 17px; line-height: 1.6; }
.legal h2 { margin: 48px 0 0; font-size: 20px; font-weight: 600; letter-spacing: -0.015em; }
.legal p, .legal li { color: rgb(242 242 242 / 0.78); line-height: 1.65; }
.legal p { margin: 12px 0 0; }
.legal ul { margin: 12px 0 0; padding-left: 20px; }
.legal li { margin-top: 6px; }
.legal li::marker { color: var(--muted); }
.legal strong { color: var(--fg); font-weight: 600; }
.legal a { color: var(--fg); text-decoration: underline; text-decoration-color: rgb(255 255 255 / 0.3); text-underline-offset: 3px; }
.legal a:hover { text-decoration-color: var(--fg); }
@media (max-width: 640px) { .legal { padding: 32px 20px 48px; } }
`;
