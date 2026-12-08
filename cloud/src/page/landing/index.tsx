import { env } from "cloudflare:workers";
import { Document, Header, STORE } from "../layout";
import { Download } from "../icons";
import { Hero } from "./hero";
import { Lines } from "./lines";
import { Plans } from "./plans";
import { script } from "./script";
import { landing } from "./styles";

const SUMMARY = "Kadar records quietly while you play. One key saves the last minute as a clip you can cut, mix and share.";

export function Landing() {
  return (
    <Document
      title="Kadar"
      head={
        <>
          <meta name="description" content={SUMMARY} />
          <meta property="og:title" content="Kadar" />
          <meta property="og:description" content={SUMMARY} />
          <meta property="og:image" content={`${env.BETTER_AUTH_URL}/og.png`} />
          <meta property="og:image:width" content="2400" />
          <meta property="og:image:height" content="1260" />
          <meta name="twitter:card" content="summary_large_image" />
          <style dangerouslySetInnerHTML={{ __html: landing }} />
        </>
      }
    >
      <Header />
      <main class="home">
        <Hero />
        <Lines />
        <Plans />
        <section class="again">
          <h2>Your next good play is already recording.</h2>
          <a class="pill solid" href={STORE}>
            <Download />
            Download Kadar
          </a>
        </section>
      </main>
      <footer>Kadar by Kaleidal</footer>
      {script}
    </Document>
  );
}
