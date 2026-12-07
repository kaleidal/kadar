import { limits, type Limits } from "../shares/plans";
import { Document, Mark, STORE } from "./layout";
import { landing } from "./styles";

const SUMMARY = "Kadar runs quietly while you play. When something's worth keeping, one key turns the last minute into a clip you can cut, mix and share.";

const DOES = [
  ["F8", "Saves the last minute of your game"],
  ["F9", "Starts and stops a full recording"],
  ["Tracks", "Game, Discord and mic stay separate, so you can mix them"],
  ["Editor", "Trim on a filmstrip and export an MP4"],
  ["Links", "Share a clip and it plays right in Discord"],
  ["Medal", "Bring your Medal clips over, titles and all"],
];

const size = (bytes: number) => (bytes >= 1000 ** 3 ? `${bytes / 1000 ** 3} GB` : `${bytes / 1000 ** 2} MB`);
const length = (seconds: number) => (seconds >= 3600 ? `${seconds / 3600} hr` : `${seconds / 60} min`);

const ROWS: [string, (limits: Limits) => string][] = [
  ["Cloud storage", (plan) => size(plan.storage)],
  ["Biggest upload", (plan) => size(plan.upload)],
  ["Longest clip", (plan) => length(plan.seconds)],
  ["Links last", (plan) => (plan.days === null ? "Forever" : `${plan.days} days`)],
];

const Download = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path fill="currentColor" d="M12 3a1 1 0 0 1 1 1v9.59l3.3-3.3a1 1 0 1 1 1.4 1.42l-5 5a1 1 0 0 1-1.4 0l-5-5a1 1 0 1 1 1.4-1.42l3.3 3.3V4a1 1 0 0 1 1-1M5 19a1 1 0 0 1 1-1h12a1 1 0 1 1 0 2H6a1 1 0 0 1-1-1" />
  </svg>
);

export function Landing() {
  return (
    <Document
      title="Kadar"
      head={
        <>
          <meta name="description" content={SUMMARY} />
          <meta property="og:title" content="Kadar" />
          <meta property="og:description" content={SUMMARY} />
          <style dangerouslySetInnerHTML={{ __html: landing }} />
        </>
      }
    >
      <header>
        <a class="brand" href="/" aria-label="Kadar">
          <Mark />
          Kadar
        </a>
        <a class="pill" href={STORE}>
          Download
        </a>
      </header>

      <main class="home">
        <h1>
          Press F8.
          <br />
          <span>Keep the last minute.</span>
        </h1>
        <p class="lede">{SUMMARY}</p>
        <div class="get">
          <a class="pill solid" href={STORE}>
            <Download />
            Download
          </a>
          <span>Free · Windows and Linux</span>
        </div>

        <dl class="does">
          {DOES.map(([term, detail]) => (
            <div>
              <dt>{term}</dt>
              <dd>{detail}</dd>
            </div>
          ))}
        </dl>

        <table class="plans">
          <thead>
            <tr>
              <th />
              <th>Free</th>
              <th>Plus</th>
            </tr>
          </thead>
          <tbody>
            {ROWS.map(([label, value]) => (
              <tr>
                <td>{label}</td>
                <td>{value(limits.free)}</td>
                <td>{value(limits.paid)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </main>
    </Document>
  );
}
