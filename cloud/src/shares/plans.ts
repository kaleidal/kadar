import type { Plan } from "../auth";

const MB = 1000 ** 2;
const GB = 1000 ** 3;
const DAY = 86_400_000;

export type Limits = {
  storage: number;
  upload: number;
  seconds: number;
  /** The longest a link can last, or null when links can last forever. */
  days: number | null;
  backup: boolean;
};

export const limits: Record<Plan, Limits> = {
  free: { storage: 3 * GB, upload: 500 * MB, seconds: 5 * 60, days: 14, backup: false },
  paid: { storage: 100 * GB, upload: 10 * GB, seconds: 60 * 60, days: null, backup: true },
};

/** How long a link lasts: as asked, within what the plan allows, and as long as it allows if not asked. */
export function lifetime(plan: Plan, asked: number | null | undefined) {
  const most = limits[plan].days;
  if (asked === undefined || asked === null) return most;
  return most === null ? asked : Math.min(asked, most);
}

export function expiry(days: number | null, from: number) {
  return days === null ? null : from + days * DAY;
}
