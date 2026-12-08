import { Hono } from "hono";
import { ID_PATTERN } from "../shares/id";
import { published, tierOf } from "../shares/store";
import { thumbnailKey, videoKey } from "../shares/storage";
import { Message, page } from "./layout";
import { Landing } from "./landing";
import { Privacy } from "./legal/privacy";
import { Terms } from "./legal/terms";
import { serve } from "./media";
import { EmbedPage, oembed, SharePage } from "./share";

const PAGE_CACHE = "public, max-age=60";

const gone = () => <Message title="This clip is gone" detail="It expired or its owner took it down." />;

export const pages = new Hono()
  .get("/", (c) => {
    c.header("cache-control", "public, max-age=300");
    return c.html(page(<Landing />));
  })
  .get("/terms", (c) => {
    c.header("cache-control", "public, max-age=300");
    return c.html(page(<Terms />));
  })
  .get("/privacy", (c) => {
    c.header("cache-control", "public, max-age=300");
    return c.html(page(<Privacy />));
  })
  .get("/signed-in", (c) => c.html(page(<Message title="You're signed in" detail="You can close this tab and go back to Kadar." />)))
  .get("/not-signed-in", (c) => c.html(page(<Message title="You're not signed in" detail="Discord didn't sign you in. Go back to Kadar to try again." />)))
  .get("/upgraded", (c) => c.html(page(<Message title="Thanks for upgrading" detail="Your shares are permanent now. You can go back to Kadar." />)))
  .get(`/:id{${ID_PATTERN}}`, async (c) => {
    const share = await published(c.req.param("id"));
    if (!share) return c.html(page(gone()), 404);
    c.header("cache-control", PAGE_CACHE);
    return c.html(page(<SharePage share={share} />));
  })
  .get(`/:id{${ID_PATTERN}}/oembed.json`, async (c) => {
    const share = await published(c.req.param("id"));
    if (!share) return c.json({ error: "gone" }, 404);
    c.header("cache-control", PAGE_CACHE);
    return c.json(oembed(share));
  })
  .get(`/:id{${ID_PATTERN}}/embed`, async (c) => {
    const share = await published(c.req.param("id"));
    if (!share) return c.html(page(gone()), 404);
    c.header("cache-control", PAGE_CACHE);
    return c.html(page(<EmbedPage share={share} />));
  })
  .on(["GET", "HEAD"], `/:id{${ID_PATTERN}}/:file{video\\.mp4|thumbnail\\.jpg}`, async (c) => {
    const id = c.req.param("id");
    const tier = await tierOf(id);
    if (!tier) return c.body(null, 404);
    const key = c.req.param("file") === "video.mp4" ? videoKey({ id, tier }) : thumbnailKey({ id, tier });
    return serve(c.req.raw, key);
  });
