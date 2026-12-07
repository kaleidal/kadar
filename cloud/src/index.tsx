import { Hono } from "hono";
import { HTTPException } from "hono/http-exception";
import * as z from "zod";
import { account } from "./account";
import { auth } from "./auth";
import { desktop } from "./auth/desktop";
import { Message, page } from "./page/layout";
import { pages } from "./page/routes";
import { shares } from "./shares/routes";
import { sweep } from "./shares/sweep";

function status(error: Error) {
  if (error instanceof HTTPException) return { code: error.status, message: error.message };
  if (error instanceof z.ZodError) return { code: 400 as const, message: z.prettifyError(error) };
  console.error(error);
  return { code: 500 as const, message: "Something went wrong on our side" };
}

const app = new Hono()
  .on(["GET", "POST"], "/api/auth/*", (c) => auth.handler(c.req.raw))
  .route("/api/account", account)
  .route("/api/shares", shares)
  .route("/desktop", desktop)
  .route("/", pages)
  .notFound((c) => (c.req.path.startsWith("/api/") ? c.json({ message: "Not found" }, 404) : c.html(page(<Message title="Nothing here" detail="This link doesn't lead to a clip." />), 404)))
  .onError((error, c) => {
    const { code, message } = status(error);
    if (c.req.path.startsWith("/api/")) return c.json({ message }, code);
    return c.html(page(<Message title="That didn't work" detail={message} />), code);
  });

export default {
  fetch: app.fetch,
  scheduled: (_controller, _env, context) => context.waitUntil(sweep()),
} satisfies ExportedHandler;
