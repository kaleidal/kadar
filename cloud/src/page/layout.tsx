import { html } from "hono/html";
import type { Child } from "hono/jsx";
import { styles } from "./styles";

export function Mark() {
  return (
    <svg class="mark" viewBox="0 0 512 512" aria-label="Kadar">
      <g fill="none" stroke="#e8eaee" stroke-width="52" stroke-linecap="round" stroke-linejoin="round">
        <path d="M92 212v-62a40 40 0 0 1 40-40h62" />
        <path d="M318 110h62a40 40 0 0 1 40 40v62" />
        <path d="M420 300v62a40 40 0 0 1-40 40h-62" />
        <path d="M194 402h-62a40 40 0 0 1-40-40v-62" />
      </g>
      <circle cx="256" cy="256" r="46" fill="#f1f3f6" />
    </svg>
  );
}

export function Document({ title, head, children }: { title: string; head?: Child; children: Child }) {
  return (
    <html lang="en">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="theme-color" content="#0d0e11" />
        <title>{title}</title>
        {head}
        <link rel="preload" href="/fonts/OpenRunde-Regular.woff2" as="font" type="font/woff2" crossorigin="" />
        <style dangerouslySetInnerHTML={{ __html: styles }} />
      </head>
      <body>{children}</body>
    </html>
  );
}

export function Message({ title, detail, tab = `${title} · Kadar` }: { title: string; detail: string; tab?: string }) {
  return (
    <Document title={tab}>
      <Mark />
      <div class="message">
        <h1>{title}</h1>
        <p>{detail}</p>
      </div>
    </Document>
  );
}

export const page = (body: Child) => html`<!doctype html>${body}`;
