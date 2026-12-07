import { env } from "cloudflare:workers";
import { Hono } from "hono";
import { HTTPException } from "hono/http-exception";
import * as z from "zod";
import { signedIn } from "../session";
import { ID_PATTERN, shortId } from "./id";
import { expiry, lifetime, limits } from "./plans";
import { present } from "./present";
import * as store from "./store";
import { discard, PART_SIZE, partUrls, thumbnailKey, videoKey } from "./storage";

const PENDING_MS = 24 * 60 * 60 * 1000;
const THUMBNAIL_BYTES = 2 * 1024 * 1024;

const Title = z.string().trim().min(1).max(100);

const Create = z.object({
  title: Title,
  game: z.string().trim().min(1).max(100).nullable(),
  size: z.number().int().positive(),
  duration: z.number().positive(),
  width: z.number().int().positive().max(8192),
  height: z.number().int().positive().max(8192),
  /** How many days the link should last, or null for as long as the plan allows. */
  days: z.union([z.literal(1), z.literal(7), z.literal(14), z.literal(30), z.null()]).optional(),
});

const Complete = z.object({
  parts: z.array(z.object({ partNumber: z.number().int().positive(), etag: z.string().min(1) })).min(1),
});

const Rename = z.object({ title: Title });

const megabytes = (bytes: number) => `${Math.round(bytes / 1000 ** 2)} MB`;

async function pending(id: string, userId: string) {
  const share = await store.owned(id, userId);
  if (!share?.uploadId) throw new HTTPException(404, { message: "That upload isn't waiting for anything" });
  return share as store.Share & { uploadId: string };
}

export const shares = new Hono()
  .use(signedIn)
  .get("/", async (c) => c.json((await store.list(c.var.user.id)).map(present)))
  .post("/", async (c) => {
    const user = c.var.user;
    const request = Create.parse(await c.req.json());
    const limit = limits[user.plan];
    if (request.size > limit.upload) {
      throw new HTTPException(413, { message: `Clips can be up to ${megabytes(limit.upload)} on your plan` });
    }
    if (request.duration > limit.seconds) {
      throw new HTTPException(413, { message: `Clips can be up to ${limit.seconds / 60} minutes long on your plan` });
    }
    const id = shortId();
    const key = videoKey({ id, tier: user.plan });
    const upload = await env.BUCKET.createMultipartUpload(key, {
      httpMetadata: { contentType: "video/mp4", cacheControl: "public, max-age=31536000, immutable" },
    });
    const createdAt = Date.now();
    const { days, ...details } = request;
    const share: store.Share = {
      ...details,
      days: lifetime(user.plan, days),
      id,
      userId: user.id,
      tier: user.plan,
      uploadId: upload.uploadId,
      createdAt,
      expiresAt: createdAt + PENDING_MS,
    };
    if (!(await store.insertWithin(share, limit.storage))) {
      await upload.abort();
      throw new HTTPException(413, { message: "You're out of space. Delete a share to make room" });
    }
    const parts = await partUrls(key, upload.uploadId, Math.ceil(request.size / PART_SIZE));
    return c.json({ id, partSize: PART_SIZE, parts }, 201);
  })
  .put(`/:id{${ID_PATTERN}}/thumbnail`, async (c) => {
    const share = await pending(c.req.param("id"), c.var.user.id);
    const length = Number(c.req.header("content-length"));
    if (c.req.header("content-type") !== "image/jpeg" || !(length > 0 && length <= THUMBNAIL_BYTES)) {
      throw new HTTPException(400, { message: "The thumbnail has to be a JPEG of up to 2 MB" });
    }
    const image = new Uint8Array(await c.req.arrayBuffer());
    if (image[0] !== 0xff || image[1] !== 0xd8 || image[2] !== 0xff) {
      throw new HTTPException(400, { message: "The thumbnail has to be a JPEG of up to 2 MB" });
    }
    await env.BUCKET.put(thumbnailKey(share), image, {
      httpMetadata: { contentType: "image/jpeg", cacheControl: "public, max-age=31536000, immutable" },
    });
    return c.body(null, 204);
  })
  .post(`/:id{${ID_PATTERN}}/complete`, async (c) => {
    const share = await pending(c.req.param("id"), c.var.user.id);
    const { parts } = Complete.parse(await c.req.json());
    const [thumbnail, video] = await Promise.all([
      env.BUCKET.head(thumbnailKey(share)),
      env.BUCKET.resumeMultipartUpload(videoKey(share), share.uploadId).complete(
        parts.map(({ partNumber, etag }) => ({ partNumber, etag: etag.replaceAll('"', "") })),
      ),
    ]);
    if (!thumbnail || video.size !== share.size) {
      await store.remove(share.id, share.userId);
      await env.BUCKET.delete([videoKey(share), thumbnailKey(share)]);
      throw new HTTPException(400, { message: "The upload didn't match the clip, so it was thrown away" });
    }
    const ready = await store.markReady(share.id, expiry(share.days ?? lifetime(share.tier, undefined), Date.now()));
    return c.json(present(ready!));
  })
  .patch(`/:id{${ID_PATTERN}}`, async (c) => {
    const { title } = Rename.parse(await c.req.json());
    const share = await store.rename(c.req.param("id"), c.var.user.id, title);
    if (!share) throw new HTTPException(404, { message: "That share is gone" });
    return c.json(present(share));
  })
  .delete(`/:id{${ID_PATTERN}}`, async (c) => {
    const share = await store.remove(c.req.param("id"), c.var.user.id);
    if (!share) throw new HTTPException(404, { message: "That share is gone" });
    await discard(share);
    return c.body(null, 204);
  });
