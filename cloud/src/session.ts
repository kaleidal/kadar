import { createMiddleware } from "hono/factory";
import { HTTPException } from "hono/http-exception";
import { auth, type Session } from "./auth";

export const signedIn = createMiddleware<{ Variables: { user: Session["user"] } }>(async (c, next) => {
  const session = await auth.api.getSession({ headers: c.req.raw.headers });
  if (!session) throw new HTTPException(401, { message: "Sign in to share clips" });
  c.set("user", session.user);
  await next();
});
