import { html } from "hono/html";
import type { Child } from "hono/jsx";
import { styles } from "./styles";

export function Mark() {
  return (
    <svg class="mark" viewBox="0 0 512 512" aria-hidden="true">
      <g fill="none" stroke="#f2f2f2" stroke-width="52" stroke-linecap="round" stroke-linejoin="round">
        <path d="M92 212v-62a40 40 0 0 1 40-40h62" />
        <path d="M318 110h62a40 40 0 0 1 40 40v62" />
        <path d="M420 300v62a40 40 0 0 1-40 40h-62" />
        <path d="M194 402h-62a40 40 0 0 1-40-40v-62" />
      </g>
      <circle cx="256" cy="256" r="46" fill="#f2f2f2" />
    </svg>
  );
}

/** Where Kadar is downloaded from. */
export const STORE = "https://schelf.store/apps/al.kaleid.Kadar";

export function Header({ action = "Download" }: { action?: string }) {
  return (
    <header>
      <a class="brand" href="/" aria-label="Kadar">
        <Mark />
        Kadar
      </a>
      <a class="pill" href={STORE}>
        {action}
      </a>
    </header>
  );
}

export function Footer() {
  return (
    <footer class="site">
      <span>Kadar by Kaleidal</span>
      <a href="/terms">Terms</a>
      <a href="/privacy">Privacy</a>
    </footer>
  );
}

export function Document({ title, head, children }: { title: string; head?: Child; children: Child }) {
  return (
    <html lang="en">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="theme-color" content="#f2f2f2" />
        <title>{title}</title>
        <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
        {head}
        <link rel="preload" href="/fonts/OpenRunde-Regular.woff2" as="font" type="font/woff2" crossorigin="" />
        <link rel="preload" href="/fonts/OpenRunde-Semibold.woff2" as="font" type="font/woff2" crossorigin="" />
        <style dangerouslySetInnerHTML={{ __html: styles }} />
      </head>
      <body>{children}</body>
    </html>
  );
}

export function Message({ title, detail, tab = `${title} · Kadar` }: { title: string; detail: string; tab?: string }) {
  return (
    <Document title={tab}>
      <div class="message">
        <Mark />
        <h1>{title}</h1>
        <p>{detail}</p>
      </div>
    </Document>
  );
}

export const page = (body: Child) => html`<!doctype html>${body}`;
