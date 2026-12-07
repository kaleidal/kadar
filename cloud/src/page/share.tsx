import { env } from "cloudflare:workers";
import { html } from "hono/html";
import type { Published } from "../shares/store";
import { Document, Header } from "./layout";

const day = new Intl.DateTimeFormat("en", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });

export function links(share: Published) {
  const url = `${env.BETTER_AUTH_URL}/${share.id}`;
  return {
    url,
    video: `${url}/video.mp4`,
    thumbnail: `${url}/thumbnail.jpg`,
    embed: `${url}/embed`,
    oembed: `${url}/oembed.json`,
  };
}

function length(seconds: number) {
  const total = Math.max(1, Math.round(seconds));
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}

function expiry(at: number | null) {
  if (at === null) return null;
  const days = Math.ceil((at - Date.now()) / 86_400_000);
  return days <= 1 ? "This link expires today" : `This link expires in ${days} days`;
}

/**
 * What chat apps read. Discord plays the file named by og:video right in the
 * chat, and reads the uploader from oEmbed. There's deliberately no
 * twitter:player: Discord only plays iframes from sites it knows, and a
 * player card pointing at one makes it show the thumbnail instead.
 */
function Meta({ share }: { share: Published }) {
  const { url, video, thumbnail, oembed } = links(share);
  const description = [share.game, share.uploader].filter(Boolean).join(" · ");
  const width = String(share.width);
  const height = String(share.height);
  return (
    <>
      <meta name="description" content={description} />
      <link rel="canonical" href={url} />
      <link rel="alternate" type="application/json+oembed" href={oembed} title={share.title} />
      <meta property="og:site_name" content="Kadar" />
      <meta property="og:type" content="video.other" />
      <meta property="og:title" content={share.title} />
      <meta property="og:description" content={description} />
      <meta property="og:url" content={url} />
      <meta property="og:image" content={thumbnail} />
      <meta property="og:image:type" content="image/jpeg" />
      <meta property="og:image:width" content={width} />
      <meta property="og:image:height" content={height} />
      <meta property="og:video" content={video} />
      <meta property="og:video:url" content={video} />
      <meta property="og:video:secure_url" content={video} />
      <meta property="og:video:type" content="video/mp4" />
      <meta property="og:video:width" content={width} />
      <meta property="og:video:height" content={height} />
      <meta name="twitter:card" content="player" />
      <meta name="twitter:title" content={share.title} />
      <meta name="twitter:description" content={description} />
      <meta name="twitter:image" content={thumbnail} />
      <meta name="twitter:player:stream" content={video} />
      <meta name="twitter:player:stream:content_type" content="video/mp4" />
      <meta name="twitter:player:width" content={width} />
      <meta name="twitter:player:height" content={height} />
    </>
  );
}

/** The oEmbed answer: Kadar as the provider and the uploader as the author. */
export function oembed(share: Published) {
  const { url, thumbnail } = links(share);
  return {
    version: "1.0",
    type: "link",
    title: share.title,
    provider_name: "Kadar",
    provider_url: env.BETTER_AUTH_URL,
    author_name: share.game ? `${share.uploader} · ${share.game}` : share.uploader,
    author_url: url,
    thumbnail_url: thumbnail,
    thumbnail_width: share.width,
    thumbnail_height: share.height,
  };
}

/** The player's controls and the copy button. Without it the browser's controls show. */
const script = html`<script>
  (() => {
    const icons = {
      play: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M8 5.5v13a1 1 0 0 0 1.5.86l10.5-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5Z"/></svg>',
      pause: '<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="5" width="4" height="14" rx="1.2"/><rect x="14" y="5" width="4" height="14" rx="1.2"/></svg>',
      sound: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9.5v5h3.5L12 18V6L7.5 9.5Z" fill="currentColor"/><path d="M16 9a4.5 4.5 0 0 1 0 6M18.5 6.5a8 8 0 0 1 0 11"/></svg>',
      muted: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9.5v5h3.5L12 18V6L7.5 9.5Z" fill="currentColor"/><path d="m16 9.5 5 5m0-5-5 5"/></svg>',
      full: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9V5h4M20 9V5h-4M4 15v4h4M20 15v4h-4"/></svg>',
    };
    const stage = document.querySelector(".stage");
    const video = stage?.querySelector("video");
    if (stage && video) {
      video.controls = false;
      stage.insertAdjacentHTML(
        "beforeend",
        '<button class="big" type="button" aria-label="Play">' + icons.play + "</button>" +
          '<div class="bar"><button type="button" data-play aria-label="Play">' + icons.play + "</button>" +
          '<div class="scrub" role="slider" aria-label="Seek" tabindex="0"><div class="track"><div class="fill"></div></div></div>' +
          '<span class="time">0:00 / 0:00</span>' +
          '<button type="button" data-mute aria-label="Mute">' + icons.sound + "</button>" +
          '<button type="button" data-full aria-label="Full screen">' + icons.full + "</button></div>",
      );
      const big = stage.querySelector(".big");
      const play = stage.querySelector("[data-play]");
      const mute = stage.querySelector("[data-mute]");
      const scrub = stage.querySelector(".scrub");
      const fill = stage.querySelector(".fill");
      const time = stage.querySelector(".time");
      const clock = (seconds) => {
        const total = Math.floor(seconds || 0);
        return Math.floor(total / 60) + ":" + String(total % 60).padStart(2, "0");
      };
      const toggle = () => (video.paused ? video.play() : video.pause());
      const draw = () => {
        fill.style.width = (video.currentTime / (video.duration || 1)) * 100 + "%";
        time.textContent = clock(video.currentTime) + " / " + clock(video.duration);
        if (!video.paused) requestAnimationFrame(draw);
      };
      const state = () => {
        stage.classList.toggle("playing", !video.paused);
        play.innerHTML = video.paused ? icons.play : icons.pause;
        play.setAttribute("aria-label", video.paused ? "Play" : "Pause");
        draw();
      };
      let idle;
      const wake = () => {
        stage.classList.remove("idle");
        clearTimeout(idle);
        idle = setTimeout(() => stage.classList.add("idle"), 2200);
      };
      const seek = (event) => {
        const box = scrub.getBoundingClientRect();
        video.currentTime = Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) * (video.duration || 0);
        draw();
      };
      big.addEventListener("click", toggle);
      play.addEventListener("click", toggle);
      video.addEventListener("click", toggle);
      video.addEventListener("dblclick", () => stage.querySelector("[data-full]").click());
      ["play", "pause", "loadedmetadata", "seeked", "ended"].forEach((name) => video.addEventListener(name, state));
      mute.addEventListener("click", () => {
        video.muted = !video.muted;
        mute.innerHTML = video.muted ? icons.muted : icons.sound;
      });
      stage.querySelector("[data-full]").addEventListener("click", () =>
        document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen(),
      );
      scrub.addEventListener("pointerdown", (event) => {
        scrub.setPointerCapture(event.pointerId);
        seek(event);
        scrub.onpointermove = seek;
      });
      scrub.addEventListener("pointerup", () => (scrub.onpointermove = null));
      stage.addEventListener("pointermove", wake);
      document.addEventListener("keydown", (event) => {
        if (event.target.closest?.("input, textarea")) return;
        const key = event.key.toLowerCase();
        if (key === " " || key === "k") toggle();
        else if (key === "arrowright") video.currentTime += 5;
        else if (key === "arrowleft") video.currentTime -= 5;
        else if (key === "m") mute.click();
        else if (key === "f") stage.querySelector("[data-full]").click();
        else return;
        event.preventDefault();
        wake();
        draw();
      });
      state();
    }

    document.querySelector("[data-copy]")?.addEventListener("click", async (event) => {
      const label = event.currentTarget.querySelector("span");
      await navigator.clipboard.writeText(location.href.split("?")[0]);
      label.textContent = "Copied";
      setTimeout(() => (label.textContent = "Copy link"), 1600);
    });
  })();
</script>`;

export function SharePage({ share }: { share: Published }) {
  const { video, thumbnail } = links(share);
  const expires = expiry(share.expiresAt);
  return (
    <Document title={`${share.title} · Kadar`} head={<Meta share={share} />}>
      <div class="ambient" style={`background-image: url("${thumbnail}")`} />
      <Header />
      <main>
        <div class="stage" style={`aspect-ratio: ${share.width} / ${share.height}`}>
          <video src={video} poster={thumbnail} controls playsinline preload="metadata" />
        </div>
        <div class="details">
          <div class="heading">
            <h1>{share.title}</h1>
            <p class="about">
              <span class="who">
                <span class="avatar">{share.uploader.slice(0, 1)}</span>
                {share.uploader}
              </span>
              {share.game && <span class="tag">{share.game}</span>}
              <time datetime={new Date(share.createdAt).toISOString()}>{day.format(share.createdAt)}</time>
              <span>{length(share.duration)}</span>
            </p>
          </div>
          <div class="actions">
            <button class="pill" type="button" data-copy>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <path d="M10 14a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-1 1" />
                <path d="M14 10a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l1-1" />
              </svg>
              <span>Copy link</span>
            </button>
            <a class="pill solid" href={video} download={`${share.title}.mp4`}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 4v11m0 0 4.5-4.5M12 15l-4.5-4.5M5 20h14" />
              </svg>
              Download
            </a>
          </div>
        </div>
        {expires && <p class="expiry">{expires}</p>}
      </main>
      <footer>
        Clipped with <a href="/">Kadar</a>
      </footer>
      {script}
    </Document>
  );
}

export function EmbedPage({ share }: { share: Published }) {
  const { video, thumbnail } = links(share);
  return (
    <Document title={`${share.title} · Kadar`}>
      <div class="embed">
        <video src={video} poster={thumbnail} controls playsinline preload="metadata" />
      </div>
    </Document>
  );
}
