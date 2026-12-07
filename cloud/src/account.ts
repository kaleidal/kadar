import { Hono } from "hono";
import { auth } from "./auth";
import { PLUS } from "./billing";
import { signedIn } from "./session";
import { limits } from "./shares/plans";
import { used } from "./shares/store";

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
  });
