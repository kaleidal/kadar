import { betterAuth } from "better-auth";
import { bearer, oneTimeToken } from "better-auth/plugins";
import { env } from "cloudflare:workers";
import { billing } from "../billing";

export const auth = betterAuth({
  appName: "Kadar",
  baseURL: env.BETTER_AUTH_URL,
  basePath: "/api/auth",
  secret: env.BETTER_AUTH_SECRET,
  database: env.DB,
  emailAndPassword: { enabled: true, minPasswordLength: 8 },
  session: { expiresIn: 60 * 60 * 24 * 60, updateAge: 60 * 60 * 24 },
  socialProviders: {
    discord: { clientId: env.DISCORD_CLIENT_ID, clientSecret: env.DISCORD_CLIENT_SECRET },
  },
  user: {
    additionalFields: {
      plan: { type: ["free", "paid"], required: true, defaultValue: "free", input: false },
    },
  },
  rateLimit: { enabled: true, storage: "database" },
  advanced: { ipAddress: { ipAddressHeaders: ["cf-connecting-ip"] } },
  plugins: [
    bearer(),
    oneTimeToken({ disableClientRequest: true, disableSetSessionCookie: true, storeToken: "hashed" }),
    billing(),
  ],
});

export type Session = typeof auth.$Infer.Session;
export type Plan = Session["user"]["plan"];
