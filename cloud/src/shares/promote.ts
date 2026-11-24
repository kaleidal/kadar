import { env } from "cloudflare:workers";
import { expiring, makePermanent } from "./store";
import { copy, thumbnailKey, videoKey } from "./storage";

export async function promote(userId: string) {
  const shares = await expiring(userId);
  await Promise.all(
    shares.map(async (share) => {
      const permanent = { ...share, tier: "paid" as const };
      await Promise.all([
        copy(videoKey(share), videoKey(permanent)),
        copy(thumbnailKey(share), thumbnailKey(permanent)),
      ]);
      await makePermanent(share.id);
      await env.BUCKET.delete([videoKey(share), thumbnailKey(share)]);
    }),
  );
}
