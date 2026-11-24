import { checkout, polar, portal, webhooks } from "@polar-sh/better-auth";
import { createPolarCore } from "@polar-sh/sdk/2026-10";
import { env } from "cloudflare:workers";
import { setPlan } from "./plan";

export const PRODUCT = "plus";

export function billing() {
  return polar({
    client: createPolarCore({ accessToken: env.POLAR_ACCESS_TOKEN, environment: env.POLAR_SERVER }),
    use: [
      checkout({
        products: [{ productId: env.POLAR_PRODUCT_ID, slug: PRODUCT }],
        successUrl: "/upgraded",
        authenticatedUsersOnly: true,
        theme: "dark",
      }),
      portal(),
      webhooks({
        secret: env.POLAR_WEBHOOK_SECRET,
        onCustomerStateChanged: async ({ data }) => {
          if (!data.external_id) return;
          const paid = data.active_subscriptions.some((subscription) => subscription.product_id === env.POLAR_PRODUCT_ID);
          await setPlan(data.external_id, paid ? "paid" : "free");
        },
      }),
    ],
  });
}
