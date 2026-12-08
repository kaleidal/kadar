import type { Child } from "hono/jsx";
import { Document, Footer, Header } from "../layout";
import { legal } from "./styles";

export const CONTACT = "hello@kaleid.al";
const UPDATED = "December 8, 2026";

export const Mail = () => <a href={`mailto:${CONTACT}`}>{CONTACT}</a>;

export function Legal({ title, intro, children }: { title: string; intro: Child; children: Child }) {
  return (
    <Document title={`${title} · Kadar`} head={<style dangerouslySetInnerHTML={{ __html: legal }} />}>
      <Header />
      <main class="legal">
        <h1>{title}</h1>
        <p class="updated">Updated {UPDATED}</p>
        <p class="intro">{intro}</p>
        {children}
      </main>
      <Footer />
    </Document>
  );
}
