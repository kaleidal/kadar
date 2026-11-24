import { env, waitUntil } from "cloudflare:workers";
import type { Plan } from "../auth";
import { promote } from "../shares/promote";

export async function setPlan(userId: string, plan: Plan) {
  await env.DB.prepare("UPDATE user SET plan = ? WHERE id = ?").bind(plan, userId).run();
  if (plan === "paid") waitUntil(promote(userId));
}
