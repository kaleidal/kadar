import { AwsClient } from "aws4fetch";
import { env } from "cloudflare:workers";
import type { Plan } from "../auth";

export const PART_SIZE = 32 * 1024 * 1024;
const PART_URL_SECONDS = 6 * 60 * 60;

const s3 = new AwsClient({
  accessKeyId: env.R2_ACCESS_KEY_ID,
  secretAccessKey: env.R2_SECRET_ACCESS_KEY,
  service: "s3",
  region: "auto",
});

type Stored = { id: string; tier: Plan };

export const videoKey = (share: Stored) => `${share.tier}/${share.id}/video.mp4`;
export const thumbnailKey = (share: Stored) => `${share.tier}/${share.id}/thumbnail.jpg`;

const objectUrl = (key: string) => new URL(`${env.R2_ENDPOINT}/${env.R2_BUCKET}/${key}`);

export function partUrls(key: string, uploadId: string, count: number) {
  return Promise.all(
    Array.from({ length: count }, async (_, index) => {
      const url = objectUrl(key);
      url.searchParams.set("partNumber", String(index + 1));
      url.searchParams.set("uploadId", uploadId);
      url.searchParams.set("X-Amz-Expires", String(PART_URL_SECONDS));
      const signed = await s3.sign(url, { method: "PUT", aws: { signQuery: true } });
      return signed.url;
    }),
  );
}

export async function copy(from: string, to: string) {
  const response = await s3.fetch(objectUrl(to), {
    method: "PUT",
    headers: { "x-amz-copy-source": `/${env.R2_BUCKET}/${from}` },
  });
  if (!response.ok) throw new Error(`Copying ${from} to ${to} failed with ${response.status}: ${await response.text()}`);
}

export async function discard(share: Stored & { uploadId: string | null }) {
  if (share.uploadId) await env.BUCKET.resumeMultipartUpload(videoKey(share), share.uploadId).abort();
  await env.BUCKET.delete([videoKey(share), thumbnailKey(share)]);
}
