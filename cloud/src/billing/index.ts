import { checkout, polar, portal, webhooks } from "@polar-sh/better-auth";
import { createPolarCore, errors } from "@polar-sh/sdk/2026-10";
import { deleteExternalCustomers } from "@polar-sh/sdk/2026-10/services/customers";
import { env } from "cloudflare:workers";
import { setPlan } from "./plan";

export const PLUS: string[] = [env.POLAR_PLUS_MONTHLY, env.POLAR_PLUS_YEARLY];

const client = createPolarCore({ accessToken: env.POLAR_ACCESS_TOKEN, environment: env.POLAR_SERVER });

/** Cancels the user's subscription right away and anonymizes what Polar keeps about them. */
export async function forgetCustomer(userId: string) {
  try {
    await deleteExternalCustomers(client)(userId, { anonymize: true });
  } catch (error) {
    if (!(error instanceof errors.ResourceNotFound)) throw error;
  }
}

export function billing() {
  return polar({
    client,
    use: [
      checkout({
        successUrl: "/upgraded",
        authenticatedUsersOnly: true,
        theme: "dark",
      }),
      portal(),
      webhooks({
        secret: env.POLAR_WEBHOOK_SECRET,
        onCustomerStateChanged: async ({ data }) => {
          if (!data.external_id) return;
          const paid = data.active_subscriptions.some((subscription) => PLUS.includes(subscription.product_id));
          await setPlan(data.external_id, paid ? "paid" : "free");
        },
      }),
    ],
  });
}
