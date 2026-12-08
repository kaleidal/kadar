import { STORE } from "../layout";
import { Download } from "../icons";
import { HEIGHT, lanes, wave, WIDTH } from "./waves";

const MARKS = ["1:00", "0:45", "0:30", "0:15", "Now"];

function Lane({ name, path }: { name: string; path: string }) {
  const copy = (
    <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none" aria-hidden="true">
      <path d={path} />
    </svg>
  );
  return (
    <div class="lane">
      <span>{name}</span>
      <div class="track">
        <div class="strip">
          {copy}
          {copy}
        </div>
      </div>
    </div>
  );
}

function Buffer() {
  return (
    <div class="buffer" data-buffer>
      <div class="ruler">
        {MARKS.map((mark) => (
          <span>{mark}</span>
        ))}
      </div>
      {lanes.map((lane) => (
        <Lane name={lane.name} path={wave(lane.shape, lane.seed)} />
      ))}
      <div class="now" />
      <div class="saved" role="status">
        <span class="check">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m6 12.5 4 4 8-9" />
          </svg>
        </span>
        <span>
          <b>Clip saved</b>
          <small>Last minute, every track</small>
        </span>
      </div>
    </div>
  );
}

export function Hero() {
  return (
    <section class="hero">
      <h1>
        Press{" "}
        <button class="key" type="button" data-save aria-label="Press F8">
          F8
        </button>
        .
        <br />
        <span>Keep the last minute.</span>
      </h1>
      <p class="lede">Kadar records quietly while you play. One key saves what just happened.</p>
      <div class="get">
        <a class="pill solid" href={STORE}>
          <Download />
          Download
        </a>
        <span>Free for Windows and Linux</span>
      </div>
      <Buffer />
    </section>
  );
}
