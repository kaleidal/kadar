import { env } from "cloudflare:workers";
import type { Share } from "./store";

export function present(share: Share) {
  const url = `${env.BETTER_AUTH_URL}/${share.id}`;
  return {
    id: share.id,
    url,
    thumbnail: `${url}/thumbnail.jpg`,
    title: share.title,
    game: share.game,
    size: share.size,
    duration: share.duration,
    width: share.width,
    height: share.height,
    createdAt: share.createdAt,
    expiresAt: share.expiresAt,
  };
}
