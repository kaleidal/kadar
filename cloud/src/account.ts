import { env } from "cloudflare:workers";
import { Hono } from "hono";
import { auth } from "./auth";
import { forgetCustomer, PLUS } from "./billing";
import { signedIn } from "./session";
import { limits } from "./shares/plans";
import { discard } from "./shares/storage";
import { all, used } from "./shares/store";

export const account = new Hono()
  .use(signedIn)
  .get("/", async (c) => {
    const user = c.var.user;
    return c.json({
      name: user.name,
      email: user.email,
      image: user.image ?? null,
      plan: user.plan,
      used: await used(user.id),
      limits: limits[user.plan],
      plus: limits.paid,
    });
  })
  .post("/upgrade", async (c) => {
    const { url } = await auth.api.checkout({ headers: c.req.raw.headers, body: { products: PLUS } });
    return c.json({ url });
  })
  .delete("/", async (c) => {
    const id = c.var.user.id;
    await forgetCustomer(id);
    await Promise.all((await all(id)).map(discard));
    await env.DB.prepare("DELETE FROM user WHERE id = ?").bind(id).run();
    return c.body(null, 204);
  });
