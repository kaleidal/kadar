import { env } from "cloudflare:workers";

function describe(object: R2Object) {
  const headers = new Headers({ etag: object.httpEtag, "accept-ranges": "bytes" });
  object.writeHttpMetadata(headers);
  return headers;
}

export async function serve(request: Request, key: string) {
  if (request.method === "HEAD") {
    const object = await env.BUCKET.head(key);
    if (!object) return new Response(null, { status: 404 });
    const headers = describe(object);
    headers.set("content-length", String(object.size));
    return new Response(null, { headers });
  }
  const object = await env.BUCKET.get(key, { range: request.headers, onlyIf: request.headers });
  if (!object) return new Response("Not found", { status: 404 });
  const headers = describe(object);
  if (!("body" in object)) {
    const unchanged = request.headers.has("if-none-match") || request.headers.has("if-modified-since");
    return new Response(null, { status: unchanged ? 304 : 412, headers });
  }
  if (!object.range || !request.headers.has("range")) {
    headers.set("content-length", String(object.size));
    return new Response(object.body, { headers });
  }
  const { offset, length } = object.range as { offset: number; length: number };
  headers.set("content-range", `bytes ${offset}-${offset + length - 1}/${object.size}`);
  headers.set("content-length", String(length));
  return new Response(object.body, { status: 206, headers });
}
