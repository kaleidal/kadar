import type { Plan } from "../auth";

const MB = 1000 ** 2;
const GB = 1000 ** 3;

export type Limits = {
  storage: number;
  upload: number;
  seconds: number;
  days: number | null;
};

export const limits: Record<Plan, Limits> = {
  free: { storage: 3 * GB, upload: 500 * MB, seconds: 5 * 60, days: 14 },
  paid: { storage: 100 * GB, upload: 10 * GB, seconds: 60 * 60, days: null },
};

export function expiry(plan: Plan, from: number) {
  const days = limits[plan].days;
  return days === null ? null : from + days * 86_400_000;
}
