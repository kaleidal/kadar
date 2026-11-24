import { env } from "cloudflare:workers";
import type { Published } from "../shares/store";
import { Document, Mark } from "./layout";

const day = new Intl.DateTimeFormat("en", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });

function links(share: Published) {
  const url = `${env.BETTER_AUTH_URL}/${share.id}`;
  return { url, video: `${url}/video.mp4`, thumbnail: `${url}/thumbnail.jpg`, embed: `${url}/embed` };
}

function Meta({ share }: { share: Published }) {
  const { url, video, thumbnail, embed } = links(share);
  const description = [share.game, share.uploader].filter(Boolean).join(" · ");
  const width = String(share.width);
  const height = String(share.height);
  return (
    <>
      <meta name="description" content={description} />
      <link rel="canonical" href={url} />
      <meta property="og:site_name" content="Kadar" />
      <meta property="og:type" content="video.other" />
      <meta property="og:title" content={share.title} />
      <meta property="og:description" content={description} />
      <meta property="og:url" content={url} />
      <meta property="og:image" content={thumbnail} />
      <meta property="og:image:type" content="image/jpeg" />
      <meta property="og:video" content={video} />
      <meta property="og:video:secure_url" content={video} />
      <meta property="og:video:type" content="video/mp4" />
      <meta property="og:video:width" content={width} />
      <meta property="og:video:height" content={height} />
      <meta name="twitter:card" content="player" />
      <meta name="twitter:title" content={share.title} />
      <meta name="twitter:description" content={description} />
      <meta name="twitter:image" content={thumbnail} />
      <meta name="twitter:player" content={embed} />
      <meta name="twitter:player:width" content={width} />
      <meta name="twitter:player:height" content={height} />
      <meta name="twitter:player:stream" content={video} />
      <meta name="twitter:player:stream:content_type" content="video/mp4" />
    </>
  );
}

export function SharePage({ share }: { share: Published }) {
  const { video, thumbnail } = links(share);
  return (
    <Document title={`${share.title} · Kadar`} head={<Meta share={share} />}>
      <Mark />
      <main>
        <div class="stage" style={`aspect-ratio: ${share.width} / ${share.height}`}>
          <video src={video} poster={thumbnail} controls playsinline preload="metadata" />
        </div>
        <h1>{share.title}</h1>
        <p class="about">
          {share.game && <span class="game">{share.game}</span>}
          <span>{share.uploader}</span>
          <span>
            <time datetime={new Date(share.createdAt).toISOString()}>{day.format(share.createdAt)}</time>
          </span>
        </p>
      </main>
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
