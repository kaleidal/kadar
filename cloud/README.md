# Kadar Cloud

The Worker behind Kadar's share links. Clips stay on your computer; the cloud only holds the ones
you share.

- `/api/auth/*` signs people in with email and password or Discord. The desktop app keeps the
  session token and sends it as a bearer token.
- `/api/shares` creates, lists, renames and deletes shares. Videos go straight to R2 through
  presigned multipart upload URLs, so they never pass through the Worker.
- `/api/account` reports the plan, the storage in use and the plan's limits.
- `/<id>` is the share page, with Open Graph and Twitter player tags so Discord plays the clip
  inline. `/<id>/video.mp4` and `/<id>/thumbnail.jpg` stream from R2 with range requests.

## Plans

| | Free | Plus |
| --- | --- | --- |
| Price | free | $4 a month or $40 a year |
| Links last | 1 to 14 days | 1 to 30 days, or forever |
| Storage for live shares | 3 GB | 100 GB |
| Largest clip | 500 MB, 5 minutes | 10 GB, 1 hour |
| Automatic backup | no | every clip or named ones |

Whoever shares a clip picks how long its link lasts, up to what their plan allows. Free shares
live under `free/` in the bucket and paid ones under `paid/`. A bucket lifecycle rule deletes
`free/` objects after 14 days, and an hourly cron deletes every share whose link ran out sooner,
along with uploads that never finished. The database hides a share the moment its link runs out.

When Polar reports an active subscription, the account turns paid, and its free shares that were
set to last the full 14 days are copied to `paid/` and become permanent.

## Develop

```sh
bun install
cp .dev.vars.example .dev.vars
bun run migrate
bun run dev
```

The Worker runs on http://localhost:8790 with a local D1 database and R2 bucket. The bucket is
also served over the S3 API on the same port, so upload URLs work like in production. Discord
sign-in needs a real Discord application's client ID and secret in `.dev.vars`, with
`http://localhost:8790/api/auth/callback/discord` as a redirect.

Point the app at it with `KADAR_CLOUD=http://localhost:8790 sabine dev`.

`bun run check` regenerates the binding types and typechecks.

## Deploy

1. Create the database and the bucket, and put the database's ID into `wrangler.jsonc`:

   ```sh
   bunx wrangler d1 create kadar
   bunx wrangler r2 bucket create kadar
   bunx wrangler r2 bucket lifecycle set kadar --file lifecycle.json
   bunx wrangler d1 migrations apply kadar --env production --remote
   ```

2. Create an R2 API token with object read and write on the bucket, and set `R2_ENDPOINT` to
   `https://<account id>.r2.cloudflarestorage.com`.
3. Create the monthly and yearly Plus products in Polar and a webhook pointing at
   `https://<domain>/api/auth/polar/webhooks` that sends `customer.state_changed`. Put the products'
   IDs into `POLAR_PLUS_MONTHLY` and `POLAR_PLUS_YEARLY`. Upgrading opens one checkout that offers
   both.
4. Add `https://<domain>/api/auth/callback/discord` as a redirect in the Discord application.
5. Set the secrets, then deploy:

   ```sh
   for secret in BETTER_AUTH_SECRET DISCORD_CLIENT_ID DISCORD_CLIENT_SECRET POLAR_ACCESS_TOKEN \
     POLAR_WEBHOOK_SECRET R2_ACCESS_KEY_ID R2_SECRET_ACCESS_KEY; do
     bunx wrangler secret put $secret --env production
   done
   bunx wrangler deploy --env production
   ```
