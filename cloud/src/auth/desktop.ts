import { Hono } from "hono";
import { HTTPException } from "hono/http-exception";
import * as z from "zod";
import { auth } from ".";

const Loopback = z.object({
  port: z.coerce.number().int().min(1024).max(65535),
  state: z.string().regex(/^[A-Za-z0-9_-]{16,128}$/),
  error: z.string().optional(),
});

const loopback = (port: number, query: Record<string, string>) =>
  `http://127.0.0.1:${port}/?${new URLSearchParams(query)}`;

export const desktop = new Hono()
  .get("/discord", async (c) => {
    const { port, state } = Loopback.parse(c.req.query());
    const back = `/desktop/return?${new URLSearchParams({ port: String(port), state })}`;
    const started = await auth.api.signInSocial({
      body: { provider: "discord", callbackURL: back, errorCallbackURL: `${back}&error=denied`, disableRedirect: true },
      headers: c.req.raw.headers,
      asResponse: true,
    });
    const { url } = await started.json<{ url: string }>();
    const response = c.redirect(url);
    for (const cookie of started.headers.getSetCookie()) response.headers.append("set-cookie", cookie);
    return response;
  })
  .get("/return", async (c) => {
    const { port, state, error } = Loopback.parse(c.req.query());
    if (error) return c.redirect(loopback(port, { state, error }));
    const session = await auth.api.getSession({ headers: c.req.raw.headers });
    if (!session) throw new HTTPException(401, { message: "Discord didn't sign you in" });
    const { token } = await auth.api.generateOneTimeToken({ headers: c.req.raw.headers });
    return c.redirect(loopback(port, { state, token }));
  });
